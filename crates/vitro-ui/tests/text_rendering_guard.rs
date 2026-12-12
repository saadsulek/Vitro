use gpui::{Font, FontFeatures, FontStyle, FontWeight, Point, RenderGlyphParams, px};

/// Regression guard: ensures `gpui_platform` is built with `font-kit` (Apple CoreText)
/// rather than `NoopTextSystem`, so macOS SF Pro glyphs rasterize into visible pixels.
fn main() {
    let platform = gpui_platform::current_platform(true);
    let ts = platform.text_system();

    let font = Font {
        family: ".SystemUIFont".into(),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: FontWeight::NORMAL,
        style: FontStyle::Normal,
    };
    let fid = ts
        .font_id(&font)
        .expect(".SystemUIFont must resolve via AppleTextSystem");
    let gid = ts
        .glyph_for_char(fid, 'V')
        .expect("glyph 'V' must exist in .SystemUIFont");
    let params = RenderGlyphParams {
        font_id: fid,
        glyph_id: gid,
        font_size: px(14.0),
        subpixel_variant: Point::default(),
        scale_factor: 2.0,
        is_emoji: false,
        subpixel_rendering: false,
        dilation: 4,
    };
    let bounds = ts
        .glyph_raster_bounds(&params)
        .expect("glyph_raster_bounds must succeed");
    let (sz, bytes) = ts
        .rasterize_glyph(&params, bounds)
        .expect("rasterize_glyph must succeed");
    let nonzero = bytes.iter().filter(|&&b| b > 0).count();
    assert!(
        sz.width.0 > 0 && sz.height.0 > 0 && nonzero > 20,
        "AppleTextSystem must rasterize visible glyph pixels (got {}x{}, nonzero={nonzero})",
        sz.width.0,
        sz.height.0
    );
}
