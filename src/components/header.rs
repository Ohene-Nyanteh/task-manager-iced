use iced::{
    Alignment::{self, Center},
    Color, Font,
    Length::Fill,
    Padding,
    font::Weight,
    widget::{Button, Container, Space, button, container, row, text},
};

use crate::{components::icon::icon, data::message::Message};

pub fn header<'a>() -> Container<'a, Message> {
    container(
        row![
            text("PDF READER").center().font(Font {
                weight: Weight::Bold,
                ..Default::default()
            }),
            Space::with_width(Fill),
            row![
                // Toggle UI
                button(
                    icon("", 15)
                        .center()
                        .align_x(Center)
                        .align_y(Center),
                )
                .on_press(Message::ToggleTheme { curr_theme: crate::data::Theme::DARK })
                .padding(Padding::from([5, 10])),
                add_pdfs()
            ]
        ]
        .align_y(Center),
    )
    .width(Fill)
    .padding(5.0)
    .align_x(Alignment::End)
    .style(|_| container::Style {
        background: Some(Color::from_rgb8(220, 220, 220).into()),
        ..container::Style::default()
    })
    .into()
}

fn add_pdfs<'a>() -> Button<'a, Message> {
    button(
        icon("\u{e145}", 15)
            .center()
            .align_x(Center)
            .align_y(Center),
    )
    .on_press(Message::AddPDF)
    .padding(Padding::from([5, 10]))
}
