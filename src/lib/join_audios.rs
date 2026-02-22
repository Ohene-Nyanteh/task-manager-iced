use hound::{WavReader, WavWriter, WavSpec};

pub fn join_wav_files(input_files: &[&str], output_file: &str) {
    let mut samples: Vec<i16> = Vec::new();
    let mut spec: Option<WavSpec> = None;

    for file in input_files {
        let mut reader = WavReader::open(file).unwrap();
        if spec.is_none() {
            spec = Some(reader.spec());
        }
        samples.extend(reader.samples::<i16>().map(|s| s.unwrap()));
    }

    let mut writer = WavWriter::create(output_file, spec.unwrap()).unwrap();
    for sample in samples {
        writer.write_sample(sample).unwrap();
    }
}