// BevyのGPU初期化を経由しない、audio_engineクレート単体でのMIDI+Audio統合確認用。
//
// 既知の問題（2026-07-14, このArch機のPipeWire+ALSA互換層で観測）:
// spawn_synth_thread()（cpal, ALSA PCM）と spawn_midi_thread()（midir, ALSA sequencer）を
// 同一プロセス内で併用すると、起動順序やタイミングをずらしても cpal 側のオーディオ出力が
// 無音になることがある（`alsa::poll() spuriously returned` が出ることもあれば出ないこともある）。
// 個別には両方とも動作する（tone_test / list_midi_ports 参照）ため、audio_engine自体の
// DSP・MIDIパースロジックの問題ではなく、PipeWireのALSA互換層でPCMとsequencerを同一プロセスの
// 別スレッドから同時に掴んだ時の相互作用が疑わしい。実機のMIDIキーボード（PipeWireのMIDI
// bypassを経由しない本物のALSA rawmidiデバイス）では再現しない可能性がある。今後の課題。
use audio_engine::{spawn_midi_thread, spawn_synth_thread, SharedParams};
use std::time::Duration;

fn main() {
    let shared = SharedParams::new();
    let _ = spawn_synth_thread(shared.clone());
    let _ = spawn_midi_thread(shared.clone());
    eprintln!("headless synth+midi running, waiting for notes...");
    std::thread::sleep(Duration::from_secs(10));
}
