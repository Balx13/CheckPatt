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


use std::{fs, io, path::PathBuf};

pub struct AppPaths {
    pub config: PathBuf,    // felhasználói beállítások
    pub userdata: PathBuf,  // felhasználói adatok
    pub datas: PathBuf,     // közös adatok (themes.ron, ...)
    pub databases: PathBuf, // sakk-adatbázisok: datas/db
    pub engines: PathBuf,   // sakkmotorok: datas/engines
    pub cache: PathBuf,
    pub logs: PathBuf,
}

impl AppPaths {
    pub fn installed() -> Self {
        let mut appid = crate::APPLICATION_ID.split('.');
        let dirs = directories::ProjectDirs::from(
            appid.next().unwrap(), // org
            appid.next().unwrap(), // balx13
            appid.next().unwrap()  // checkpatt
        )
            .expect("nem található a felhasználó home könyvtára");
        drop(appid); // Nem kell.
        let datas = dirs.data_local_dir().join("datas");
        Self {
            config: dirs.config_dir().to_path_buf(),
            userdata: dirs.data_dir().to_path_buf(),
            databases: datas.join("db"),
            engines: datas.join("engines"),
            cache: dirs.cache_dir().to_path_buf(),
            logs: dirs.data_local_dir().join("logs"),
            datas,
        }
    }

    pub fn portable() -> Self {
        let datas = PathBuf::from("datas");
        Self {
            config: PathBuf::from("config"),
            userdata: PathBuf::from("userdata"),
            databases: datas.join("db"),
            engines: datas.join("engines"),
            cache: PathBuf::from("cache"),
            logs: PathBuf::from("logs"),
            datas,
        }
    }

    pub fn init(&self) -> io::Result<()> {
        for dir in [
            &self.config,
            &self.userdata,
            &self.datas,
            &self.databases,
            &self.engines,
            &self.cache,
            &self.logs,
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}