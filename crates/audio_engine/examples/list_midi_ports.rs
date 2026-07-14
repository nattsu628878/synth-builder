fn main() {
    let midi_in = midir::MidiInput::new("list-test").unwrap();
    for p in midi_in.ports() {
        println!("IN:  {}", midi_in.port_name(&p).unwrap());
    }
    let midi_out = midir::MidiOutput::new("list-test-out").unwrap();
    for p in midi_out.ports() {
        println!("OUT: {}", midi_out.port_name(&p).unwrap());
    }
}
