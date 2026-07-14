use audio_engine::{spawn_synth_thread, SharedParams};
use std::sync::atomic::Ordering;
use std::time::Duration;

fn main() {
    let shared = SharedParams::new();
    let _ = spawn_synth_thread(shared.clone());

    shared.freq.store(440.0, Ordering::Relaxed);
    shared.gain.store(0.5, Ordering::Relaxed);
    shared.gate.store(true, Ordering::Relaxed);

    std::thread::sleep(Duration::from_millis(1500));

    shared.gate.store(false, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(300));
}
