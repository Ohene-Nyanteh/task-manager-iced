use iced::{
    Alignment::Center,
    Color, Element, Font,
    Length::Fill,
    Padding, Theme,
    font::Weight,
    widget::{Column, Container, Space, button, column, container, row, text},
};

use crate::{
    components::icon::icon,
    data::{PdfFile, message::Message},
};

pub fn view_pdfs<'a>(pdfs_lists: &'a Vec<PdfFile>) -> Column<'a, Message> {
    let rendered_pdfs: Vec<Element<'a, Message>> = pdfs_lists
        .iter()
        .map(|pdf| view_single_pdf(pdf).into())
        .collect();

    column![
        row![
            text("PDFS").size(15.0).center().font(Font {
                weight: Weight::Semibold,
                ..Default::default()
            }),
            Space::with_width(Fill),
            text("Action").size(15.0).center().font(Font {
                weight: Weight::Semibold,
                ..Default::default()
            })
        ]
        .padding(Padding::from([5.0, 10.0])),
        Column::from_vec(rendered_pdfs).width(Fill)
    ]
    .spacing(10)
    .width(Fill)
}

fn view_single_pdf<'b>(pdf: &'b PdfFile) -> Container<'b, Message> {
    container(
        column![
            row![
                text(pdf.name.clone())
                    .style(|_| text::Style {
                        color: Some(Color::from_rgb8(0, 0, 0))
                    })
                    .font(Font {
                        weight: Weight::Semibold,
                        ..Default::default()
                    })
                    .size(14.0),
                Space::with_width(Fill),
                row![
                    button(icon("\u{e037}", 15))
                        .style(|theme: &Theme, status| {
                            let mut style = button::primary(theme, status);
                            style.background = Some(Color::TRANSPARENT.into());
                            style.text_color = Color::from_rgb8(255, 0, 0);
                            style
                        })
                        .on_press(Message::ReadPDF {
                            pdf_file: pdf.clone()
                        })
                        .padding(0.0),
                    button(icon("\u{e8f4}", 15))
                        .style(|theme: &Theme, status| {
                            let mut style = button::primary(theme, status);
                            style.background = Some(Color::TRANSPARENT.into());
                            style.text_color = Color::from_rgb8(0, 255, 0);
                            style
                        })
                        .on_press(Message::OpenPDF {
                            pdf_file: pdf.clone()
                        })
                        .padding(0.0),
                    button(icon("\u{E872}", 15))
                        .style(|theme: &Theme, status| {
                            let mut style = button::primary(theme, status);
                            style.background = Some(Color::TRANSPARENT.into());
                            style.text_color = Color::from_rgb8(255, 0, 0);
                            style
                        })
                        .on_press(Message::RemovePDF {
                            pdf_file: pdf.clone()
                        })
                        .padding(0.0)
                ]
                .spacing(5.0)
            ]
            .align_y(Center),
        ]
        .width(Fill),
    )
    .padding(10)
}
