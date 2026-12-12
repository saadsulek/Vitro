use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use vitro_preview::{
    CameraOrbit, ShadingMode, export_optimized_mesh_obj, export_text_file_to_pdf,
    load_mesh_from_path, open_pdf, release_shared_3d_renderer, render_mesh_preview,
    render_pdf_page,
};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn loads_and_renders_forma_glb_and_stl_on_metal_and_optimizes_mesh() {
    let glb_path = fixture("vitro_prism.glb");
    let stl_path = fixture("vitro_prism.stl");
    assert!(glb_path.exists(), "missing glb fixture");
    assert!(stl_path.exists(), "missing stl fixture");

    let glb_mesh = load_mesh_from_path(&glb_path).expect("load glb");
    assert!(glb_mesh.stats.triangle_count >= 600);
    let glb_bmp = render_mesh_preview(
        &glb_mesh,
        CameraOrbit::default(),
        ShadingMode::Matcap,
        400,
        300,
    )
    .expect("render glb on Metal");
    assert_eq!(glb_bmp.bgra.len(), 400 * 300 * 4);

    let stl_mesh = load_mesh_from_path(&stl_path).expect("load stl");
    assert!(stl_mesh.stats.triangle_count >= 600);
    let stl_bmp = render_mesh_preview(
        &stl_mesh,
        CameraOrbit::default(),
        ShadingMode::Wireframe,
        400,
        300,
    )
    .expect("render stl wireframe on Metal");
    assert_eq!(stl_bmp.bgra.len(), 400 * 300 * 4);

    // Copy to temp dir and test Optimize Mesh Quick Action (vertex welding)
    let tmp = TempDir::new().unwrap();
    let copy_stl = tmp.path().join("gear.stl");
    fs::copy(&stl_path, &copy_stl).unwrap();
    let (out_obj, welded_verts, tris) = export_optimized_mesh_obj(&copy_stl).expect("optimize mesh");
    assert!(out_obj.exists());
    assert!(tris >= 600);
    assert!(
        welded_verts < stl_mesh.stats.vertex_count,
        "STL unshared vertices ({}) should weld down to fewer shared vertices ({})",
        stl_mesh.stats.vertex_count,
        welded_verts
    );

    release_shared_3d_renderer();
}

#[test]
fn exports_markdown_to_pdf_and_rasterizes_back_with_hayro() {
    let tmp = TempDir::new().unwrap();
    let md = tmp.path().join("release_notes.md");
    fs::write(&md, "# Vitro Release\n\nUltra-low memory native Finder on macOS.\n").unwrap();

    let pdf_path = export_text_file_to_pdf(&md).expect("export pdf");
    assert!(pdf_path.exists());

    let doc = open_pdf(&pdf_path).expect("open exported pdf with hayro");
    assert_eq!(doc.page_count(), 1);
    let page = render_pdf_page(&doc, 0, 1.0).expect("rasterize exported pdf");
    assert_eq!(page.bitmap.width, 612);
    assert_eq!(page.bitmap.height, 792);
}
