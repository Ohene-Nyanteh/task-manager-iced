use crate::data::AppState;
mod data;
mod components;
mod lib;
mod tts;

fn main() -> iced::Result {
    iced::run("PDF-READER", AppState::update, AppState::view)
}
