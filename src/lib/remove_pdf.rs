use crate::data::{AppState, PdfFile};

pub fn remove_pdf(pdf: &PdfFile, state: &mut AppState) {
    if pdf.index > state.pdfs.len() {
        return;
    }
    state.pdfs.remove(pdf.index);
}
