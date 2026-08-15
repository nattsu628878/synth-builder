use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BuildStreamError, DefaultStreamConfigError, PlayStreamError, SampleFormat, Stream};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub mod graph;

#[derive(Debug, Clone)]
pub struct AudioHostInfo {
    pub host_id: String,
    pub default_output_device_name: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioConfig {
    pub channels: u16,
    pub sample_rate: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            channels: 2,
            sample_rate: 48_000,
        }
    }
}

#[derive(Debug)]
pub enum AudioEngineError {
    NoOutputDevice,
    DefaultConfig(DefaultStreamConfigError),
    BuildStream(BuildStreamError),
    PlayStream(PlayStreamError),
}

impl std::fmt::Display for AudioEngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoOutputDevice => write!(f, "no output device available"),
            Self::DefaultConfig(e) => write!(f, "failed to read default output config: {e}"),
            Self::BuildStream(e) => write!(f, "failed to build output stream: {e}"),
            Self::PlayStream(e) => write!(f, "failed to play output stream: {e}"),
        }
    }
}

impl std::error::Error for AudioEngineError {}

pub struct AudioEngine {
    stream: Option<Stream>,
    pub active_config: Option<AudioConfig>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            stream: None,
            active_config: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.stream.is_some()
    }

    pub fn start(&mut self) -> Result<(), AudioEngineError> {
        if self.is_running() {
            return Ok(());
        }

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(AudioEngineError::NoOutputDevice)?;
        let supported_config = device
            .default_output_config()
            .map_err(AudioEngineError::DefaultConfig)?;

        let config = AudioConfig {
            channels: supported_config.channels(),
            sample_rate: supported_config.sample_rate().0,
        };

        let stream_config = supported_config.config();
        let stream = match supported_config.sample_format() {
            SampleFormat::F32 => device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [f32], _| write_silence(data),
                    |err| eprintln!("audio stream error: {err}"),
                    Some(Duration::from_millis(100)),
                )
                .map_err(AudioEngineError::BuildStream)?,
            SampleFormat::I16 => device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [i16], _| write_silence(data),
                    |err| eprintln!("audio stream error: {err}"),
                    Some(Duration::from_millis(100)),
                )
                .map_err(AudioEngineError::BuildStream)?,
            SampleFormat::U16 => device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [u16], _| write_silence(data),
                    |err| eprintln!("audio stream error: {err}"),
                    Some(Duration::from_millis(100)),
                )
                .map_err(AudioEngineError::BuildStream)?,
            _ => {
                return Err(AudioEngineError::BuildStream(
                    BuildStreamError::StreamConfigNotSupported,
                ));
            }
        };

        stream.play().map_err(AudioEngineError::PlayStream)?;

        self.active_config = Some(config);
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.stream = None;
        self.active_config = None;
    }
}

pub fn query_audio_host() -> AudioHostInfo {
    let host = cpal::default_host();
    let host_id = format!("{:?}", host.id());
    let default_output_device_name = host.default_output_device().and_then(|d| d.name().ok());

    AudioHostInfo {
        host_id,
        default_output_device_name,
    }
}

fn write_silence<T>(data: &mut [T])
where
    T: cpal::Sample + cpal::FromSample<f32>,
{
    for sample in data.iter_mut() {
        *sample = T::from_sample(0.0);
    }
}

// ---------------------------------------------------------------------
// Phase 1〜2: 音が出る最小シンセ + 音色を作れるシンセ
// （Oscillator[波形切替] -> Filter[SVF LPF, LFO変調] -> ADSR -> Destination）。
// ECS側（Bevyのメインスレッド）とオーディオコールバック（リアルタイムスレッド）の橋渡しは
// ロックフリーなAtomic経由。オーディオスレッドはアロケーション・ロックを一切行わない。
// ---------------------------------------------------------------------

/// f32をAtomicU32のビット表現で保持する。標準にAtomicF32が無いための薄いラッパー。
#[derive(Debug, Default)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub fn new(value: f32) -> Self {
        Self(AtomicU32::new(value.to_bits()))
    }

    pub fn load(&self, order: Ordering) -> f32 {
        f32::from_bits(self.0.load(order))
    }

    pub fn store(&self, value: f32, order: Ordering) {
        self.0.store(value.to_bits(), order);
    }
}

/// オシレータの波形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Waveform {
    Sine = 0,
    Saw = 1,
    Square = 2,
    Triangle = 3,
}

impl Waveform {
    pub const COUNT: u32 = 4;

    pub fn from_index(i: u32) -> Self {
        match i % Self::COUNT {
            0 => Self::Sine,
            1 => Self::Saw,
            2 => Self::Square,
            _ => Self::Triangle,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Saw => "Saw",
            Self::Square => "Square",
            Self::Triangle => "Triangle",
        }
    }
}

/// ECS(UI/編集)側とオーディオスレッドが共有するパラメータ。ノブ操作・鍵盤操作は
/// ここへ書き込むだけで、オーディオコールバックが次のバッファから即座に反映する。
pub struct SharedParams {
    /// 発音中の周波数（Hz）。
    pub freq: AtomicF32,
    /// ユーザーが設定するゲイン（0.0〜1.0、ノブに相当）。
    pub gain: AtomicF32,
    /// 鍵盤のnote-on/off。
    pub gate: AtomicBool,
    /// オシレータ波形（Waveform::from_indexで解釈）。
    pub waveform: AtomicU32,
    /// フィルタカットオフ（Hz）。
    pub cutoff: AtomicF32,
    /// フィルタのレゾナンス（Qの逆数的パラメータ、大きいほど鋭い）。
    pub resonance: AtomicF32,
    /// ADSR: アタック/ディケイ/リリースは秒、サスティンは0..1のレベル。
    pub attack: AtomicF32,
    pub decay: AtomicF32,
    pub sustain: AtomicF32,
    pub release: AtomicF32,
    /// LFO（フィルタカットオフを変調）: レート(Hz)とデプス(0..1)。
    pub lfo_rate: AtomicF32,
    pub lfo_depth: AtomicF32,
    /// MIDI Velocity（0..1に正規化）。ノートごとの強弱をゲインへ反映する。
    pub velocity: AtomicF32,
    /// MIDI入力ポートへ接続できているか（UI表示用）。
    pub midi_connected: AtomicBool,
}

impl SharedParams {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            freq: AtomicF32::new(440.0),
            gain: AtomicF32::new(0.6),
            gate: AtomicBool::new(false),
            waveform: AtomicU32::new(Waveform::Saw as u32),
            cutoff: AtomicF32::new(4000.0),
            resonance: AtomicF32::new(0.3),
            attack: AtomicF32::new(0.01),
            decay: AtomicF32::new(0.15),
            sustain: AtomicF32::new(0.7),
            release: AtomicF32::new(0.2),
            lfo_rate: AtomicF32::new(2.0),
            lfo_depth: AtomicF32::new(0.0),
            velocity: AtomicF32::new(1.0),
            midi_connected: AtomicBool::new(false),
        })
    }
}

/// 1サンプル分の波形を生成し、位相を進める。
pub fn osc_step(phase: &mut f32, freq: f32, sample_rate: f32, waveform: Waveform) -> f32 {
    let p = *phase;
    let sample = match waveform {
        Waveform::Sine => (p * std::f32::consts::TAU).sin(),
        Waveform::Saw => 2.0 * p - 1.0,
        Waveform::Square => {
            if p < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Waveform::Triangle => 4.0 * (p - 0.5).abs() - 1.0,
    };
    *phase += freq / sample_rate;
    if *phase >= 1.0 {
        *phase -= 1.0;
    }
    sample
}

/// 互換用: サイン波のみを鳴らす簡易版（Phase 1のユニットテスト/呼び出し元向け）。
pub fn sine_step(phase: &mut f32, freq: f32, sample_rate: f32) -> f32 {
    osc_step(phase, freq, sample_rate, Waveform::Sine)
}

/// Chamberlin State Variable Filter（2次のLPF）。cutoff/resonanceは毎サンプル変更可能で、
/// LFOによるカットオフ変調にそのまま使える。内部状態(low, band)は呼び出し側が保持する。
/// `resonance`は直感的な向き（0.0=damped 〜 1.0近くで鋭いピーク）で受け取り、内部で
/// Chamberlin SVFのdamping係数（小さいほど鋭い）へ変換する。
#[derive(Debug, Default, Clone, Copy)]
pub struct SvfState {
    low: f32,
    band: f32,
}

/// SVF内部状態(low/band)がこの範囲を超えて発散しないようクランプする。
/// 通常の信号振幅(±1程度)に対して十分な余裕を持たせつつ、極端な
/// cutoff/resonance変調が連続した場合の暴走を防ぐ（Phase 4「ノイズ・暴走防止」）。
const SVF_STATE_LIMIT: f32 = 8.0;

impl SvfState {
    pub fn process(&mut self, input: f32, cutoff: f32, resonance: f32, sample_rate: f32) -> f32 {
        // 何らかの経路でNaN/Infが紛れ込んでいた場合、そこから先ずっと無音のまま
        // 復帰不能になる（NaNは伝播し続ける）ため、検出したら状態をリセットする。
        if !self.low.is_finite() || !self.band.is_finite() {
            self.low = 0.0;
            self.band = 0.0;
        }

        // f = 2*sin(pi*cutoff/sample_rate) の近似。cutoffがナイキストに近いと不安定になるため
        // 安全域にクランプする（sample_rate/4程度まで）。
        let cutoff = cutoff.clamp(20.0, sample_rate * 0.45);
        let f = (2.0 * std::f32::consts::PI * cutoff / sample_rate).clamp(0.0, 1.9);
        // resonance(0..1, 大きいほど鋭い) -> damping(小さいほど鋭い、安定域[0.05, 2.0])。
        let q = (2.0 - resonance.clamp(0.0, 0.95) * 1.95).clamp(0.05, 2.0);

        let high = input - self.low - q * self.band;
        self.band = (self.band + f * high).clamp(-SVF_STATE_LIMIT, SVF_STATE_LIMIT);
        self.low = (self.low + f * self.band).clamp(-SVF_STATE_LIMIT, SVF_STATE_LIMIT);
        self.low
    }
}

/// ADSRエンベロープの状態機械。gateの立ち上がり/立ち下がりで自動遷移する。
#[derive(Debug, Clone, Copy, PartialEq)]
enum EnvStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy)]
pub struct AdsrState {
    stage: EnvStage,
    level: f32,
    was_gated: bool,
}

impl Default for AdsrState {
    fn default() -> Self {
        Self {
            stage: EnvStage::Idle,
            level: 0.0,
            was_gated: false,
        }
    }
}

impl AdsrState {
    /// 1サンプル進め、現在のエンベロープレベル(0..1)を返す。
    pub fn process(
        &mut self,
        gated: bool,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
        sample_rate: f32,
    ) -> f32 {
        if gated && !self.was_gated {
            self.stage = EnvStage::Attack;
        } else if !gated && self.was_gated {
            self.stage = EnvStage::Release;
        }
        self.was_gated = gated;

        let sustain = sustain.clamp(0.0, 1.0);
        match self.stage {
            EnvStage::Idle => {
                self.level = 0.0;
            }
            EnvStage::Attack => {
                let step = 1.0 / (attack.max(0.001) * sample_rate);
                self.level += step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                let step = (1.0 - sustain) / (decay.max(0.001) * sample_rate);
                self.level -= step;
                if self.level <= sustain {
                    self.level = sustain;
                    self.stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {
                self.level = sustain;
            }
            EnvStage::Release => {
                let step = self.level / (release.max(0.001) * sample_rate);
                self.level -= step;
                if self.level <= 0.0 {
                    self.level = 0.0;
                    self.stage = EnvStage::Idle;
                }
            }
        }
        self.level
    }
}

/// SharedParamsを読み続けるオーディオスレッドを起動し、cpalストリームを再生し続ける。
/// cpal::Streamは一部プラットフォームでSendではないため、ストリームは生成したスレッドに
/// 留め、`Arc<SharedParams>`経由の値渡しだけで制御する（Bevy Resourceに直接Streamを
/// 持たせない設計）。戻り値のJoinHandleは呼び出し側でプロセス終了まで生かしておけばよい。
pub fn spawn_synth_thread(shared: Arc<SharedParams>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            eprintln!("audio_engine: no output device, synth thread idling silently");
            return;
        };
        let Ok(supported_config) = device.default_output_config() else {
            eprintln!("audio_engine: failed to read default output config");
            return;
        };

        let sample_format = supported_config.sample_format();
        let config = supported_config.config();
        let channels = config.channels as usize;
        let sample_rate = config.sample_rate.0 as f32;

        let mut voice = Voice::default();

        let err_fn = |err| eprintln!("audio stream error: {err}");

        if sample_format != SampleFormat::F32 {
            eprintln!(
                "audio_engine: unsupported sample format {sample_format:?}, only f32 output is implemented"
            );
            return;
        }

        let build_result = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                fill_buffer(data, channels, &shared, &mut voice, sample_rate);
            },
            err_fn,
            Some(Duration::from_millis(100)),
        );

        let Ok(stream) = build_result else {
            eprintln!("audio_engine: failed to build synth output stream");
            return;
        };
        if stream.play().is_err() {
            eprintln!("audio_engine: failed to start synth output stream");
            return;
        }

        // Streamはこのスレッド内でdropされると再生が止まるため、ここで生かし続ける。
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    })
}

/// [`graph::Graph`]と、それに対応する（構築済みの）[`graph::GraphState`]の組。
/// 構造(トポロジー)を差し替えるたびに、送信側(UIスレッド)がこの単位で作り
/// オーディオスレッドへ渡す。オーディオスレッド側は受け取って丸ごと入れ替える
/// だけで、`GraphState`のアロケーション（`Vec`の確保）は一切発生しない。
pub struct GraphUpdate {
    pub graph: Arc<graph::Graph>,
    pub state: graph::GraphState,
}

impl GraphUpdate {
    pub fn new(g: graph::Graph) -> Self {
        let state = graph::GraphState::for_graph(&g);
        Self { graph: Arc::new(g), state }
    }
}

/// [`spawn_synth_thread`]のモジュラー配線版。`GraphUpdate`をSPSCチャンネルで
/// 受け取り、届いていれば（ノンブロッキングに）丸ごと差し替える。構造変更は
/// 低頻度なので、差し替え自体のコストは気にしない。パラメータ変更（ノブ操作）は
/// この関数を経由せず、送信済みの`Arc<graph::Graph>`が持つAtomicへ送信側が直接
/// 書き込む（ロックフリー、既存の`SharedParams`と同じ考え方）。
pub fn spawn_graph_synth_thread(
    initial: GraphUpdate,
) -> (std::thread::JoinHandle<()>, std::sync::mpsc::Sender<GraphUpdate>) {
    let (tx, rx) = std::sync::mpsc::channel::<GraphUpdate>();

    let handle = std::thread::spawn(move || {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            eprintln!("audio_engine: no output device, graph synth thread idling silently");
            return;
        };
        let Ok(supported_config) = device.default_output_config() else {
            eprintln!("audio_engine: failed to read default output config");
            return;
        };

        let sample_format = supported_config.sample_format();
        let config = supported_config.config();
        let channels = config.channels as usize;
        let sample_rate = config.sample_rate.0 as f32;

        let mut current = initial;

        let err_fn = |err| eprintln!("audio stream error: {err}");

        if sample_format != SampleFormat::F32 {
            eprintln!(
                "audio_engine: unsupported sample format {sample_format:?}, only f32 output is implemented"
            );
            return;
        }

        let build_result = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                while let Ok(update) = rx.try_recv() {
                    current = update;
                }
                for frame in data.chunks_mut(channels) {
                    let sample = graph::process_graph(&current.graph, &mut current.state, sample_rate);
                    for out in frame.iter_mut() {
                        *out = sample;
                    }
                }
            },
            err_fn,
            Some(Duration::from_millis(100)),
        );

        let Ok(stream) = build_result else {
            eprintln!("audio_engine: failed to build graph synth output stream");
            return;
        };
        if stream.play().is_err() {
            eprintln!("audio_engine: failed to start graph synth output stream");
            return;
        }

        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    });

    (handle, tx)
}

/// オーディオスレッド側だけが持つ、サンプルをまたいで持続する状態（非共有）。
#[derive(Debug, Default)]
pub struct Voice {
    pub osc_phase: f32,
    pub lfo_phase: f32,
    pub filter: SvfState,
    pub env: AdsrState,
}

/// 1サンプル分の信号を生成する（Oscillator -> LFO変調Filter -> ADSR -> amp）。
pub fn process_voice(voice: &mut Voice, shared: &SharedParams, sample_rate: f32) -> f32 {
    let freq = shared.freq.load(Ordering::Relaxed);
    let waveform = Waveform::from_index(shared.waveform.load(Ordering::Relaxed));
    let gate = shared.gate.load(Ordering::Relaxed);
    let gain = shared.gain.load(Ordering::Relaxed);
    let cutoff = shared.cutoff.load(Ordering::Relaxed);
    let resonance = shared.resonance.load(Ordering::Relaxed);
    let attack = shared.attack.load(Ordering::Relaxed);
    let decay = shared.decay.load(Ordering::Relaxed);
    let sustain = shared.sustain.load(Ordering::Relaxed);
    let release = shared.release.load(Ordering::Relaxed);
    let lfo_rate = shared.lfo_rate.load(Ordering::Relaxed);
    let lfo_depth = shared.lfo_depth.load(Ordering::Relaxed);
    let velocity = shared.velocity.load(Ordering::Relaxed);

    let osc = osc_step(&mut voice.osc_phase, freq, sample_rate, waveform);

    let lfo = osc_step(&mut voice.lfo_phase, lfo_rate, sample_rate, Waveform::Sine);
    let modulated_cutoff = (cutoff * (1.0 + lfo_depth * lfo)).clamp(20.0, sample_rate * 0.45);
    let filtered = voice
        .filter
        .process(osc, modulated_cutoff, resonance, sample_rate);

    let env = voice
        .env
        .process(gate, attack, decay, sustain, release, sample_rate);

    // gain/velocityはUIのスライダーなら0..1に収まるが、手編集したプリセット
    // JSON等から想定外の値(負・極端に大きい・NaN)が来る経路もあるため、
    // 最終出力として安全な範囲にクランプする（Phase 4「ノイズ・暴走防止」）。
    let sample = filtered * env * gain.clamp(0.0, 1.0) * velocity.clamp(0.0, 1.0);
    if sample.is_finite() {
        sample.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

fn fill_buffer(data: &mut [f32], channels: usize, shared: &SharedParams, voice: &mut Voice, sample_rate: f32) {
    for frame in data.chunks_mut(channels) {
        let sample = process_voice(voice, shared, sample_rate);
        for out in frame.iter_mut() {
            *out = sample;
        }
    }
}

// ---------------------------------------------------------------------
// Phase 3: 演奏できるシンセ（MIDI入力・Note On/Off・Velocity・レガート）。
// ---------------------------------------------------------------------

/// MIDIノート番号(0..127)を周波数(Hz)へ変換する（A4=69=440Hz、十二平均律）。
pub fn midi_note_to_freq(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

/// note_on/note_offを適用した結果、シンセ側で何をすべきか。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoteAction {
    /// 無音状態から新しい音が鳴る: エンベロープを retrigger する。
    Retrigger { freq: f32, velocity: f32 },
    /// 既に鳴っている状態で音高だけ変わる（レガート）: エンベロープは retrigger しない。
    Legato { freq: f32, velocity: f32 },
    /// 鳴っていたノートを離した結果、他に押さえているノートへ戻る（レガートで継続）。
    FallbackTo { freq: f32 },
    /// 最後のノートを離し、無音になる。
    Silence,
    /// 現在鳴っている音に影響しない操作（重複note-on、鳴っていないnote-offなど）。
    Ignored,
}

/// モノフォニックシンセの「最後に押した音を優先する」ノートスタック。
/// 複数キーを押した状態で1つ離しても、まだ押さえている音へレガートで戻る。
#[derive(Debug, Default, Clone)]
pub struct NoteStack {
    held: Vec<u8>,
}

impl NoteStack {
    pub fn note_on(&mut self, note: u8, velocity_raw: u8) -> NoteAction {
        let was_empty = self.held.is_empty();
        self.held.retain(|&n| n != note);
        self.held.push(note);

        let freq = midi_note_to_freq(note);
        let velocity = (velocity_raw as f32 / 127.0).clamp(0.0, 1.0);
        if was_empty {
            NoteAction::Retrigger { freq, velocity }
        } else {
            NoteAction::Legato { freq, velocity }
        }
    }

    pub fn note_off(&mut self, note: u8) -> NoteAction {
        if !self.held.contains(&note) {
            return NoteAction::Ignored;
        }
        let was_top = self.held.last() == Some(&note);
        self.held.retain(|&n| n != note);

        if !was_top {
            return NoteAction::Ignored;
        }
        match self.held.last() {
            Some(&remaining) => NoteAction::FallbackTo {
                freq: midi_note_to_freq(remaining),
            },
            None => NoteAction::Silence,
        }
    }
}

fn apply_note_action(shared: &SharedParams, action: NoteAction) {
    match action {
        NoteAction::Retrigger { freq, velocity } => {
            shared.freq.store(freq, Ordering::Relaxed);
            shared.velocity.store(velocity, Ordering::Relaxed);
            shared.gate.store(true, Ordering::Relaxed);
        }
        NoteAction::Legato { freq, velocity } => {
            shared.freq.store(freq, Ordering::Relaxed);
            shared.velocity.store(velocity, Ordering::Relaxed);
            // gateは既にtrueのはずなので変更しない（envのretriggerを起こさない）。
        }
        NoteAction::FallbackTo { freq } => {
            shared.freq.store(freq, Ordering::Relaxed);
        }
        NoteAction::Silence => {
            shared.gate.store(false, Ordering::Relaxed);
        }
        NoteAction::Ignored => {}
    }
}

/// 標準MIDIメッセージ（3バイト、Note On/Off）をパースする。Note On + velocity=0は
/// 慣例上Note Offとして扱う。対応外のメッセージは`None`。
fn parse_note_message(bytes: &[u8]) -> Option<(bool, u8, u8)> {
    if bytes.len() < 3 {
        return None;
    }
    let status = bytes[0] & 0xF0;
    let note = bytes[1];
    let velocity = bytes[2];
    match status {
        0x90 if velocity > 0 => Some((true, note, velocity)),
        0x90 => Some((false, note, 0)), // note-on velocity 0 == note-off
        0x80 => Some((false, note, 0)),
        _ => None,
    }
}

/// 利用可能な最初のMIDI入力ポートへ接続し、Note On/Offを`SharedParams`へ反映し続ける
/// スレッドを起動する。MIDIデバイスが無い環境でも（このArch機のようにヘッドレスな
/// 場合を含め）panicせず、ログを出して静かに終了する。
pub fn spawn_midi_thread(shared: Arc<SharedParams>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        use midir::MidiInput;

        let midi_in = match MidiInput::new("synth-builder-midi-in") {
            Ok(m) => m,
            Err(e) => {
                eprintln!("audio_engine: failed to init MIDI input: {e}");
                return;
            }
        };

        let ports = midi_in.ports();
        let Some(port) = ports.first() else {
            eprintln!("audio_engine: no MIDI input port found, MIDI thread idling silently");
            return;
        };
        let port_name = midi_in
            .port_name(port)
            .unwrap_or_else(|_| "unknown".to_string());

        let shared_for_status = shared.clone();
        let note_stack = std::sync::Mutex::new(NoteStack::default());
        let conn = midi_in.connect(
            port,
            "synth-builder-midi-in-conn",
            move |_timestamp, message, _| {
                let Some((is_on, note, velocity)) = parse_note_message(message) else {
                    return;
                };
                let mut stack = note_stack.lock().unwrap();
                let action = if is_on {
                    stack.note_on(note, velocity)
                } else {
                    stack.note_off(note)
                };
                apply_note_action(&shared, action);
            },
            (),
        );

        match conn {
            Ok(_conn) => {
                eprintln!("audio_engine: MIDI input connected: {port_name}");
                shared_for_status.midi_connected.store(true, Ordering::Relaxed);
                // 接続(_conn)を生かし続ける必要がある。dropすると切断されるため、ここで保持し続ける。
                loop {
                    std::thread::sleep(Duration::from_secs(3600));
                }
            }
            Err(e) => {
                eprintln!("audio_engine: failed to connect MIDI input '{port_name}': {e}");
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_f32_round_trips() {
        let a = AtomicF32::new(1.5);
        assert_eq!(a.load(Ordering::Relaxed), 1.5);
        a.store(-2.25, Ordering::Relaxed);
        assert_eq!(a.load(Ordering::Relaxed), -2.25);
    }

    #[test]
    fn osc_step_produces_oscillating_nonzero_signal_for_all_waveforms() {
        for waveform in [
            Waveform::Sine,
            Waveform::Saw,
            Waveform::Square,
            Waveform::Triangle,
        ] {
            let mut phase = 0.0f32;
            let sample_rate = 48_000.0;
            let freq = 440.0;
            let samples: Vec<f32> = (0..200)
                .map(|_| osc_step(&mut phase, freq, sample_rate, waveform))
                .collect();

            assert!(samples.iter().any(|s| s.abs() > 0.01), "{waveform:?} produced silence");
            assert!(samples.iter().all(|s| (-1.01..=1.01).contains(s)), "{waveform:?} out of range");
            let max = samples.iter().cloned().fold(f32::MIN, f32::max);
            let min = samples.iter().cloned().fold(f32::MAX, f32::min);
            assert!(max - min > 1.0, "{waveform:?} should oscillate across a wide range");
        }
    }

    #[test]
    fn waveform_from_index_wraps() {
        assert_eq!(Waveform::from_index(0), Waveform::Sine);
        assert_eq!(Waveform::from_index(3), Waveform::Triangle);
        assert_eq!(Waveform::from_index(4), Waveform::Sine);
    }

    #[test]
    fn svf_attenuates_high_frequency_content_more_than_low() {
        let sample_rate = 48_000.0;
        let mut low_filter = SvfState::default();
        let mut high_filter = SvfState::default();
        let mut low_phase = 0.0f32;
        let mut high_phase = 0.0f32;

        let cutoff = 500.0;
        let resonance = 1.0;
        let n = 2000;

        let mut low_out_energy = 0.0f32;
        let mut high_out_energy = 0.0f32;
        for _ in 0..n {
            let low_in = osc_step(&mut low_phase, 100.0, sample_rate, Waveform::Sine);
            let high_in = osc_step(&mut high_phase, 8000.0, sample_rate, Waveform::Sine);
            low_out_energy += low_filter
                .process(low_in, cutoff, resonance, sample_rate)
                .abs();
            high_out_energy += high_filter
                .process(high_in, cutoff, resonance, sample_rate)
                .abs();
        }

        assert!(
            low_out_energy > high_out_energy * 2.0,
            "LPF should pass a 100Hz tone much more than an 8kHz tone (low={low_out_energy}, high={high_out_energy})"
        );
    }

    #[test]
    fn adsr_ramps_up_holds_sustain_and_releases() {
        let sample_rate = 1000.0; // 粗いレートでテストを短くする
        let mut env = AdsrState::default();
        let attack = 0.01; // 10 samples
        let decay = 0.01; // 10 samples
        let sustain = 0.5;
        let release = 0.01; // 10 samples

        // attack=10サンプル + decay=10サンプルでサスティンへ到達する計算のため、余裕を見て25サンプル進める。
        let mut levels = Vec::new();
        for _ in 0..25 {
            levels.push(env.process(true, attack, decay, sustain, release, sample_rate));
        }
        // アタック→ディケイを経て、サスティンレベル付近まで下がっているはず
        let after_decay = levels[levels.len() - 1];
        assert!((after_decay - sustain).abs() < 0.05, "expected near sustain level, got {after_decay}");

        // サスティンを維持
        for _ in 0..20 {
            let l = env.process(true, attack, decay, sustain, release, sample_rate);
            assert!((l - sustain).abs() < 0.01, "sustain should hold steady, got {l}");
        }

        // ゲートを離すとリリースで減衰しゼロへ向かう
        let mut last = sustain;
        for _ in 0..30 {
            last = env.process(false, attack, decay, sustain, release, sample_rate);
        }
        assert!(last < 0.05, "expected envelope to fade to ~0 after release, got {last}");
    }

    #[test]
    fn process_voice_is_silent_until_gate_opens() {
        let shared = SharedParams::new();
        shared.gate.store(false, Ordering::Relaxed);
        let mut voice = Voice::default();
        let sample_rate = 48_000.0;

        let mut max_abs = 0.0f32;
        for _ in 0..500 {
            max_abs = max_abs.max(process_voice(&mut voice, &shared, sample_rate).abs());
        }
        assert!(max_abs < 0.01, "expected near-silence while gate is closed, got {max_abs}");

        shared.gate.store(true, Ordering::Relaxed);
        shared.attack.store(0.001, Ordering::Relaxed);
        for _ in 0..2000 {
            max_abs = max_abs.max(process_voice(&mut voice, &shared, sample_rate).abs());
        }
        assert!(max_abs > 0.05, "expected audible output after gate opens, got {max_abs}");
    }

    #[test]
    fn midi_note_to_freq_matches_known_pitches() {
        assert!((midi_note_to_freq(69) - 440.0).abs() < 0.01, "A4 should be 440Hz");
        assert!((midi_note_to_freq(60) - 261.63).abs() < 0.1, "C4 should be ~261.63Hz");
        assert!((midi_note_to_freq(81) - 880.0).abs() < 0.1, "A5 should be 880Hz (one octave up)");
    }

    #[test]
    fn parse_note_message_handles_on_off_and_velocity_zero() {
        assert_eq!(parse_note_message(&[0x90, 60, 100]), Some((true, 60, 100)));
        assert_eq!(parse_note_message(&[0x90, 60, 0]), Some((false, 60, 0)), "note-on velocity 0 is note-off");
        assert_eq!(parse_note_message(&[0x80, 60, 64]), Some((false, 60, 0)));
        assert_eq!(parse_note_message(&[0xB0, 7, 100]), None, "control change should be ignored");
        assert_eq!(parse_note_message(&[0x90, 60]), None, "too short");
    }

    #[test]
    fn note_stack_single_note_retriggers_then_silences() {
        let mut stack = NoteStack::default();
        let on = stack.note_on(60, 100);
        assert_eq!(
            on,
            NoteAction::Retrigger {
                freq: midi_note_to_freq(60),
                velocity: 100.0 / 127.0
            }
        );

        let off = stack.note_off(60);
        assert_eq!(off, NoteAction::Silence);
    }

    #[test]
    fn note_stack_second_note_is_legato_not_retrigger() {
        let mut stack = NoteStack::default();
        stack.note_on(60, 100);
        let second = stack.note_on(64, 90);
        assert_eq!(
            second,
            NoteAction::Legato {
                freq: midi_note_to_freq(64),
                velocity: 90.0 / 127.0
            },
            "playing a second note while the first is still held must not retrigger the envelope"
        );
    }

    #[test]
    fn note_stack_releasing_top_note_falls_back_to_previous() {
        let mut stack = NoteStack::default();
        stack.note_on(60, 100); // C4 held
        stack.note_on(64, 100); // E4 held on top (sounding)

        let off_top = stack.note_off(64);
        assert_eq!(
            off_top,
            NoteAction::FallbackTo {
                freq: midi_note_to_freq(60)
            },
            "releasing the currently-sounding note should fall back to the still-held one"
        );

        let off_last = stack.note_off(60);
        assert_eq!(off_last, NoteAction::Silence);
    }

    #[test]
    fn note_stack_releasing_a_non_sounding_note_is_ignored() {
        let mut stack = NoteStack::default();
        stack.note_on(60, 100);
        stack.note_on(64, 100); // 64 is now sounding, 60 is held underneath

        let off_bottom = stack.note_off(60);
        assert_eq!(
            off_bottom,
            NoteAction::Ignored,
            "releasing a held-but-not-sounding note shouldn't change the active pitch"
        );

        // 64 should still be sounding and releasing it now goes to silence (60 already released).
        let off_top = stack.note_off(64);
        assert_eq!(off_top, NoteAction::Silence);
    }

    #[test]
    fn note_stack_duplicate_note_on_moves_to_top_without_retrigger() {
        let mut stack = NoteStack::default();
        stack.note_on(60, 100);
        stack.note_on(64, 100);
        // 60をもう一度押す（レガートのまま、60が最前面へ）
        let repeat = stack.note_on(60, 80);
        assert_eq!(
            repeat,
            NoteAction::Legato {
                freq: midi_note_to_freq(60),
                velocity: 80.0 / 127.0
            }
        );
        // 64は既にholdから除去されているはずなので、離してもIgnored
        assert_eq!(stack.note_off(64), NoteAction::Ignored);
        assert_eq!(stack.note_off(60), NoteAction::Silence);
    }

    #[test]
    fn svf_state_stays_bounded_under_extreme_rapid_modulation() {
        // レゾナンス最大付近＋カットオフを毎サンプル極端に振る、という
        // 「配った先の誰かが試しそうな」意地悪な入力でも内部状態(low/band)が
        // 発散しないことを確認する。
        let sample_rate = 48_000.0;
        let mut filter = SvfState::default();
        let mut phase = 0.0f32;
        for i in 0..20_000 {
            let input = osc_step(&mut phase, 220.0, sample_rate, Waveform::Square);
            // cutoffをナイキスト付近と可聴下限の間で毎サンプル往復させる。
            let cutoff = if i % 2 == 0 { 19_000.0 } else { 25.0 };
            let out = filter.process(input, cutoff, 0.95, sample_rate);
            assert!(out.is_finite(), "SVF output became non-finite at sample {i}");
            assert!(
                out.abs() < 1_000.0,
                "SVF output diverged at sample {i}: {out}"
            );
        }
    }

    #[test]
    fn svf_state_recovers_from_injected_nan() {
        // 何らかの経路でNaNが紛れ込んでも、次のprocess()呼び出しで復帰し、
        // 無音のまま固まってしまわないことを確認する（NaNは伝播し続けるため）。
        let mut filter = SvfState { low: f32::NAN, band: f32::INFINITY };
        let out = filter.process(0.5, 1000.0, 0.3, 48_000.0);
        assert!(out.is_finite(), "expected recovery from injected NaN/Inf, got {out}");
    }

    #[test]
    fn process_voice_output_is_always_finite_and_within_unit_range() {
        // 手編集されたプリセットJSON等から来た「あり得ない」値（負のgain、
        // 極端なlfo_depth等）でも、最終出力が[-1, 1]かつ有限であることを保証する。
        let shared = SharedParams::new();
        shared.gate.store(true, Ordering::Relaxed);
        shared.freq.store(440.0, Ordering::Relaxed);
        shared.gain.store(999.0, Ordering::Relaxed); // 本来は0..1、UI外からの逸脱を模擬
        shared.velocity.store(-5.0, Ordering::Relaxed); // 同上
        shared.cutoff.store(50_000.0, Ordering::Relaxed); // ナイキスト超え
        shared.resonance.store(1.0, Ordering::Relaxed);
        shared.lfo_depth.store(100.0, Ordering::Relaxed); // 通常0..1想定
        shared.lfo_rate.store(15.0, Ordering::Relaxed);
        shared.attack.store(0.0, Ordering::Relaxed);

        let mut voice = Voice::default();
        let sample_rate = 48_000.0;
        for i in 0..10_000 {
            let sample = process_voice(&mut voice, &shared, sample_rate);
            assert!(sample.is_finite(), "output became non-finite at sample {i}");
            assert!(
                (-1.0..=1.0).contains(&sample),
                "output left [-1, 1] at sample {i}: {sample}"
            );
        }
    }
}
