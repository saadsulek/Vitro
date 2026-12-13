use gpui::{Hsla, Rgba, hsla, rgba};
use vitro_core::{TagColor, ThemeMode};

/// Minimalist monochrome theme tokens supporting Grey (soft graphite dark),
/// Black (OLED pure dark), White (crisp light), and System (macOS Dark -> Grey, Light -> White).
#[derive(Debug, Clone, Copy)]
pub struct VitroTheme {
    pub dark: bool,
    pub reduce_transparency: bool,

    // Crisp opaque neutral surfaces
    pub window_wash: Rgba,
    pub sidebar_bg: Rgba,
    pub header_bg: Rgba,
    pub content_bg: Rgba,
    pub inspector_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover_bg: Rgba,
    pub card_selected_bg: Rgba,
    pub pill_bg: Rgba,
    pub pill_hover_bg: Rgba,
    pub pill_active_bg: Rgba,
    pub input_bg: Rgba,
    pub canvas_bg: Rgba,
    pub status_bg: Rgba,
    pub modal_backdrop: Rgba,
    pub modal_bg: Rgba,

    // Hairline borders
    pub border_subtle: Rgba,
    pub border_specular: Rgba,
    pub border_selected: Rgba,

    // Typography hierarchy
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub text_on_accent: Rgba,

    // Semantic & soft accent tones
    pub accent_soft: Rgba,
    pub danger: Rgba,

    // Icon tones
    pub icon_primary: Rgba,
    pub icon_muted: Rgba,
    pub folder_color: Rgba,
}

impl VitroTheme {
    pub fn from_mode(mode: ThemeMode, system_dark: bool, reduce_transparency: bool) -> Self {
        let resolved = match mode {
            ThemeMode::System => {
                if system_dark {
                    ThemeMode::Grey
                } else {
                    ThemeMode::White
                }
            }
            other => other,
        };

        match resolved {
            ThemeMode::Grey => Self {
                dark: true,
                reduce_transparency,
                window_wash: rgba(0x1C1C1EFF),
                sidebar_bg: rgba(0x232325FF),
                header_bg: rgba(0x242426FF),
                content_bg: rgba(0x1C1C1EFF),
                inspector_bg: rgba(0x232325FF),
                card_bg: rgba(0x2A2A2DFF),
                card_hover_bg: rgba(0x333336FF),
                card_selected_bg: rgba(0x3C3C40FF),
                pill_bg: rgba(0x2E2E31FF),
                pill_hover_bg: rgba(0x39393DFF),
                pill_active_bg: rgba(0xF2F2F5FF),
                input_bg: rgba(0x2A2A2DFF),
                canvas_bg: rgba(0x252528FF),
                status_bg: rgba(0x212123FF),
                modal_backdrop: rgba(0x00000088),
                modal_bg: rgba(0x242426FF),
                border_subtle: rgba(0xFFFFFF16),
                border_specular: rgba(0xFFFFFF2C),
                border_selected: rgba(0xFFFFFF66),
                text_primary: rgba(0xF2F2F5FF),
                text_secondary: rgba(0xAEAEB2FF),
                text_muted: rgba(0x7E7E84FF),
                text_on_accent: rgba(0x1C1C1EFF),
                accent_soft: rgba(0xFFFFFF18),
                danger: rgba(0xE85C54FF),
                icon_primary: rgba(0xE6E6EAFF),
                icon_muted: rgba(0x94949AFF),
                folder_color: rgba(0x5CA9F8FF),
            },
            ThemeMode::Black => Self {
                dark: true,
                reduce_transparency,
                window_wash: rgba(0x0A0A0AFF),
                sidebar_bg: rgba(0x0F0F0FFF),
                header_bg: rgba(0x0F0F0FFF),
                content_bg: rgba(0x0A0A0AFF),
                inspector_bg: rgba(0x0F0F0FFF),
                card_bg: rgba(0x141414FF),
                card_hover_bg: rgba(0x1C1C1CFF),
                card_selected_bg: rgba(0x232323FF),
                pill_bg: rgba(0x191919FF),
                pill_hover_bg: rgba(0x242424FF),
                pill_active_bg: rgba(0xF5F5F5FF),
                input_bg: rgba(0x151515FF),
                canvas_bg: rgba(0x121212FF),
                status_bg: rgba(0x0C0C0CFF),
                modal_backdrop: rgba(0x000000A8),
                modal_bg: rgba(0x121212FF),
                border_subtle: rgba(0xFFFFFF16),
                border_specular: rgba(0xFFFFFF2A),
                border_selected: rgba(0xFFFFFF5C),
                text_primary: rgba(0xF5F5F5FF),
                text_secondary: rgba(0xA3A3A3FF),
                text_muted: rgba(0x6B6B6BFF),
                text_on_accent: rgba(0x0A0A0AFF),
                accent_soft: rgba(0xFFFFFF16),
                danger: rgba(0xE5534BFF),
                icon_primary: rgba(0xE5E5E5FF),
                icon_muted: rgba(0x888888FF),
                folder_color: rgba(0x56A3F5FF),
            },
            ThemeMode::White | ThemeMode::System => Self {
                dark: false,
                reduce_transparency,
                window_wash: rgba(0xFFFFFFFF),
                sidebar_bg: rgba(0xF6F6F7FF),
                header_bg: rgba(0xFAFAFBFF),
                content_bg: rgba(0xFFFFFFFF),
                inspector_bg: rgba(0xF8F8F9FF),
                card_bg: rgba(0xF4F4F5FF),
                card_hover_bg: rgba(0xEBEBECFF),
                card_selected_bg: rgba(0xE2E2E5FF),
                pill_bg: rgba(0xEFEFF1FF),
                pill_hover_bg: rgba(0xE4E4E7FF),
                pill_active_bg: rgba(0x141416FF),
                input_bg: rgba(0xF2F2F4FF),
                canvas_bg: rgba(0xF3F3F5FF),
                status_bg: rgba(0xF6F6F7FF),
                modal_backdrop: rgba(0x00000052),
                modal_bg: rgba(0xFFFFFFFF),
                border_subtle: rgba(0x00000014),
                border_specular: rgba(0x00000028),
                border_selected: rgba(0x00000066),
                text_primary: rgba(0x141416FF),
                text_secondary: rgba(0x525256FF),
                text_muted: rgba(0x84848AFF),
                text_on_accent: rgba(0xFFFFFFFF),
                accent_soft: rgba(0x0000000F),
                danger: rgba(0xCC2E2EFF),
                icon_primary: rgba(0x222226FF),
                icon_muted: rgba(0x737378FF),
                folder_color: rgba(0x2E86E5FF),
            },
        }
    }

    /// Native sRGB background tuple for `NSWindow::setBackgroundColor`.
    pub fn window_bg_rgb(&self) -> (f64, f64, f64) {
        (
            self.window_wash.r as f64,
            self.window_wash.g as f64,
            self.window_wash.b as f64,
        )
    }

    pub fn tag_color(&self, color: TagColor) -> Rgba {
        match color {
            TagColor::Red => rgba(0xE04F47FF),
            TagColor::Orange => rgba(0xE08B35FF),
            TagColor::Yellow => rgba(0xD4A72CFF),
            TagColor::Green => rgba(0x3AA757FF),
            TagColor::Blue => rgba(0x5282C8FF),
            TagColor::Purple => rgba(0x9867C5FF),
            TagColor::Gray => rgba(0x8A8A8AFF),
            TagColor::None => self.text_muted,
        }
    }

    pub fn rgb_to_hsla(r: u8, g: u8, b: u8) -> Hsla {
        let rf = r as f32 / 255.0;
        let gf = g as f32 / 255.0;
        let bf = b as f32 / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let l = (max + min) * 0.5;
        if (max - min).abs() < f32::EPSILON {
            return hsla(0.0, 0.0, l, 1.0);
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - rf).abs() < f32::EPSILON {
            (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
        } else if (max - gf).abs() < f32::EPSILON {
            (bf - rf) / d + 2.0
        } else {
            (rf - gf) / d + 4.0
        };
        h /= 6.0;
        hsla(h, s, l, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_modes_resolve_distinct_surfaces() {
        let grey = VitroTheme::from_mode(ThemeMode::Grey, false, false);
        let black = VitroTheme::from_mode(ThemeMode::Black, false, false);
        let white = VitroTheme::from_mode(ThemeMode::White, true, false);
        let sys_dark = VitroTheme::from_mode(ThemeMode::System, true, false);
        let sys_light = VitroTheme::from_mode(ThemeMode::System, false, false);

        assert!(grey.dark);
        assert!(black.dark);
        assert!(!white.dark);
        assert!(sys_dark.dark);
        assert!(!sys_light.dark);

        // Grey is noticeably softer than Black OLED pitch black.
        assert!(grey.content_bg.r > black.content_bg.r);
        assert_eq!(sys_dark.content_bg, grey.content_bg);
        assert_eq!(sys_light.content_bg, white.content_bg);
        assert!(white.content_bg.r > 0.95);

        // Folders use a distinct blue hue so they clearly stand out from neutral files/documents.
        for theme in [grey, black, white] {
            assert!(theme.folder_color.b > theme.folder_color.r + 0.25);
        }
    }
}
