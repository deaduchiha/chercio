use gpui::{App, Image, ImageFormat, RenderImage};
use std::sync::Arc;
macro_rules! roster {
    ($(($key:literal,$slug:literal,$en:literal,$fa:literal,$tags:expr,$rates:expr)),+ ,) => {
        const PNGS:&[&[u8]]=&[$(include_bytes!(concat!($slug,".png"))),+];
    }
}
include!("../../../../assets/champions/16.24.1/roster.in");

pub fn empty() -> Vec<Option<Arc<RenderImage>>> {
    vec![None; PNGS.len()]
}

pub fn get(cache: &mut [Option<Arc<RenderImage>>], id: usize, cx: &App) -> Arc<RenderImage> {
    if let Some(img) = &cache[id] {
        return img.clone();
    }
    let decoded = Image::from_bytes(ImageFormat::Png, PNGS[id].to_vec())
        .to_image_data(cx.svg_renderer())
        .expect("Invalid embedded champion image");
    cache[id] = Some(decoded.clone());
    decoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_cache_starts_empty_for_full_roster() {
        let cache = empty();
        assert_eq!(cache.len(), draft_core::CHAMPIONS.len());
        assert!(cache.iter().all(Option::is_none));
    }
}
