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


use std::string::ToString;
use app::App;

mod core;
mod app;
mod ui;

use ui::messages::Message;

const APPLICATION_ID: &str = "org.balx13.checkpatt";

pub fn run() -> iced::Result {
    let default_text_size = App::default_text_size() as f32;

    iced::daemon(
        || {
            let mut app = App::build();

            let (id, open_task) = iced::window::open(
                iced::window::Settings {
                    maximized: true,
                    icon: Some(app.window_icon.clone()),
                    ..iced::window::Settings::default()
                }
            );

            app.window_ids.main = Some(id);

            (app, open_task.map(|_| Message::None))
        },
        App::update,
        App::view,
    )
        .title(|app: &App, window| {
            if Some(window) == app.window_ids.about {
                "About".to_string()
            } else {
                "CheckPatt".to_string()
            }
        })
        .subscription(App::subscription)
        .settings(iced::Settings {
            default_font: iced::Font::DEFAULT,
            default_text_size: iced::Pixels(default_text_size),
            ..iced::Settings::default()
        })
        .run()
}