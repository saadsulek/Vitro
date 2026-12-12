use crate::model::{FinderTag, TagColor};
use anyhow::{Context, Result};
use std::io::Cursor;
use std::path::Path;

pub const FINDER_TAGS_XATTR: &str = "com.apple.metadata:_kMDItemUserTags";

/// Parse macOS Finder tag strings formatted as `"TagName\n<color_index>"` or `"TagName"`.
fn parse_tag_string(raw: &str) -> FinderTag {
    if let Some((name, code_str)) = raw.rsplit_once('\n')
        && let Ok(code) = code_str.trim().parse::<u8>()
    {
        return FinderTag::new(name.to_string(), TagColor::from_finder_code(code));
    }
    FinderTag::new(raw.to_string(), TagColor::None)
}

fn encode_tag_string(tag: &FinderTag) -> String {
    let code = tag.color.to_finder_code();
    if code == 0 {
        tag.name.clone()
    } else {
        format!("{}\n{}", tag.name, code)
    }
}

/// Read macOS Finder tags stored in `com.apple.metadata:_kMDItemUserTags`.
pub fn read_finder_tags(path: &Path) -> Vec<FinderTag> {
    let Ok(Some(bytes)) = xattr::get(path, FINDER_TAGS_XATTR) else {
        return Vec::new();
    };
    let Ok(value) = plist::Value::from_reader(Cursor::new(&bytes)) else {
        return Vec::new();
    };
    let Some(array) = value.as_array() else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(|v| v.as_string())
        .map(parse_tag_string)
        .collect()
}

/// Persist macOS Finder tags to `com.apple.metadata:_kMDItemUserTags` as a binary plist.
pub fn write_finder_tags(path: &Path, tags: &[FinderTag]) -> Result<()> {
    if tags.is_empty() {
        // Ignore ENOATTR if the attribute wasn't present.
        let _ = xattr::remove(path, FINDER_TAGS_XATTR);
        return Ok(());
    }
    let plist_array = plist::Value::Array(
        tags.iter()
            .map(|t| plist::Value::String(encode_tag_string(t)))
            .collect(),
    );
    let mut buf = Vec::new();
    plist_array
        .to_writer_binary(&mut buf)
        .context("failed to encode Finder tags binary plist")?;
    xattr::set(path, FINDER_TAGS_XATTR, &buf)
        .with_context(|| format!("failed to write Finder tags on {}", path.display()))?;
    Ok(())
}

/// Toggle a Finder tag on a file and return the updated tag list.
pub fn toggle_finder_tag(path: &Path, tag: FinderTag) -> Result<Vec<FinderTag>> {
    let mut tags = read_finder_tags(path);
    if let Some(pos) = tags
        .iter()
        .position(|existing| existing.name.eq_ignore_ascii_case(&tag.name))
    {
        tags.remove(pos);
    } else {
        tags.push(tag);
    }
    write_finder_tags(path, &tags)?;
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn roundtrips_macos_finder_tags_via_xattr() {
        let tmp = NamedTempFile::new().expect("create temp file");
        let path = tmp.path();

        assert!(read_finder_tags(path).is_empty());

        let initial = vec![
            FinderTag::new("Design", TagColor::Blue),
            FinderTag::new("Urgent", TagColor::Red),
        ];
        write_finder_tags(path, &initial).expect("write tags");

        let loaded = read_finder_tags(path);
        assert_eq!(loaded, initial);

        let after_toggle =
            toggle_finder_tag(path, FinderTag::new("Urgent", TagColor::Red)).expect("toggle off");
        assert_eq!(after_toggle, vec![FinderTag::new("Design", TagColor::Blue)]);

        write_finder_tags(path, &[]).expect("clear tags");
        assert!(read_finder_tags(path).is_empty());
    }
}
