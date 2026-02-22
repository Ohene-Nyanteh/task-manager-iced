use crate::data::{PdfFile, Theme};
#[derive(Debug, Clone)]

pub enum Message {
    AddPDF,
    RemovePDF { pdf_file: PdfFile },
    OpenPDF { pdf_file: PdfFile },
    ReadPDF { pdf_file: PdfFile },

    // themes
    ToggleTheme { curr_theme: Theme },
}
