use crate::{PreviewBitmap, rgba_to_bgra_in_place};
use anyhow::{Context, Result};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use std::fs;
use std::path::Path;
use std::sync::Arc;

/// Read-only handle around a parsed PDF document. Pages are rasterized strictly one at a time.
pub struct PdfDocumentHandle {
    pdf: Pdf,
}

#[derive(Debug, Clone)]
pub struct PdfPageRender {
    pub page_index: usize,
    pub page_count: usize,
    pub page_points: (f32, f32),
    pub bitmap: PreviewBitmap,
}

/// Open a PDF file without rasterizing any pages yet.
pub fn open_pdf(path: &Path) -> Result<PdfDocumentHandle> {
    let bytes =
        fs::read(path).with_context(|| format!("failed to read PDF {}", path.display()))?;
    let pdf = Pdf::new(Arc::new(bytes))
        .map_err(|err| anyhow::anyhow!("failed to parse PDF {}: {err:?}", path.display()))?;
    Ok(PdfDocumentHandle { pdf })
}

impl PdfDocumentHandle {
    pub fn page_count(&self) -> usize {
        self.pdf.pages().len()
    }
}

/// Rasterize a single visible page on demand via `hayro` at `zoom` (`0.5..=3.0`).
/// Clamps maximum raster edge to 2048 px to protect Vitro's < 150 MB active RSS budget.
pub fn render_pdf_page(
    doc: &PdfDocumentHandle,
    page_index: usize,
    zoom: f32,
) -> Result<PdfPageRender> {
    let pages = doc.pdf.pages();
    let page_count = pages.len();
    anyhow::ensure!(page_count > 0, "PDF document contains zero pages");

    let clamped_idx = page_index.min(page_count - 1);
    let page = &pages[clamped_idx];
    let (pt_w, pt_h) = page.render_dimensions();

    let requested_scale = zoom.clamp(0.5, 3.0);
    let max_dim = pt_w.max(pt_h).max(1.0);
    let safe_scale = requested_scale.min(2048.0 / max_dim);

    let cache = RenderCache::new();
    let interpreter_settings = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: safe_scale,
        y_scale: safe_scale,
        bg_color: WHITE,
    };

    let pixmap = hayro::render(
        page,
        &cache,
        &interpreter_settings,
        &render_settings,
        &pixmap_settings,
    );

    let width = u32::from(pixmap.width());
    let height = u32::from(pixmap.height());
    let mut bgra = pixmap.data_as_u8_slice().to_vec();
    rgba_to_bgra_in_place(&mut bgra);

    Ok(PdfPageRender {
        page_index: clamped_idx,
        page_count,
        page_points: (pt_w, pt_h),
        bitmap: PreviewBitmap {
            width,
            height,
            bgra,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    /// Minimal valid 1-page PDF 1.4 containing a filled blue rectangle.
    fn build_minimal_pdf() -> Vec<u8> {
        let mut pdf = Vec::new();
        let mut offsets = Vec::new();
        let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &str| {
            offsets.push(pdf.len());
            write!(pdf, "{id} 0 obj\n{body}\nendobj\n").unwrap();
        };

        pdf.extend_from_slice(b"%PDF-1.4\n");
        push_obj(&mut pdf, &mut offsets, 1, "<< /Type /Catalog /Pages 2 0 R >>");
        push_obj(&mut pdf, &mut offsets, 2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
        push_obj(
            &mut pdf,
            &mut offsets,
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 120] /Contents 4 0 R >>",
        );
        let stream = "0.1 0.45 0.9 rg 20 20 160 80 re f";
        push_obj(
            &mut pdf,
            &mut offsets,
            4,
            &format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
        );

        let xref_pos = pdf.len();
        writeln!(pdf, "xref\n0 {}", offsets.len() + 1).unwrap();
        writeln!(pdf, "0000000000 65535 f ").unwrap();
        for off in &offsets {
            writeln!(pdf, "{off:010} 00000 n ").unwrap();
        }
        writeln!(
            pdf,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF",
            offsets.len() + 1
        )
        .unwrap();
        pdf
    }

    #[test]
    fn rasterizes_pdf_page_on_demand_with_hayro() {
        let mut tmp = NamedTempFile::new().expect("temp pdf");
        tmp.write_all(&build_minimal_pdf()).expect("write pdf");

        let handle = open_pdf(tmp.path()).expect("open pdf");
        assert_eq!(handle.page_count(), 1);

        let page = render_pdf_page(&handle, 0, 1.0).expect("render page 0");
        assert_eq!(page.bitmap.width, 200);
        assert_eq!(page.bitmap.height, 120);
        assert_eq!(page.bitmap.bgra.len(), 200 * 120 * 4);

        // Verify center pixel (100, 60) is non-white (blue rectangle rendered, BGRA => B > R).
        let center_offset = (60 * 200 + 100) * 4;
        let b = page.bitmap.bgra[center_offset];
        let r = page.bitmap.bgra[center_offset + 2];
        assert!(b > r, "expected blue channel > red channel in BGRA output, got B={b} R={r}");
    }
}
