use rodio::{Decoder, OutputStreamBuilder, Sink};
use std::{fs::File, io::BufReader, path::PathBuf};

pub fn play_audio(path: &PathBuf) {
    let stream_handle =
        OutputStreamBuilder::open_default_stream().expect("open default audio stream");

    let file = BufReader::new(File::open(path).unwrap());
    let source = Decoder::new(file).unwrap();

    let sink = Sink::connect_new(&stream_handle.mixer());
    sink.append(source);

    // Blocks until audio finishes
    sink.sleep_until_end();
}
