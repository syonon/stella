use gpui_kit::{AssetSource, Result, SharedString, assets::Assets};
use serde::Deserialize;
use std::borrow::Cow;

pub const ISLAND_DOME: &str = "stella/the-island-stopped.svg";

pub struct PrototypeAssets;

impl AssetSource for PrototypeAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            ISLAND_DOME => Ok(Some(Cow::Borrowed(include_bytes!(
                "../stella-ui/svg/domes/the-island-stopped-s.svg"
            )))),
            _ => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut assets = Assets.list(path)?;
        if ISLAND_DOME.starts_with(path) {
            assets.push(ISLAND_DOME.into());
        }
        Ok(assets)
    }
}

#[derive(Deserialize)]
pub struct SettingsDictionary {
    pub session_name: String,
    pub game_port: String,
}

impl SettingsDictionary {
    pub fn load() -> Result<Self> {
        Ok(serde_json::from_str(include_str!(
            "../assets/settings-ja.json"
        ))?)
    }
}
