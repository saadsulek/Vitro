use anyhow::{Context, Result};
use memmap2::Mmap;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::fs::File;
use std::path::Path;
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;

/// Cap inline text/code rendering to 256 KB so opening huge log/JSON files keeps RSS flat.
const MAX_INLINE_TEXT_BYTES: usize = 256 * 1024;
const MAX_HIGHLIGHT_LINES: usize = 400;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME_SET: OnceLock<ThemeSet> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme_set() -> &'static ThemeSet {
    THEME_SET.get_or_init(ThemeSet::load_defaults)
}

#[derive(Debug, Clone)]
pub struct HighlightedSpan {
    pub text: String,
    pub rgb: (u8, u8, u8),
}

#[derive(Debug, Clone)]
pub struct HighlightedLine {
    pub line_number: usize,
    pub spans: Vec<HighlightedSpan>,
}

#[derive(Debug, Clone)]
pub struct TextPreview {
    pub language: String,
    pub lines: Vec<HighlightedLine>,
    pub total_lines: usize,
    pub char_count: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub enum MarkdownBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    CodeBlock { language: String, code: String },
    ListItem(String),
    Quote(String),
}

/// Zero-copy read of up to `MAX_INLINE_TEXT_BYTES` via `memmap2` (safe fallback for 0-byte files).
fn read_text_window(path: &Path) -> Result<(String, bool)> {
    let file = File::open(path).with_context(|| format!("failed to open {}", path.display()))?;
    let len = file.metadata()?.len() as usize;
    if len == 0 {
        return Ok((String::new(), false));
    }
    let mmap = unsafe { Mmap::map(&file) }
        .with_context(|| format!("failed to mmap {}", path.display()))?;
    let truncated = mmap.len() > MAX_INLINE_TEXT_BYTES;
    let slice = &mmap[..mmap.len().min(MAX_INLINE_TEXT_BYTES)];
    Ok((String::from_utf8_lossy(slice).into_owned(), truncated))
}

/// Parse CommonMark Markdown into clean structured blocks for native GPUI typography.
pub fn load_markdown_preview(path: &Path) -> Result<(Vec<MarkdownBlock>, usize, usize)> {
    let (content, _) = read_text_window(path)?;
    let words = content.split_whitespace().count();
    let lines = content.lines().count();

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(&content, options);
    let mut blocks = Vec::new();
    let mut cur_text = String::new();
    let mut heading_level: Option<u8> = None;
    let mut in_code_block: Option<String> = None;
    let mut in_list_item = false;
    let mut in_quote = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                cur_text.clear();
                heading_level = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    _ => 4,
                });
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(level) = heading_level.take()
                    && !cur_text.trim().is_empty()
                {
                    blocks.push(MarkdownBlock::Heading {
                        level,
                        text: cur_text.trim().to_string(),
                    });
                }
                cur_text.clear();
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                cur_text.clear();
                let lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(info) => info.to_string(),
                    pulldown_cmark::CodeBlockKind::Indented => String::new(),
                };
                in_code_block = Some(lang);
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(lang) = in_code_block.take() {
                    blocks.push(MarkdownBlock::CodeBlock {
                        language: lang,
                        code: cur_text.trim_end().to_string(),
                    });
                }
                cur_text.clear();
            }
            Event::Start(Tag::Item) => {
                cur_text.clear();
                in_list_item = true;
            }
            Event::End(TagEnd::Item) => {
                if in_list_item && !cur_text.trim().is_empty() {
                    blocks.push(MarkdownBlock::ListItem(cur_text.trim().to_string()));
                }
                in_list_item = false;
                cur_text.clear();
            }
            Event::Start(Tag::BlockQuote(_)) => {
                cur_text.clear();
                in_quote = true;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                if in_quote && !cur_text.trim().is_empty() {
                    blocks.push(MarkdownBlock::Quote(cur_text.trim().to_string()));
                }
                in_quote = false;
                cur_text.clear();
            }
            Event::End(TagEnd::Paragraph) => {
                if !in_list_item && !in_quote && !cur_text.trim().is_empty() {
                    blocks.push(MarkdownBlock::Paragraph(cur_text.trim().to_string()));
                    cur_text.clear();
                }
            }
            Event::Text(t) | Event::Code(t) => cur_text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => cur_text.push('\n'),
            _ => {}
        }
    }

    Ok((blocks, words, lines))
}

/// Syntax-highlight source code or plain text using lazily initialized `syntect`.
pub fn load_text_or_code_preview(path: &Path, dark_mode: bool) -> Result<TextPreview> {
    let (content, truncated_bytes) = read_text_window(path)?;
    let total_lines = content.lines().count();
    let char_count = content.chars().count();

    let ss = syntax_set();
    let ts = theme_set();
    let syntax = ss
        .find_syntax_for_file(path)
        .ok()
        .flatten()
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let theme_name = if dark_mode {
        "base16-ocean.dark"
    } else {
        "InspiredGitHub"
    };
    let theme = ts
        .themes
        .get(theme_name)
        .or_else(|| ts.themes.values().next())
        .context("no syntect theme available")?;

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut lines = Vec::with_capacity(total_lines.min(MAX_HIGHLIGHT_LINES));
    let mut truncated = truncated_bytes;

    for (idx, line) in content.lines().enumerate() {
        if idx >= MAX_HIGHLIGHT_LINES {
            truncated = true;
            break;
        }
        let line_with_nl = format!("{line}\n");
        let ranges = highlighter
            .highlight_line(&line_with_nl, ss)
            .unwrap_or_default();
        let spans = ranges
            .into_iter()
            .map(|(style, text): (Style, &str)| HighlightedSpan {
                text: text.trim_end_matches('\n').to_string(),
                rgb: (style.foreground.r, style.foreground.g, style.foreground.b),
            })
            .filter(|s| !s.text.is_empty())
            .collect();
        lines.push(HighlightedLine {
            line_number: idx + 1,
            spans,
        });
    }

    Ok(TextPreview {
        language: syntax.name.clone(),
        lines,
        total_lines,
        char_count,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn highlights_rust_code_and_parses_markdown() {
        let dir = TempDir::new().expect("temp dir");
        let rs_file = dir.path().join("demo.rs");
        fs::write(&rs_file, "fn main() {\n    println!(\"Vitro\");\n}\n").unwrap();

        let code = load_text_or_code_preview(&rs_file, true).expect("highlight rust");
        assert_eq!(code.language, "Rust");
        assert_eq!(code.lines.len(), 3);
        assert!(!code.lines[0].spans.is_empty());

        let md_file = dir.path().join("README.md");
        fs::write(&md_file, "# Vitro\n\n- Fast\n- Native\n").unwrap();
        let (blocks, words, _) = load_markdown_preview(&md_file).expect("parse md");
        assert!(words >= 3);
        assert!(matches!(&blocks[0], MarkdownBlock::Heading { level: 1, .. }));
    }
}
