use crate::data::ICON_FONT;

pub fn icon<'a>(code: &'a str, size: u16) -> iced::widget::Text<'a> {
    iced::widget::text(code)
        .font(ICON_FONT)
        .size(size)
}