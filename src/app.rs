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
            thirdpartyurl: "".to_string() // A kövi git push után kitöltöm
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
