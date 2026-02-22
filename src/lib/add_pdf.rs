use std::{fs::File, os::unix::fs::MetadataExt, path::Path};

use crate::{
    data::{AppState, PdfFile},
    lib::file_system::handle_file,
};

pub fn add_pdf(state: &mut AppState) {
    let files = match handle_file() {
        Some(files) => files,
        None => {
            println!("No files selected / file picker cancelled");
            return;
        }
    };

    for f_path in files {
        let file = match File::open(&f_path) {
            Ok(file) => {
                let path = Path::new(&f_path);
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown.pdf");

                let current_index = state.pdfs.len();

                match file.metadata() {
                    Ok(metadata) => PdfFile {
                        index: current_index,
                        name: file_name.to_string(),
                        location: f_path.clone(),
                        number_of_pages: 0,
                        size: metadata.size(),
                    },
                    Err(error) => panic!("Problem reading metadata: {error:?}"),
                }
            }
            Err(error) => panic!("Problem opening the file: {error:?}"),
        };

        state.pdfs.push(file);
    }
}
