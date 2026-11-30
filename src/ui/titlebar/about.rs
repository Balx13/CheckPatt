/*
CheckPatt
Copyright (C) 2026  Balázs André

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <http://www.gnu.org/licenses/>.
*/


use iced::{
    Element, Length, alignment,
    widget::{
        scrollable, svg, container, text, row
    }
};
use iced::theme::default;
use iced::widget::button;
use crate::app::{read, App};
use crate::ui::messages::{Message, About};
use crate::ui::view::default_style;

pub fn view(app: &App) -> Element<'_, Message> {
    let license_text = read::txts(&app.paths.datas, "ThIRD-PARTY-LICENSES.txt").unwrap();
    let logo: iced::widget::Svg<'_, iced::Theme> =
        svg(read::assets(&app.paths.datas.join("assets"), "logo.svg"))
            .width(Length::Fixed(128.0))
            .height(Length::Fixed(128.0));

    let licenses_section: Option<Element<'_, Message>> =
        if app.about_window.show_third_party_licenses {
            Some(
                scrollable(
                    iced::widget::column![
                    iced::widget::button(
                        text("View third-party licenses online")
                    )
                        .on_press(Message::AboutWindow(About::OpenThirdPartyLicensesOnline))
                        .style(button_style()),
                    text(license_text)
                        .wrapping(text::Wrapping::Word)
                        .size(12),
                ]
                        .spacing(8)
                        .align_x(alignment::Horizontal::Center)
                )
                    .height(Length::Fill)
                    .into()
            )
        } else {
            None
        };

    container(
        iced::widget::column![
            logo,
            text("CheckPatt").size(28),
            text(format!("Version: {}", env!("CARGO_PKG_VERSION"))),
            text(format!("Application ID: {}", crate::APPLICATION_ID)),
            text("Creator: Balx13 (Balázs André)"),
            row![
                text("Checkpatt is under "),
                button(container(
                    text("GPL-v3 license")
                    .size(app.theme().typography.text.size)
    ).align_x(alignment::Horizontal::Left)
                )
                    .on_press(Message::AboutWindow(About::OpenGplv3License))
                    .style(text_button_style()),
                text(" or (at your option) later")
            ].spacing(0),
            iced::widget::button(
                iced::widget::text("Third-party licenses"))
                    .on_press(Message::AboutWindow(About::ToggleThirdPartyLicenses))
                    .style(button_style()),
            licenses_section,
    ]
            .align_x(alignment::Horizontal::Center)
            .spacing(8)
    )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(default_style(&app))
        .into()
}

pub fn text_button_style(
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    |theme, status| {
        let mut style = button::text(theme, status);
        style.text_color = iced::Color::from_rgb(0.25, 0.55, 1.0);
        style
    }
}

pub fn button_style(
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    button::secondary
}
