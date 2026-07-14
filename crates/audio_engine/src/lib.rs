use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BuildStreamError, DefaultStreamConfigError, PlayStreamError, SampleFormat, Stream};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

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

impl SvfState {
    pub fn process(&mut self, input: f32, cutoff: f32, resonance: f32, sample_rate: f32) -> f32 {
        // f = 2*sin(pi*cutoff/sample_rate) の近似。cutoffがナイキストに近いと不安定になるため
        // 安全域にクランプする（sample_rate/4程度まで）。
        let cutoff = cutoff.clamp(20.0, sample_rate * 0.45);
        let f = (2.0 * std::f32::consts::PI * cutoff / sample_rate).clamp(0.0, 1.9);
        // resonance(0..1, 大きいほど鋭い) -> damping(小さいほど鋭い、安定域[0.05, 2.0])。
        let q = (2.0 - resonance.clamp(0.0, 0.95) * 1.95).clamp(0.05, 2.0);

        let high = input - self.low - q * self.band;
        self.band += f * high;
        self.low += f * self.band;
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

    let osc = osc_step(&mut voice.osc_phase, freq, sample_rate, waveform);

    let lfo = osc_step(&mut voice.lfo_phase, lfo_rate, sample_rate, Waveform::Sine);
    let modulated_cutoff = (cutoff * (1.0 + lfo_depth * lfo)).clamp(20.0, sample_rate * 0.45);
    let filtered = voice
        .filter
        .process(osc, modulated_cutoff, resonance, sample_rate);

    let env = voice
        .env
        .process(gate, attack, decay, sustain, release, sample_rate);

    filtered * env * gain
}

fn fill_buffer(data: &mut [f32], channels: usize, shared: &SharedParams, voice: &mut Voice, sample_rate: f32) {
    for frame in data.chunks_mut(channels) {
        let sample = process_voice(voice, shared, sample_rate);
        for out in frame.iter_mut() {
            *out = sample;
        }
    }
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
}
