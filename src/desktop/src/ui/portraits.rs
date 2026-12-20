use draft_core::CHAMPIONS;
use gpui::{App, Image, ImageFormat, RenderImage};
use std::sync::Arc;

// Stable Data Dragon names are independent of the localized display strings.
macro_rules! roster {
    ($($name:literal => $key:literal),*) => {
        fn png(name: &str)-> &'static [u8] {
            match name {
                $($name => include_bytes!(concat!("../../../../assets/champions/16.24.1/", $key, ".png")),)*
                _ => panic!("Missing champion portrait for {name}"),
            }
        }
    };
}
roster!("Jinx"=>"Jinx","Kai’Sa"=>"Kaisa","Samira"=>"Samira","Braum"=>"Braum",
"Lulu"=>"Lulu","Vi"=>"Vi","Leona"=>"Leona","Ashe"=>"Ashe","Garen"=>"Garen",
"Ahri"=>"Ahri","Caitlyn"=>"Caitlyn","Rakan"=>"Rakan","Jhin"=>"Jhin",
"Ezreal"=>"Ezreal","Nautilus"=>"Nautilus","Ornn"=>"Ornn");

pub fn load(cx: &App) -> Vec<Arc<RenderImage>> {
    CHAMPIONS
        .iter()
        .map(|c| {
            Image::from_bytes(ImageFormat::Png, png(c.en).to_vec())
                .to_image_data(cx.svg_renderer())
                .expect("Invalid embedded champion image")
        })
        .collect()
}
