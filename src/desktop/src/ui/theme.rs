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
            ThemeMode::Dark => Self {
                bg: 0x0d0d0f,
                surface: 0x141417,
                surface_hover: 0x1e1e23,
                elevated: 0x1a1a1e,
                border: 0x27272c,
                divider: 0x202025,
                text: 0xf4f4f5,
                muted: 0x9b9ba6,
                accent: 0xf25c2a,
                accent_fill: 0xc93b10,
                accent_hover: 0xbd350d,
                accent_text: 0xffffff,
                accent_soft: 0x24140f,
                accent_border: 0x6e2914,
                blue: 0x6ba6fa,
                blue_soft: 0x121924,
                blue_border: 0x253f66,
                red: 0xe56b7a,
                red_soft: 0x221417,
                red_border: 0x5c2a33,
                creator_mark: 0xb6d6ad,
                scrim: 0x00000078,
            },
            ThemeMode::Light => Self {
                bg: 0xffffff,
                surface: 0xf7f7f8,
                surface_hover: 0xeeeef0,
                elevated: 0xffffff,
                border: 0xe4e4e7,
                divider: 0xececef,
                text: 0x111113,
                muted: 0x63636e,
                accent: 0xc93b10,
                accent_fill: 0xc93b10,
                accent_hover: 0xb8340c,
                accent_text: 0xffffff,
                accent_soft: 0xfff3ee,
                accent_border: 0xf6c1ae,
                blue: 0x2563eb,
                blue_soft: 0xf3f7ff,
                blue_border: 0xc3d8fc,
                red: 0xc62e45,
                red_soft: 0xfff4f6,
                red_border: 0xf2c0c8,
                creator_mark: 0x36573e,
                scrim: 0x11111328,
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
                ("muted/bg", p.muted, p.bg),
                ("muted/surface", p.muted, p.surface),
                ("accent/bg", p.accent, p.bg),
                ("accent/surface", p.accent, p.surface),
                ("accent/accent_soft", p.accent, p.accent_soft),
                ("accent_text/accent_fill", p.accent_text, p.accent_fill),
                ("accent_text/accent_hover", p.accent_text, p.accent_hover),
                ("blue/bg", p.blue, p.bg),
                ("red/bg", p.red, p.bg),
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
