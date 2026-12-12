use gpui::{Hsla, Rgba, hsla, rgba};
use vitro_core::{FileKind, TagColor};

/// Semantic Liquid Glass color & surface tokens for Light, Dark, and Reduce Transparency modes.
/// Uses single-layer alpha composition (`window_wash` transparent when Liquid Glass is active)
/// so macOS `NSGlassEffectView` refraction shines cleanly through sidebar and toolbar chrome
/// while keeping body typography >= 7:1 contrast.
#[derive(Debug, Clone, Copy)]
pub struct VitroTheme {
    pub dark: bool,
    pub reduce_transparency: bool,

    // Single-pass translucent surfaces over native NSGlassEffectView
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

    // High-legibility SF Pro typography hierarchy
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
                // Zero wash on root so NSGlassEffectView isn't double-occluded.
                window_wash: if reduce_transparency {
                    rgba(0x12161FFF)
                } else {
                    rgba(0x00000000)
                },
                sidebar_bg: rgba(0x14192400 | a(0x42)),
                header_bg: rgba(0x181E2B00 | a(0x58)),
                content_bg: rgba(0x13172200 | a(0xA6)),
                inspector_bg: rgba(0x161B2700 | a(0x88)),
                card_bg: rgba(0x21283800 | a(0xB8)),
                card_hover_bg: rgba(0x2A334700 | a(0xD6)),
                card_selected_bg: rgba(0x1F3B6600 | a(0xDC)),
                pill_bg: rgba(0xFFFFFF00 | if reduce_transparency { 0x22 } else { 0x16 }),
                pill_active_bg: rgba(0x2F80EDFF),
                input_bg: rgba(0x0C101800 | a(0x8C)),
                canvas_bg: rgba(0x0E121B00 | a(0xCC)),
                status_bg: rgba(0x14192400 | a(0x96)),
                border_subtle: rgba(0xFFFFFF1C),
                border_specular: rgba(0xFFFFFF38),
                border_selected: rgba(0x58A6FFDD),
                text_primary: rgba(0xF5F7FCFF),
                text_secondary: rgba(0xC2CCE0FF),
                text_muted: rgba(0x8A97B0FF),
                text_on_accent: rgba(0xFFFFFFFF),
                accent: rgba(0x4D96FFFF),
                accent_soft: rgba(0x3B82F636),
                danger: rgba(0xF87171FF),
            }
        } else {
            let a = |alpha: u32| -> u32 {
                if reduce_transparency { 0xFF } else { alpha }
            };
            Self {
                dark: false,
                reduce_transparency,
                window_wash: if reduce_transparency {
                    rgba(0xF1F4F9FF)
                } else {
                    rgba(0x00000000)
                },
                sidebar_bg: rgba(0xF6F9FF00 | a(0x58)),
                header_bg: rgba(0xFFFFFF00 | a(0x78)),
                content_bg: rgba(0xF8FAFD00 | a(0xC6)),
                inspector_bg: rgba(0xFFFFFF00 | a(0xAE)),
                card_bg: rgba(0xFFFFFF00 | a(0xD8)),
                card_hover_bg: rgba(0xFFFFFF00 | a(0xF5)),
                card_selected_bg: rgba(0xE2EEFFFF),
                pill_bg: rgba(0x0F172A00 | if reduce_transparency { 0x14 } else { 0x0C }),
                pill_active_bg: rgba(0x007AFFFF),
                input_bg: rgba(0xFFFFFF00 | a(0xCC)),
                canvas_bg: rgba(0xEFF3F900 | a(0xEA)),
                status_bg: rgba(0xF5F7FB00 | a(0xCC)),
                border_subtle: rgba(0x0F172A1A),
                border_specular: rgba(0xFFFFFFCC),
                border_selected: rgba(0x007AFFC4),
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
            FileKind::Folder => rgba(0x3B82F62A),
            FileKind::Pdf => rgba(0xEF44442A),
            FileKind::Image => rgba(0x10B9812A),
            FileKind::Model3D => rgba(0x8B5CF62A),
            FileKind::Video => rgba(0xEC48992A),
            FileKind::Audio => rgba(0xF59E0B2A),
            FileKind::Document | FileKind::Markdown => rgba(0x06B6D42A),
            FileKind::Code => rgba(0x6366F12A),
            FileKind::Presentation => rgba(0xF973162A),
            FileKind::Archive | FileKind::Other => rgba(0x64748B2A),
        }
    }

    pub fn kind_badge_fg(&self, kind: FileKind) -> Rgba {
        if self.dark {
            match kind {
                FileKind::Folder => rgba(0x8CC2FFFF),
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
