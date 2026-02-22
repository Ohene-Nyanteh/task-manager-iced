pub fn chunk_text(text: &str) -> Vec<String> {
    // Clean text
    let cleaned = text
        .replace('\u{FEFF}', "") // BOM
        .replace('\u{200B}', "") // zero-width space
        .replace('\u{00A0}', " ") // non-breaking space
        .replace('\u{2009}', " ") // thin space
        .replace('•', ".") // bullet to period
        .replace('·', ".")
        .replace('◦', ".")
        .replace('\u{201C}', "\"") // curly quotes
        .replace('\u{201D}', "\"")
        .replace('\u{2018}', "'")
        .replace('\u{2019}', "'");

    cleaned
        .split(|c| c == '.' || c == '!' || c == '?')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
