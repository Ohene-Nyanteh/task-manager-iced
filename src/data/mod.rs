use std::path::{Path, PathBuf};

use crate::{
    components::{header::header, pdfs::view_pdfs},
    data::message::Message,
    lib::{
        add_pdf, chunk_text::chunk_text, join_audios::join_wav_files, play_audio::play_audio,
        remove_pdf::remove_pdf,
    },
    tts::{self, SpeakOptionsBuilder, Voice, path::tts_assets_dir, speak},
};
use iced::{
    Border, Color, Element, Font,
    Length::Fill,
    border::Radius,
    widget::{column, container},
};

pub mod message;
pub const ICON_FONT: Font = Font::with_name("Material Icons");

#[derive(Debug, Clone)]
pub struct PdfFile {
    pub index: usize,
    pub name: String,
    pub size: u64,
    pub number_of_pages: i32,
    pub location: String,
}

#[derive(Default, Debug, Clone)]
pub enum Theme {
    #[default]
    LIGHT,
    DARK,
}

#[derive(Default, Debug, Clone)]
pub struct AppState {
    pub pdfs: Vec<PdfFile>,
    pub theme: Theme,
}

impl AppState {
    pub fn view(&self) -> Element<'_, Message> {
        let elements = view_pdfs(&self.pdfs);
        column![
            header(),
            container(
                container(elements)
                    .width(Fill)
                    .height(Fill)
                    .padding(10.0)
                    .style(|_| container::Style {
                        background: Some(Color::from_rgb8(245, 245, 245).into()),
                        border: Border {
                            radius: Radius::from(10.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
            )
            .padding(20.0)
            .width(Fill)
            .height(Fill),
        ]
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub fn update(&mut self, message: Message) -> () {
        match message {
            Message::AddPDF => add_pdf::add_pdf(self),
            Message::OpenPDF { pdf_file } => {
                let name = pdf_file.name;
                let index = pdf_file.index;

                println!("{index} - {name}")
            }
            Message::ReadPDF { pdf_file } => {
                let name = pdf_file.name;
                let trimmed = &name[..name.len() - 4];
                let location = pdf_file.location;

                // With options
                let assets = tts_assets_dir();
                let piper_path = assets.join("piper");

                let bytes = std::fs::read(location).unwrap();
                let out = pdf_extract::extract_text_from_mem(&bytes).unwrap();

                let chunks = chunk_text(&out); // safe size for Piper
                let mut paths: Vec<String> = vec![];

                for (i, chunk) in chunks.iter().enumerate() {
                    let output = format!("/tmp/{}_{}.wav", trimmed, i);
                    println!("text: {chunk}");

                    let options = SpeakOptionsBuilder::new()
                        .voice(Voice::RyanHigh)
                        .piper_binary(piper_path.clone())
                        .voices_dir(assets.clone())
                        .output_file(&output)
                        .build();

                    match speak(chunk, &options) {
                        Ok(()) => {
                            paths.push(output);
                        }
                        Err(e) => {
                            println!("An Error Occured! {e}")
                        }
                    };
                }

                // join audio
                let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
                join_wav_files(&path_refs, &format!("/tmp/{}.wav", trimmed));

                // play audio
                play_audio(&PathBuf::from(format!("/tmp/{}.wav", trimmed)));
            }
            Message::RemovePDF { pdf_file } => {
                remove_pdf(&pdf_file, self);
            }
            Message::ToggleTheme { curr_theme } => match curr_theme {
                Theme::LIGHT => self.theme = Theme::DARK,
                Theme::DARK => self.theme = Theme::LIGHT,
            },
        }
    }
}
