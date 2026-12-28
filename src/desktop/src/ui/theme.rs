use crate::model::ThemeMode;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub elevated: u32,
    pub border: u32,
    pub divider: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_fill: u32,
    pub accent_hover: u32,
    pub accent_text: u32,
    pub accent_soft: u32,
    pub accent_border: u32,
    pub primary_fill: u32,
    pub primary_hover: u32,
    pub primary_text: u32,
    pub primary_soft: u32,
    pub primary_border: u32,
    pub brand_spark: u32,
    pub blue: u32,
    pub blue_soft: u32,
    pub blue_border: u32,
    pub red: u32,
    pub red_soft: u32,
    pub red_border: u32,
    pub creator_mark: u32,
    pub scrim: u32,
}

impl Palette {
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            // Eye-Comfort Studio (Dark) — soft obsidian charcoal, raised slate active pills, matte ember CTAs
            ThemeMode::Dark => Self {
                bg: 0x14161a,
                surface: 0x1b1e24,
                surface_hover: 0x242830,
                elevated: 0x21252d,
                border: 0x2d323c,
                divider: 0x252a33,
                text: 0xe4e7ee,
                muted: 0x9aa2b1,
                accent: 0xd8dde8,
                accent_fill: 0x323946,
                accent_hover: 0x3e4757,
                accent_text: 0xf2f4f8,
                accent_soft: 0x242933,
                accent_border: 0x464f60,
                primary_fill: 0xc2462d,
                primary_hover: 0xad3b24,
                primary_text: 0xfcfaf8,
                primary_soft: 0x271c1a,
                primary_border: 0x5e342c,
                brand_spark: 0xe6725a,
                blue: 0x7aaef2,
                blue_soft: 0x182230,
                blue_border: 0x2b3e5a,
                red: 0xe3848f,
                red_soft: 0x281b1e,
                red_border: 0x523037,
                creator_mark: 0xa9c9a1,
                scrim: 0x0a0c1088,
            },
            // Eye-Comfort Studio (Light) — warm matte paper/stone surfaces, soft charcoal ink, matte ember CTAs
            ThemeMode::Light => Self {
                bg: 0xeceae4,
                surface: 0xf5f3ee,
                surface_hover: 0xe5e2da,
                elevated: 0xf9f8f4,
                border: 0xd6d2c8,
                divider: 0xdfdcd3,
                text: 0x23211e,
                muted: 0x5e5a53,
                accent: 0x292724,
                accent_fill: 0x34322e,
                accent_hover: 0x47443e,
                accent_text: 0xf8f7f3,
                accent_soft: 0xe3e0d7,
                accent_border: 0xc4bfb3,
                primary_fill: 0xbf452c,
                primary_hover: 0xa63922,
                primary_text: 0xfdfbfa,
                primary_soft: 0xf3e4df,
                primary_border: 0xdcb5a9,
                brand_spark: 0xb23b23,
                blue: 0x2a5cb8,
                blue_soft: 0xe5ecf6,
                blue_border: 0xbdcee9,
                red: 0xb3384a,
                red_soft: 0xf4e6e8,
                red_border: 0xdfb8be,
                creator_mark: 0x365942,
                scrim: 0x1c1a1738,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel_linear(c: u32) -> f64 {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }

    fn relative_luminance(rgb: u32) -> f64 {
        let r = channel_linear((rgb >> 16) & 0xff);
        let g = channel_linear((rgb >> 8) & 0xff);
        let b = channel_linear(rgb & 0xff);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contrast_ratio(a: u32, b: u32) -> f64 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn palettes_meet_wcag_aa_contrast() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let p = Palette::for_mode(mode);
            let pairs = [
                ("text/bg", p.text, p.bg),
                ("text/surface", p.text, p.surface),
                ("text/elevated", p.text, p.elevated),
                ("muted/bg", p.muted, p.bg),
                ("muted/surface", p.muted, p.surface),
                ("muted/elevated", p.muted, p.elevated),
                ("accent/bg", p.accent, p.bg),
                ("accent/surface", p.accent, p.surface),
                ("accent/accent_soft", p.accent, p.accent_soft),
                ("accent_text/accent_fill", p.accent_text, p.accent_fill),
                ("accent_text/accent_hover", p.accent_text, p.accent_hover),
                ("primary_text/primary_fill", p.primary_text, p.primary_fill),
                (
                    "primary_text/primary_hover",
                    p.primary_text,
                    p.primary_hover,
                ),
                ("brand_spark/primary_soft", p.brand_spark, p.primary_soft),
                ("brand_spark/bg", p.brand_spark, p.bg),
                ("blue/bg", p.blue, p.bg),
                ("blue/blue_soft", p.blue, p.blue_soft),
                ("red/bg", p.red, p.bg),
                ("red/red_soft", p.red, p.red_soft),
                ("creator_mark/bg", p.creator_mark, p.bg),
                ("creator_mark/elevated", p.creator_mark, p.elevated),
            ];
            for (name, fg, bg) in pairs {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{mode:?} {name} contrast {ratio:.2}:1 is below WCAG AA 4.5:1"
                );
            }
        }
    }
}
