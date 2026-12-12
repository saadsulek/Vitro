use gpui::{Hsla, Rgba, hsla, rgba};
use vitro_core::{FileKind, TagColor};

/// Semantic Liquid Glass color & surface tokens for Light, Dark, and Reduce Transparency modes.
/// Follows Apple HIG semantic layering + Operate mode restraint: accent color is reserved
/// strictly for active selection, primary focus, and status indicators.
#[derive(Debug, Clone, Copy)]
pub struct VitroTheme {
    pub dark: bool,
    pub reduce_transparency: bool,

    // Layered surfaces (translucent over NSGlassEffectView, or solid when Reduce Transparency is on)
    pub window_wash: Rgba,
    pub sidebar_bg: Rgba,
    pub header_bg: Rgba,
    pub content_bg: Rgba,
    pub inspector_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover_bg: Rgba,
    pub card_selected_bg: Rgba,
    pub pill_bg: Rgba,
    pub pill_active_bg: Rgba,
    pub input_bg: Rgba,
    pub canvas_bg: Rgba,
    pub status_bg: Rgba,

    // Specular 1px glass borders
    pub border_subtle: Rgba,
    pub border_specular: Rgba,
    pub border_selected: Rgba,

    // Typography hierarchy (WCAG >= 4.5:1 body contrast)
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub text_on_accent: Rgba,

    // Accent & semantic tones
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub danger: Rgba,
}

impl VitroTheme {
    pub fn new(dark: bool, reduce_transparency: bool) -> Self {
        if dark {
            let a = |alpha: u32| -> u32 {
                if reduce_transparency { 0xFF } else { alpha }
            };
            Self {
                dark: true,
                reduce_transparency,
                window_wash: rgba(0x10131900 | a(0xB8)),
                sidebar_bg: rgba(0x13172000 | a(0x78)),
                header_bg: rgba(0x161B2400 | a(0x88)),
                content_bg: rgba(0x11151D00 | a(0xBC)),
                inspector_bg: rgba(0x151A2400 | a(0xA4)),
                card_bg: rgba(0x1D233000 | a(0xC8)),
                card_hover_bg: rgba(0x252D3D00 | a(0xE0)),
                card_selected_bg: rgba(0x1D355800 | a(0xE6)),
                pill_bg: rgba(0xFFFFFF00 | if reduce_transparency { 0x1E } else { 0x14 }),
                pill_active_bg: rgba(0x2E7CF6FF),
                input_bg: rgba(0x0D111800 | a(0xB0)),
                canvas_bg: rgba(0x0B0E1400 | a(0xE4)),
                status_bg: rgba(0x12161F00 | a(0xC8)),
                border_subtle: rgba(0xFFFFFF18),
                border_specular: rgba(0xFFFFFF2E),
                border_selected: rgba(0x529BFFCC),
                text_primary: rgba(0xF3F6FCFF),
                text_secondary: rgba(0xB5C0D4FF),
                text_muted: rgba(0x7D8A9FFF),
                text_on_accent: rgba(0xFFFFFFFF),
                accent: rgba(0x3B82F6FF),
                accent_soft: rgba(0x3B82F62E),
                danger: rgba(0xF05252FF),
            }
        } else {
            let a = |alpha: u32| -> u32 {
                if reduce_transparency { 0xFF } else { alpha }
            };
            Self {
                dark: false,
                reduce_transparency,
                window_wash: rgba(0xEEF2F800 | a(0xB4)),
                sidebar_bg: rgba(0xF4F7FC00 | a(0x70)),
                header_bg: rgba(0xFFFFFF00 | a(0x90)),
                content_bg: rgba(0xF7F9FC00 | a(0xCC)),
                inspector_bg: rgba(0xFFFFFF00 | a(0xB8)),
                card_bg: rgba(0xFFFFFF00 | a(0xDC)),
                card_hover_bg: rgba(0xFFFFFF00 | a(0xF5)),
                card_selected_bg: rgba(0xE4F0FFFF),
                pill_bg: rgba(0x0F172A00 | if reduce_transparency { 0x14 } else { 0x0D }),
                pill_active_bg: rgba(0x007AFFFF),
                input_bg: rgba(0xFFFFFF00 | a(0xD8)),
                canvas_bg: rgba(0xEFF3F900 | a(0xF0)),
                status_bg: rgba(0xF5F7FB00 | a(0xDC)),
                border_subtle: rgba(0x0F172A18),
                border_specular: rgba(0xFFFFFFB8),
                border_selected: rgba(0x007AFFB8),
                text_primary: rgba(0x0F172AFF),
                text_secondary: rgba(0x475569FF),
                text_muted: rgba(0x64748BFF),
                text_on_accent: rgba(0xFFFFFFFF),
                accent: rgba(0x007AFFFF),
                accent_soft: rgba(0x007AFF1E),
                danger: rgba(0xDC2626FF),
            }
        }
    }

    pub fn tag_color(&self, color: TagColor) -> Rgba {
        match color {
            TagColor::Red => rgba(0xFF453AFF),
            TagColor::Orange => rgba(0xFF9F0AFF),
            TagColor::Yellow => rgba(0xF5B700FF),
            TagColor::Green => rgba(0x30D158FF),
            TagColor::Blue => rgba(0x0A84FFFF),
            TagColor::Purple => rgba(0xBF5AF2FF),
            TagColor::Gray => rgba(0x8E8E93FF),
            TagColor::None => self.text_muted,
        }
    }

    pub fn kind_badge_bg(&self, kind: FileKind) -> Rgba {
        match kind {
            FileKind::Folder => rgba(0x3B82F626),
            FileKind::Pdf => rgba(0xEF444426),
            FileKind::Image => rgba(0x10B98126),
            FileKind::Model3D => rgba(0x8B5CF626),
            FileKind::Video => rgba(0xEC489926),
            FileKind::Audio => rgba(0xF59E0B26),
            FileKind::Document | FileKind::Markdown => rgba(0x06B6D426),
            FileKind::Code => rgba(0x6366F126),
            FileKind::Presentation => rgba(0xF9731626),
            FileKind::Archive | FileKind::Other => rgba(0x64748B26),
        }
    }

    pub fn kind_badge_fg(&self, kind: FileKind) -> Rgba {
        if self.dark {
            match kind {
                FileKind::Folder => rgba(0x7BB4FFFF),
                FileKind::Pdf => rgba(0xFCA5A5FF),
                FileKind::Image => rgba(0x6EE7B7FF),
                FileKind::Model3D => rgba(0xC4B5FDFF),
                FileKind::Video => rgba(0xF9A8D4FF),
                FileKind::Audio => rgba(0xFCD34DFF),
                FileKind::Document | FileKind::Markdown => rgba(0x67E8F9FF),
                FileKind::Code => rgba(0xA5B4FCFF),
                FileKind::Presentation => rgba(0xFDBA74FF),
                FileKind::Archive | FileKind::Other => rgba(0xCBD5E1FF),
            }
        } else {
            match kind {
                FileKind::Folder => rgba(0x1D4ED8FF),
                FileKind::Pdf => rgba(0xB91C1CFF),
                FileKind::Image => rgba(0x047857FF),
                FileKind::Model3D => rgba(0x6D28D9FF),
                FileKind::Video => rgba(0xBE185DFF),
                FileKind::Audio => rgba(0xB45309FF),
                FileKind::Document | FileKind::Markdown => rgba(0x0E7490FF),
                FileKind::Code => rgba(0x4338CAFF),
                FileKind::Presentation => rgba(0xC2410CFF),
                FileKind::Archive | FileKind::Other => rgba(0x475569FF),
            }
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
