use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BuildStreamError, DefaultStreamConfigError, PlayStreamError, SampleFormat, Stream};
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
