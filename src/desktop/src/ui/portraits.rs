use gpui::{App, Image, ImageFormat, RenderImage};
use std::sync::Arc;
macro_rules! roster {
    ($(($key:literal,$slug:literal,$en:literal,$fa:literal,$tags:expr,$rates:expr)),+ ,) => {
        const PNGS:&[&[u8]]=&[$(include_bytes!(concat!($slug,".png"))),+];
    }
}
include!("../../../../assets/champions/16.24.1/roster.in");

pub fn load(cx: &App) -> Vec<Arc<RenderImage>> {
    PNGS.iter()
        .map(|png| {
            Image::from_bytes(ImageFormat::Png, png.to_vec())
                .to_image_data(cx.svg_renderer())
                .expect("Invalid embedded champion image")
        })
        .collect()
}
