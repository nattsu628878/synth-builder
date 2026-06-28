use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat, Stream, StreamConfig};
use midir::{Ignore, MidiInput};
use std::f32::consts::TAU;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() -> Result<(), String> {
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "help".to_string());

    match mode.as_str() {
        "list" => list_devices(),
        "silence" => run_silence(),
        "sine" => run_sine(440.0),
        "midi" => run_midi(),
        _ => {
            print_help();
            Ok(())
        }
    }
}

fn print_help() {
    println!("audio_basics: 学習用ミニサンプル");
    println!("使い方:");
    println!("  cargo run -p audio_basics -- list");
    println!("  cargo run -p audio_basics -- silence");
    println!("  cargo run -p audio_basics -- sine");
    println!("  cargo run -p audio_basics -- midi");
}

fn list_devices() -> Result<(), String> {
    let host = cpal::default_host();
    println!("Host: {:?}", host.id());

    let default_name = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_else(|| "none".to_string());
    println!("Default output: {default_name}");

    println!("Output devices:");
    let devices = host.output_devices().map_err(|e| e.to_string())?;
    for (idx, d) in devices.enumerate() {
        let name = d.name().unwrap_or_else(|_| "unknown".to_string());
        println!("  {idx}: {name}");
    }
    Ok(())
}

fn run_silence() -> Result<(), String> {
    println!("5秒間、無音ストリームを再生します...");
    let stream = build_stream(RenderMode::Silence)?;
    stream.play().map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_secs(5));
    println!("終了");
    Ok(())
}

fn run_sine(freq_hz: f32) -> Result<(), String> {
    println!("5秒間、{freq_hz}Hz のサイン波を再生します...");
    let stream = build_stream(RenderMode::Sine { freq_hz })?;
    stream.play().map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_secs(5));
    println!("終了");
    Ok(())
}

fn run_midi() -> Result<(), String> {
    let midi_state = Arc::new(Mutex::new(MidiState {
        active_notes: Vec::new(),
    }));
    let stream = build_stream(RenderMode::Midi {
        midi_state: Arc::clone(&midi_state),
    })?;

    let mut midi_in = MidiInput::new("audio-basics-midi").map_err(|e| e.to_string())?;
    midi_in.ignore(Ignore::None);
    let ports = midi_in.ports();
    if ports.is_empty() {
        return Err("MIDI入力ポートが見つかりません".to_string());
    }

    println!("利用可能なMIDI入力ポート:");
    for (idx, port) in ports.iter().enumerate() {
        let name = midi_in
            .port_name(port)
            .unwrap_or_else(|_| "unknown".to_string());
        println!("  {idx}: {name}");
    }

    print!("接続するポート番号を入力してください: ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut selected = String::new();
    io::stdin()
        .read_line(&mut selected)
        .map_err(|e| e.to_string())?;
    let selected_idx: usize = selected
        .trim()
        .parse()
        .map_err(|_| "ポート番号は整数で入力してください".to_string())?;
    let port = ports
        .get(selected_idx)
        .ok_or_else(|| format!("ポート番号 {selected_idx} は存在しません"))?;

    let port_name = midi_in
        .port_name(port)
        .unwrap_or_else(|_| "unknown".to_string());
    println!("MIDI入力ポート: {port_name}");
    println!("鍵盤を弾くと音が鳴ります。終了するには Enter を押してください。");

    let state_for_midi = Arc::clone(&midi_state);
    let _midi_conn = midi_in
        .connect(
            port,
            "audio-basics-read-input",
            move |_stamp, message, _| handle_midi_message(message, &state_for_midi),
            (),
        )
        .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;
    println!("終了");
    Ok(())
}

enum RenderMode {
    Silence,
    Sine { freq_hz: f32 },
    Midi { midi_state: Arc<Mutex<MidiState>> },
}

fn build_stream(mode: RenderMode) -> Result<Stream, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "出力デバイスが見つかりません".to_string())?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;

    let channels = supported.channels() as usize;
    let sample_rate = supported.sample_rate().0 as f32;
    let config: StreamConfig = supported.config();

    let state = Arc::new(Mutex::new(SynthState {
        phase: 0.0,
        fixed_freq_hz: match mode {
            RenderMode::Sine { freq_hz } => freq_hz,
            RenderMode::Silence => 0.0,
            RenderMode::Midi { .. } => 0.0,
        },
        sample_rate,
    }));

    let err_fn = |err| eprintln!("stream error: {err}");
    match supported.sample_format() {
        SampleFormat::F32 => {
            let mode = mode;
            let state = Arc::clone(&state);
            device
                .build_output_stream(
                    &config,
                    move |data: &mut [f32], _| render(data, channels, &mode, &state),
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())
        }
        SampleFormat::I16 => {
            let mode = mode;
            let state = Arc::clone(&state);
            device
                .build_output_stream(
                    &config,
                    move |data: &mut [i16], _| render(data, channels, &mode, &state),
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())
        }
        SampleFormat::U16 => {
            let mode = mode;
            let state = Arc::clone(&state);
            device
                .build_output_stream(
                    &config,
                    move |data: &mut [u16], _| render(data, channels, &mode, &state),
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())
        }
        _ => Err("未対応サンプルフォーマットです".to_string()),
    }
}

#[derive(Debug)]
struct SynthState {
    phase: f32,
    fixed_freq_hz: f32,
    sample_rate: f32,
}

#[derive(Debug)]
struct MidiState {
    active_notes: Vec<ActiveNote>,
}

#[derive(Debug)]
struct ActiveNote {
    note: u8,
    freq_hz: f32,
    phase: f32,
}

fn render<T>(data: &mut [T], channels: usize, mode: &RenderMode, state: &Arc<Mutex<SynthState>>)
where
    T: Sample + cpal::FromSample<f32>,
{
    match mode {
        RenderMode::Silence => {
            for sample in data {
                *sample = T::from_sample(0.0);
            }
        }
        RenderMode::Sine { .. } => {
            let mut locked = state.lock().expect("sine state lock");
            for frame in data.chunks_mut(channels) {
                let v = locked.phase.sin() * 0.15;
                locked.phase += TAU * locked.fixed_freq_hz / locked.sample_rate;
                if locked.phase > TAU {
                    locked.phase -= TAU;
                }
                for sample in frame {
                    *sample = T::from_sample(v);
                }
            }
        }
        RenderMode::Midi { midi_state } => {
            let synth = state.lock().expect("synth state lock");
            let mut midi = midi_state.lock().expect("midi state lock");
            for frame in data.chunks_mut(channels) {
                let v = if midi.active_notes.is_empty() {
                    0.0
                } else {
                    let mut mixed = 0.0;
                    for note in &mut midi.active_notes {
                        mixed += note.phase.sin();
                        note.phase += TAU * note.freq_hz / synth.sample_rate;
                        if note.phase > TAU {
                            note.phase -= TAU;
                        }
                    }
                    mixed * (0.15 / midi.active_notes.len() as f32)
                };
                for sample in frame {
                    *sample = T::from_sample(v);
                }
            }
        }
    }
}

fn handle_midi_message(message: &[u8], midi_state: &Arc<Mutex<MidiState>>) {
    if message.len() < 3 {
        return;
    }
    let status = message[0] & 0xF0;
    let note = message[1];
    let velocity = message[2];

    let mut state = midi_state.lock().expect("midi state lock");
    match status {
        0x90 if velocity > 0 => {
            if state.active_notes.iter().all(|n| n.note != note) {
                state.active_notes.push(ActiveNote {
                    note,
                    freq_hz: midi_note_to_hz(note),
                    phase: 0.0,
                });
            }
        }
        0x80 | 0x90 => {
            state.active_notes.retain(|n| n.note != note);
        }
        _ => {}
    }
}

fn midi_note_to_hz(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}
