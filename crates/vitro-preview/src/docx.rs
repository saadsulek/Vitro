use crate::{PreviewBitmap, rgba_to_bgra_in_place};
use anyhow::{Context, Result};
use docx_rs::{DocumentChild, ParagraphChild, RunChild, TableCellContent, TableChild, TableRowChild};
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

#[derive(Debug, Clone)]
pub enum DocxBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Table(Vec<Vec<String>>),
}

#[derive(Debug, Clone)]
pub struct DocxDocument {
    pub blocks: Vec<DocxBlock>,
    pub word_count: usize,
    pub table_count: usize,
    pub embedded_media_count: usize,
    pub first_embedded_image: Option<PreviewBitmap>,
}

/// Parse an OOXML `.docx` file into structured headings, paragraphs, tables, and embedded images.
pub fn parse_docx(path: &Path) -> Result<DocxDocument> {
    let bytes =
        fs::read(path).with_context(|| format!("failed to read docx {}", path.display()))?;
    parse_docx_bytes(&bytes)
}

pub fn parse_docx_bytes(bytes: &[u8]) -> Result<DocxDocument> {
    let docx = docx_rs::read_docx(bytes)
        .map_err(|err| anyhow::anyhow!("failed to parse OOXML document: {err:?}"))?;

    let mut blocks = Vec::new();
    let mut word_count = 0usize;
    let mut table_count = 0usize;

    for child in &docx.document.children {
        match child {
            DocumentChild::Paragraph(para) => {
                let text = extract_paragraph_text(para);
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                word_count += trimmed.split_whitespace().count();
                let style_id = para
                    .property
                    .style
                    .as_ref()
                    .map(|s| s.val.to_ascii_lowercase())
                    .unwrap_or_default();
                if style_id.contains("heading1") || style_id == "title" {
                    blocks.push(DocxBlock::Heading {
                        level: 1,
                        text: trimmed.to_string(),
                    });
                } else if style_id.contains("heading2") || style_id == "subtitle" {
                    blocks.push(DocxBlock::Heading {
                        level: 2,
                        text: trimmed.to_string(),
                    });
                } else if style_id.contains("heading") {
                    blocks.push(DocxBlock::Heading {
                        level: 3,
                        text: trimmed.to_string(),
                    });
                } else {
                    blocks.push(DocxBlock::Paragraph(trimmed.to_string()));
                }
            }
            DocumentChild::Table(table) => {
                table_count += 1;
                let mut rows_out = Vec::new();
                for row_child in &table.rows {
                    let TableChild::TableRow(row) = row_child;
                    let mut cells_out = Vec::new();
                    for cell_child in &row.cells {
                        let TableRowChild::TableCell(cell) = cell_child;
                        let mut cell_parts = Vec::new();
                        for content in &cell.children {
                            if let TableCellContent::Paragraph(p) = content {
                                let t = extract_paragraph_text(p);
                                if !t.trim().is_empty() {
                                    word_count += t.split_whitespace().count();
                                    cell_parts.push(t.trim().to_string());
                                }
                            }
                        }
                        cells_out.push(cell_parts.join(" "));
                    }
                    if !cells_out.is_empty() {
                        rows_out.push(cells_out);
                    }
                }
                if !rows_out.is_empty() {
                    blocks.push(DocxBlock::Table(rows_out));
                }
            }
            _ => {}
        }
    }

    // Inspect embedded media inside `word/media/` without unpacking the archive to disk.
    let (embedded_media_count, first_embedded_image) = extract_embedded_media(bytes);

    Ok(DocxDocument {
        blocks,
        word_count,
        table_count,
        embedded_media_count,
        first_embedded_image,
    })
}

fn extract_paragraph_text(para: &docx_rs::Paragraph) -> String {
    let mut out = String::new();
    for child in &para.children {
        match child {
            ParagraphChild::Run(run) => {
                for rc in &run.children {
                    match rc {
                        RunChild::Text(t) => out.push_str(&t.text),
                        RunChild::Tab(_) => out.push('\t'),
                        RunChild::Break(_) => out.push('\n'),
                        _ => {}
                    }
                }
            }
            ParagraphChild::Hyperlink(link) => {
                for lc in &link.children {
                    if let ParagraphChild::Run(run) = lc {
                        for rc in &run.children {
                            if let RunChild::Text(t) = rc {
                                out.push_str(&t.text);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn extract_embedded_media(bytes: &[u8]) -> (usize, Option<PreviewBitmap>) {
    let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(bytes)) else {
        return (0, None);
    };
    let mut count = 0usize;
    let mut preview = None;

    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        let name = entry.name().to_string();
        if !name.starts_with("word/media/") {
            continue;
        }
        count += 1;
        if preview.is_none() && entry.size() <= 8 * 1024 * 1024 {
            let mut img_bytes = Vec::new();
            if entry.read_to_end(&mut img_bytes).is_ok()
                && let Ok(img) = image::load_from_memory(&img_bytes)
            {
                let resized = img.thumbnail(900, 600).to_rgba8();
                let (w, h) = resized.dimensions();
                let mut bgra = resized.into_raw();
                rgba_to_bgra_in_place(&mut bgra);
                preview = Some(PreviewBitmap {
                    width: w,
                    height: h,
                    bgra,
                });
            }
        }
    }
    (count, preview)
}

#[cfg(test)]
mod tests {
    use super::*;
    use docx_rs::{Docx, Paragraph, Run, Table, TableCell, TableRow};

    #[test]
    fn parses_ooxml_paragraphs_and_tables() {
        let mut buf = Cursor::new(Vec::new());
        Docx::new()
            .add_paragraph(
                Paragraph::new()
                    .style("Heading1")
                    .add_run(Run::new().add_text("Vitro Launch Brief")),
            )
            .add_paragraph(
                Paragraph::new().add_run(Run::new().add_text("Native macOS Liquid Glass Finder.")),
            )
            .add_table(Table::new(vec![TableRow::new(vec![
                TableCell::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text("Metric"))),
                TableCell::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text("Budget"))),
            ])]))
            .build()
            .pack(&mut buf)
            .expect("pack docx");

        let parsed = parse_docx_bytes(&buf.into_inner()).expect("parse docx");
        assert_eq!(parsed.table_count, 1);
        assert!(parsed.word_count >= 9);
        assert!(matches!(
            &parsed.blocks[0],
            DocxBlock::Heading { level: 1, text } if text == "Vitro Launch Brief"
        ));
        assert!(matches!(&parsed.blocks[2], DocxBlock::Table(rows) if rows.len() == 1));
    }
}
