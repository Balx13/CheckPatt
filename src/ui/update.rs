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


use iced::Task;
use crate::app::App;
use crate::ui::messages::{Message, About};

impl App {
    pub fn update(
        &mut self,
        message: Message,
    ) -> iced::Task<Message> {
        match message {
            Message::None => {},
            Message::TabSelected(tab ) => { self.active_tab = tab; },

            Message::WindowClosed(window) => {
                if Some(window) == self.window_ids.main { return iced::exit(); }
                if Some(window) == self.window_ids.about { self.window_ids.about = None; }
            },

            Message::AboutWindow(About::ShowAbout) => {
                if self.window_ids.about.is_none() {
                    let (id, open_task) = iced::window::open(
                        iced::window::Settings {
                            size: iced::Size::new(600.0, 500.0),
                            icon: Some(self.window_icon.clone()),
                            ..iced::window::Settings::default()
                        }
                    );

                    self.window_ids.about = Some(id);

                    return open_task.map(|_| Message::None);
                }
            },
            Message::AboutWindow(About::ToggleThirdPartyLicenses) => {
                self.about_window.show_third_party_licenses =
                    !self.about_window.show_third_party_licenses
            },

            Message::AboutWindow(About::OpenGplv3License) => {
                let _ = webbrowser::open(self.about_window.gplv3url.as_str());
            },
            Message::AboutWindow(About::OpenThirdPartyLicensesOnline) => {
                let _ = webbrowser::open(self.about_window.thirdpartyurl.as_str());
            }

            _ => {}
        };

        Task::none()
    }
}