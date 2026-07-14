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
// Phase 1: 音が出る最小シンセ（Oscillator -> Gain -> Destination の固定グラフ）。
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

/// ECS(UI/編集)側とオーディオスレッドが共有するパラメータ。ノブ操作・鍵盤操作は
/// ここへ書き込むだけで、オーディオコールバックが次のバッファから即座に反映する。
pub struct SharedParams {
    /// 発音中の周波数（Hz）。
    pub freq: AtomicF32,
    /// ユーザーが設定するゲイン（0.0〜1.0、ノブに相当）。
    pub gain: AtomicF32,
    /// 鍵盤のnote-on/off。
    pub gate: AtomicBool,
}

impl SharedParams {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            freq: AtomicF32::new(440.0),
            gain: AtomicF32::new(0.6),
            gate: AtomicBool::new(false),
        })
    }
}

/// 1サンプル分のサイン波を生成し、位相を進める。
pub fn sine_step(phase: &mut f32, freq: f32, sample_rate: f32) -> f32 {
    let sample = (*phase * std::f32::consts::TAU).sin();
    *phase += freq / sample_rate;
    if *phase >= 1.0 {
        *phase -= 1.0;
    }
    sample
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

        let mut phase: f32 = 0.0;
        // クリック回避用の平滑化ゲイン（実際に出す音量）。目標値(gain*gate)へ毎サンプル
        // 少しずつ追従させる。
        let mut smoothed_gain: f32 = 0.0;
        let smoothing_coeff: f32 = 0.001;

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
                fill_buffer(
                    data,
                    channels,
                    &shared,
                    &mut phase,
                    &mut smoothed_gain,
                    smoothing_coeff,
                    sample_rate,
                );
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

fn fill_buffer(
    data: &mut [f32],
    channels: usize,
    shared: &SharedParams,
    phase: &mut f32,
    smoothed_gain: &mut f32,
    smoothing_coeff: f32,
    sample_rate: f32,
) {
    let freq = shared.freq.load(Ordering::Relaxed);
    let target_gain = if shared.gate.load(Ordering::Relaxed) {
        shared.gain.load(Ordering::Relaxed)
    } else {
        0.0
    };

    for frame in data.chunks_mut(channels) {
        *smoothed_gain += (target_gain - *smoothed_gain) * smoothing_coeff;
        let sample = sine_step(phase, freq, sample_rate) * *smoothed_gain;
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
    fn sine_step_produces_oscillating_nonzero_signal() {
        let mut phase = 0.0f32;
        let sample_rate = 48_000.0;
        let freq = 440.0;
        let samples: Vec<f32> = (0..200)
            .map(|_| sine_step(&mut phase, freq, sample_rate))
            .collect();

        assert!(samples.iter().any(|s| s.abs() > 0.01));
        assert!(samples.iter().all(|s| (-1.0..=1.0).contains(s)));
        let max = samples.iter().cloned().fold(f32::MIN, f32::max);
        let min = samples.iter().cloned().fold(f32::MAX, f32::min);
        assert!(max - min > 1.0, "signal should oscillate across a wide range");
    }

    #[test]
    fn fill_buffer_respects_gate_and_gain() {
        let shared = SharedParams::new();
        shared.freq.store(440.0, Ordering::Relaxed);
        shared.gain.store(1.0, Ordering::Relaxed);
        shared.gate.store(true, Ordering::Relaxed);

        let mut phase = 0.0f32;
        let mut smoothed_gain = 0.0f32;
        let mut data = vec![0.0f32; 2 * 2000]; // stereo, 2000 frames -> enough for smoothing to ramp up
        fill_buffer(&mut data, 2, &shared, &mut phase, &mut smoothed_gain, 0.01, 48_000.0);

        assert!(
            data.iter().any(|s| s.abs() > 0.1),
            "expected audible output once gate is open and smoothing has ramped up"
        );

        shared.gate.store(false, Ordering::Relaxed);
        let mut data2 = vec![0.0f32; 2 * 5000];
        fill_buffer(&mut data2, 2, &shared, &mut phase, &mut smoothed_gain, 0.01, 48_000.0);
        let tail_max = data2[data2.len() - 200..]
            .iter()
            .fold(0.0f32, |acc, s| acc.max(s.abs()));
        assert!(tail_max < 0.05, "signal should fade out after gate closes, got {tail_max}");
    }
}
