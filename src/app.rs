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


pub mod paths;
pub mod read;
pub mod themes;
mod assets;

use paths::AppPaths;
use themes::{ColorPalette, Mode, Theme};
use crate::ui::messages::{TabId, Message, About};

#[derive(Debug, serde::Deserialize)]
pub struct ThemeSettings {
    selected: usize,
    mode: Mode
}

pub struct AboutWindow {
    pub show_third_party_licenses: bool,
    pub gplv3url: String,
    pub thirdpartyurl: String,
}

impl Default for AboutWindow {
    fn default() -> Self {
        Self {
            show_third_party_licenses: false,
            gplv3url: "https://www.gnu.org/licenses/gpl-3.0.html".to_string(),
            thirdpartyurl: "https://codeberg.org/Balx13/CheckPatt/src/branch/main/THIRD-PARTY-LICENSES.txt".to_string()
        }
    }
}

pub struct WindowIDs {
    pub main: Option<iced::window::Id>,
    pub about: Option<iced::window::Id>,
}

pub struct App {
    pub paths: AppPaths,
    pub themes: Vec<Theme>,
    pub thm_settings: ThemeSettings,

    pub active_tab: TabId,
    pub assets: assets::Assets,

    pub window_ids: WindowIDs,

    pub about_window: AboutWindow,

    pub window_icon: iced::window::Icon,
}

impl App {
    fn paths() -> AppPaths {
        if read::installtoml().unwrap() {
            AppPaths::portable()
        } else {
            AppPaths::installed()
        }
    }

    pub fn default_text_size() -> u32 {
        let paths = Self::paths();
        paths.init().unwrap();

        let themes = read::themes(&paths.datas).unwrap();
        let settings = read::themes_settings(&paths.datas).unwrap();
        themes[settings.selected].typography.text.size
    }

    pub fn build() -> Self {
        let paths = Self::paths();
        paths.init().unwrap();

        let themes = read::themes(&paths.datas).unwrap();
        assert!(!themes.is_empty());
        let thm_settings = read::themes_settings(&paths.datas).unwrap();
        let active_tab = TabId::Home;

        let assets = assets::Assets {
            icons: assets::Icons {
                home: read::assets(&paths.datas.join("assets"), "home.svg"),
                settings: read::assets(&paths.datas.join("assets"), "settings.svg"),
            }
        };

        let window_icon = read::window_icon(&paths.datas.join("assets")).unwrap();

        Self {
            paths,
            themes,
            thm_settings,
            active_tab,
            assets,
            window_ids: WindowIDs { main: None, about: None },
            about_window: AboutWindow::default(),
            window_icon,
        }
    }

    pub fn theme(&self) -> &Theme {
        &self.themes[self.thm_settings.selected]
    }

    pub fn palette(&self) -> &ColorPalette {
        self.theme().palette(self.thm_settings.mode)
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::window::close_events().map(Message::WindowClosed)
    }
}
