use midir::MidiOutput;
use std::thread;
use std::time::Duration;

fn main() {
    let midi_out = MidiOutput::new("midi-send-test").expect("init MidiOutput");
    let ports = midi_out.ports();
    let port = ports
        .iter()
        .find(|p| midi_out.port_name(p).map(|n| n.contains("Midi Through")).unwrap_or(false))
        .expect("Midi Through port not found");
    let name = midi_out.port_name(port).unwrap();
    eprintln!("sending to: {name}");

    let mut conn = midi_out.connect(port, "midi-send-test-conn").expect("connect");

    // Note On C4 (60), velocity 100
    conn.send(&[0x90, 60, 100]).unwrap();
    eprintln!("sent note on 60");
    thread::sleep(Duration::from_millis(800));

    // Legato: Note On E4 (64) while C4 still held (no note off yet)
    conn.send(&[0x90, 64, 90]).unwrap();
    eprintln!("sent note on 64 (legato)");
    thread::sleep(Duration::from_millis(800));

    // Release E4 -> should fall back to C4 (still held)
    conn.send(&[0x80, 64, 0]).unwrap();
    eprintln!("sent note off 64 (fallback to 60)");
    thread::sleep(Duration::from_millis(800));

    // Release C4 -> silence
    conn.send(&[0x80, 60, 0]).unwrap();
    eprintln!("sent note off 60 (silence)");
    thread::sleep(Duration::from_millis(500));
}
