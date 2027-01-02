use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets::Assets};
use rust_embed::RustEmbed;

const PREFIX: &str = "stella/";

#[derive(RustEmbed)]
#[folder = "stella-ui/svg/"]
struct EmbeddedSvg;

pub struct StellaAssets;

impl AssetSource for StellaAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path.strip_prefix(PREFIX) {
            Some(path) => Ok(EmbeddedSvg::get(path).map(|file| file.data)),
            None => Assets.load(path),
        }
    }

    fn list(&self, prefix: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(prefix)?;
        paths.extend(EmbeddedSvg::iter().filter_map(|path| {
            let path = format!("{PREFIX}{path}");
            path.starts_with(prefix).then(|| path.into())
        }));
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_loads_each_asset_family_and_kit_icons() {
        let assets = StellaAssets;
        for path in [
            "stella/icons/status-running.svg",
            "stella/domes/the-island-stopped-s.svg",
            "stella/sky/overview-empty.svg",
            "icons/check.svg",
        ] {
            let parent = path.rsplit_once('/').unwrap().0;
            assert!(assets.list(parent).unwrap().iter().any(|item| item == path));
            assert!(matches!(assets.load(path).unwrap(), Some(Cow::Borrowed(_))));
        }
        assert!(assets.load("stella/icons/missing.svg").unwrap().is_none());
    }

    #[test]
    fn gpui_renders_embedded_status_icon_pixels() {
        let app = gpui_kit::TestAppContext::single();
        let bytes = StellaAssets
            .load("stella/icons/status-running.svg")
            .unwrap()
            .unwrap();
        let image = app
            .read(|cx| cx.svg_renderer().render_single_frame(&bytes, 1.0))
            .unwrap();
        let pixels = image.as_bytes(0).unwrap();
        assert!(pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] > 0));
    }
}
