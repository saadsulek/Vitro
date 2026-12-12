use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use vitro_core::fs_engine::unique_destination;

/// Export a clean, standards-compliant PDF 1.4 summary document for a text, Markdown, or source file.
/// Powers Vitro's "Export PDF" Quick Action with zero external tool dependencies.
pub fn export_text_file_to_pdf(src: &Path) -> Result<PathBuf> {
    let parent = src.parent().context("file has no parent directory")?;
    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Document");
    let dst = unique_destination(parent, &format!("{stem}.pdf"));

    let raw = fs::read_to_string(src).unwrap_or_else(|_| {
        format!(
            "Vitro Metadata Export\nFile: {}\n",
            src.file_name().unwrap_or_default().to_string_lossy()
        )
    });

    let mut content = String::from("BT\n/F1 11 Tf\n48 748 Td\n15 TL\n");
    for line in raw.lines().take(46) {
        let escaped: String = line
            .chars()
            .take(86)
            .filter(|c| c.is_ascii() && !c.is_control())
            .flat_map(|c| match c {
                '(' => vec!['\\', '('],
                ')' => vec!['\\', ')'],
                '\\' => vec!['\\', '\\'],
                other => vec![other],
            })
            .collect();
        content.push_str(&format!("({escaped}) Tj T*\n"));
    }
    content.push_str("ET\n");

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
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        4,
        &format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ),
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        5,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    );

    let xref = pdf.len();
    writeln!(pdf, "xref\n0 {}", offsets.len() + 1)?;
    writeln!(pdf, "0000000000 65535 f ")?;
    for off in &offsets {
        writeln!(pdf, "{off:010} 00000 n ")?;
    }
    writeln!(
        pdf,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        offsets.len() + 1
    )?;

    let mut f = File::create(&dst)?;
    f.write_all(&pdf)?;
    Ok(dst)
}

/// Export a normalized, vertex-quantized clean `.obj` copy of any supported 3D mesh (`.glb`, `.gltf`, `.stl`, `.obj`).
/// Powers Vitro's "Optimize Mesh" Quick Action.
pub fn export_optimized_mesh_obj(src: &Path) -> Result<(PathBuf, usize, usize)> {
    let mesh = crate::mesh3d::load_mesh_from_path(src)?;
    let parent = src.parent().context("mesh has no parent directory")?;
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("mesh");
    let dst = unique_destination(parent, &format!("{stem}_optimized.obj"));

    // Quantized spatial vertex welding (1e-4 precision) to eliminate duplicate vertices cleanly.
    let mut welded_verts: Vec<[f32; 3]> = Vec::new();
    let mut lookup: std::collections::HashMap<(i32, i32, i32), u32> =
        std::collections::HashMap::new();
    let mut remap: Vec<u32> = Vec::with_capacity(mesh.vertices.len());

    for v in &mesh.vertices {
        let key = (
            (v.position[0] * 10_000.0).round() as i32,
            (v.position[1] * 10_000.0).round() as i32,
            (v.position[2] * 10_000.0).round() as i32,
        );
        let new_idx = *lookup.entry(key).or_insert_with(|| {
            let idx = welded_verts.len() as u32;
            welded_verts.push(v.position);
            idx
        });
        remap.push(new_idx);
    }

    let mut out = std::io::BufWriter::new(File::create(&dst)?);
    writeln!(out, "# Exported & vertex-welded by Vitro")?;
    for p in &welded_verts {
        writeln!(out, "v {:.5} {:.5} {:.5}", p[0], p[1], p[2])?;
    }
    let mut valid_tris = 0usize;
    for tri in mesh.indices.as_chunks::<3>().0 {
        let a = remap[tri[0] as usize] + 1;
        let b = remap[tri[1] as usize] + 1;
        let c = remap[tri[2] as usize] + 1;
        if a != b && b != c && a != c {
            writeln!(out, "f {a} {b} {c}")?;
            valid_tris += 1;
        }
    }
    out.flush()?;
    Ok((dst, welded_verts.len(), valid_tris))
}
