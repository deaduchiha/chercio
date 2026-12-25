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
            // Pure Monochrome Chrome (Dark) — stark pitch surfaces, white primary controls, one Signal spark
            ThemeMode::Dark => Self {
                bg: 0x09090b,
                surface: 0x111114,
                surface_hover: 0x1c1c21,
                elevated: 0x16161a,
                border: 0x26262c,
                divider: 0x1e1e24,
                text: 0xfafafa,
                muted: 0x94949e,
                accent: 0xfafafa,
                accent_fill: 0xfafafa,
                accent_hover: 0xe4e4e7,
                accent_text: 0x09090b,
                accent_soft: 0x1e1e24,
                accent_border: 0x3f3f46,
                primary_fill: 0xff4d2e,
                primary_hover: 0xff6647,
                primary_text: 0x09090b,
                primary_soft: 0x261411,
                primary_border: 0x6b281d,
                brand_spark: 0xff4d2e,
                blue: 0x6ea8fe,
                blue_soft: 0x111824,
                blue_border: 0x243b5e,
                red: 0xf0717e,
                red_soft: 0x211316,
                red_border: 0x572830,
                creator_mark: 0xb6d6ad,
                scrim: 0x00000080,
            },
            // Pure Monochrome Chrome (Light) — 3-tier cool neutral elevation, black primary controls, one Signal spark
            ThemeMode::Light => Self {
                bg: 0xf6f6f8,
                surface: 0xffffff,
                surface_hover: 0xf0f0f4,
                elevated: 0xffffff,
                border: 0xe2e2e7,
                divider: 0xe8e8ed,
                text: 0x09090b,
                muted: 0x5c5c66,
                accent: 0x09090b,
                accent_fill: 0x09090b,
                accent_hover: 0x27272a,
                accent_text: 0xffffff,
                accent_soft: 0xebebf0,
                accent_border: 0xcfcfd6,
                primary_fill: 0xd93016,
                primary_hover: 0xb8240e,
                primary_text: 0xffffff,
                primary_soft: 0xfff0ed,
                primary_border: 0xf4bdb2,
                brand_spark: 0xcf2b12,
                blue: 0x2563eb,
                blue_soft: 0xf2f6ff,
                blue_border: 0xc2d7fb,
                red: 0xc92a42,
                red_soft: 0xfff3f4,
                red_border: 0xf2c2c9,
                creator_mark: 0x36573e,
                scrim: 0x09090b28,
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
