pub mod audio;
pub mod docx;
pub mod export;
pub mod image_meta;
pub mod mesh3d;
pub mod pdf;
pub mod text;

use anyhow::Result;
use std::path::Path;
use vitro_core::FileKind;

pub use audio::{AudioWaveform, extract_audio_waveform};
pub use docx::{DocxBlock, DocxDocument, parse_docx};
pub use export::{export_optimized_mesh_obj, export_text_file_to_pdf};
pub use image_meta::{ImagePreview, load_image_preview};
pub use mesh3d::{
    CameraOrbit, LoadedMesh, Mesh3DRenderer, MeshStats, ShadingMode, load_mesh_from_path,
    release_shared_3d_renderer, render_mesh_preview,
};
pub use pdf::{PdfDocumentHandle, PdfPageRender, open_pdf, render_pdf_page};
pub use text::{
    HighlightedLine, HighlightedSpan, MarkdownBlock, TextPreview, load_markdown_preview,
    load_text_or_code_preview,
};

/// Premultiplied BGRA8 image buffer ready for zero-copy GPUI `RenderImage` creation.
#[derive(Debug, Clone)]
pub struct PreviewBitmap {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl PreviewBitmap {
    pub fn byte_len(&self) -> usize {
        self.bgra.len()
    }
}

/// Convert straight or premultiplied RGBA8 buffer to BGRA8 in place.
pub fn rgba_to_bgra_in_place(buf: &mut [u8]) {
    for px in buf.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
}

#[derive(Debug, Clone, Default)]
pub struct PreviewTakeaway {
    pub headline: String,
    pub metrics: Vec<(String, String)>,
}

#[derive(Debug)]
pub enum PreviewPayload {
    Pdf {
        page_index: usize,
        page_count: usize,
        zoom: f32,
        bitmap: PreviewBitmap,
        page_points: (f32, f32),
        takeaway: PreviewTakeaway,
    },
    Docx {
        document: DocxDocument,
        takeaway: PreviewTakeaway,
    },
    Markdown {
        blocks: Vec<MarkdownBlock>,
        word_count: usize,
        line_count: usize,
        takeaway: PreviewTakeaway,
    },
    Code {
        preview: TextPreview,
        takeaway: PreviewTakeaway,
    },
    Mesh3D {
        mesh: LoadedMesh,
        camera: CameraOrbit,
        shading: ShadingMode,
        bitmap: PreviewBitmap,
        takeaway: PreviewTakeaway,
    },
    Image {
        preview: ImagePreview,
        takeaway: PreviewTakeaway,
    },
    Audio {
        waveform: AudioWaveform,
        takeaway: PreviewTakeaway,
    },
    Video {
        waveform: Option<AudioWaveform>,
        takeaway: PreviewTakeaway,
    },
    QuickLookFallback {
        reason: String,
        takeaway: PreviewTakeaway,
    },
}

/// Load the appropriate inline preview for `path` without spawning any external process.
pub fn load_inline_preview(path: &Path, kind: FileKind, dark_mode: bool) -> Result<PreviewPayload> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match kind {
        FileKind::Pdf => {
            let doc = open_pdf(path)?;
            let rendered = render_pdf_page(&doc, 0, 1.5)?;
            let takeaway = PreviewTakeaway {
                headline: format!("PDF Document • {} page(s)", rendered.page_count),
                metrics: vec![
                    ("Pages".into(), rendered.page_count.to_string()),
                    (
                        "Page Size".into(),
                        format!(
                            "{:.0} × {:.0} pt",
                            rendered.page_points.0, rendered.page_points.1
                        ),
                    ),
                    ("Renderer".into(), "Hayro Pure-Rust".into()),
                ],
            };
            Ok(PreviewPayload::Pdf {
                page_index: rendered.page_index,
                page_count: rendered.page_count,
                zoom: 1.5,
                bitmap: rendered.bitmap,
                page_points: rendered.page_points,
                takeaway,
            })
        }
        FileKind::Document if ext == "docx" => {
            let document = parse_docx(path)?;
            let takeaway = PreviewTakeaway {
                headline: format!(
                    "Word Document • {} words, {} table(s)",
                    document.word_count, document.table_count
                ),
                metrics: vec![
                    ("Words".into(), document.word_count.to_string()),
                    ("Blocks".into(), document.blocks.len().to_string()),
                    ("Tables".into(), document.table_count.to_string()),
                    ("Embedded Media".into(), document.embedded_media_count.to_string()),
                ],
            };
            Ok(PreviewPayload::Docx { document, takeaway })
        }
        FileKind::Markdown => {
            let (blocks, words, lines) = load_markdown_preview(path)?;
            let takeaway = PreviewTakeaway {
                headline: format!("Markdown • {words} words across {lines} lines"),
                metrics: vec![
                    ("Words".into(), words.to_string()),
                    ("Lines".into(), lines.to_string()),
                    ("Blocks".into(), blocks.len().to_string()),
                ],
            };
            Ok(PreviewPayload::Markdown {
                blocks,
                word_count: words,
                line_count: lines,
                takeaway,
            })
        }
        FileKind::Code | FileKind::Document if ext != "pages" && ext != "doc" && ext != "odt" => {
            let preview = load_text_or_code_preview(path, dark_mode)?;
            let takeaway = PreviewTakeaway {
                headline: format!(
                    "{} • {} lines{}",
                    preview.language,
                    preview.total_lines,
                    if preview.truncated { " (stream window)" } else { "" }
                ),
                metrics: vec![
                    ("Language".into(), preview.language.clone()),
                    ("Lines".into(), preview.total_lines.to_string()),
                    ("Characters".into(), preview.char_count.to_string()),
                ],
            };
            Ok(PreviewPayload::Code { preview, takeaway })
        }
        FileKind::Model3D if matches!(ext.as_str(), "obj" | "gltf" | "glb" | "stl") => {
            let mesh = load_mesh_from_path(path)?;
            let camera = CameraOrbit::default();
            let shading = ShadingMode::Matcap;
            let bitmap = render_mesh_preview(&mesh, camera, shading, 640, 420)?;
            let bbox = mesh.stats.bbox_size();
            let takeaway = PreviewTakeaway {
                headline: format!(
                    "{} 3D Mesh • {} triangles",
                    mesh.stats.format, mesh.stats.triangle_count
                ),
                metrics: vec![
                    ("Triangles".into(), mesh.stats.triangle_count.to_string()),
                    ("Vertices".into(), mesh.stats.vertex_count.to_string()),
                    (
                        "Bounds".into(),
                        format!("{:.2} × {:.2} × {:.2}", bbox.x, bbox.y, bbox.z),
                    ),
                    ("Backend".into(), "wgpu Metal".into()),
                ],
            };
            Ok(PreviewPayload::Mesh3D {
                mesh,
                camera,
                shading,
                bitmap,
                takeaway,
            })
        }
        FileKind::Image
            if matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif"
            ) =>
        {
            let preview = load_image_preview(path, 1440)?;
            let takeaway = PreviewTakeaway {
                headline: format!(
                    "{} × {} px • {}",
                    preview.original_width, preview.original_height, preview.color_model
                ),
                metrics: vec![
                    (
                        "Dimensions".into(),
                        format!("{} × {} px", preview.original_width, preview.original_height),
                    ),
                    ("Color".into(), preview.color_model.clone()),
                    ("Format".into(), ext.to_ascii_uppercase()),
                ],
            };
            Ok(PreviewPayload::Image { preview, takeaway })
        }
        FileKind::Audio => {
            let waveform = extract_audio_waveform(path, 96)?;
            let takeaway = PreviewTakeaway {
                headline: format!(
                    "{} • {} Hz, {} ch",
                    waveform.codec_label, waveform.sample_rate, waveform.channels
                ),
                metrics: vec![
                    ("Codec".into(), waveform.codec_label.clone()),
                    ("Sample Rate".into(), format!("{} Hz", waveform.sample_rate)),
                    ("Channels".into(), waveform.channels.to_string()),
                    ("Duration".into(), format!("{:.1}s", waveform.duration_secs)),
                ],
            };
            Ok(PreviewPayload::Audio { waveform, takeaway })
        }
        FileKind::Video => {
            let waveform = extract_audio_waveform(path, 96).ok();
            let mut metrics = vec![("Container".into(), ext.to_ascii_uppercase())];
            if let Some(wf) = &waveform {
                metrics.push(("Audio".into(), format!("{} ({} Hz)", wf.codec_label, wf.sample_rate)));
            }
            let takeaway = PreviewTakeaway {
                headline: format!("Video Asset • {}", ext.to_ascii_uppercase()),
                metrics,
            };
            Ok(PreviewPayload::Video { waveform, takeaway })
        }
        _ => {
            let takeaway = PreviewTakeaway {
                headline: format!("{} • Native Quick Look ready", kind.display_name()),
                metrics: vec![
                    ("Type".into(), kind.display_name().into()),
                    (
                        "Extension".into(),
                        if ext.is_empty() {
                            "—".into()
                        } else {
                            ext.to_ascii_uppercase()
                        },
                    ),
                ],
            };
            Ok(PreviewPayload::QuickLookFallback {
                reason: "Press Space or click Quick Look to inspect natively with macOS QLPreviewPanel."
                    .to_string(),
                takeaway,
            })
        }
    }
}
