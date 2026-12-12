use crate::{PreviewBitmap, rgba_to_bgra_in_place};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use parking_lot::Mutex;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::OnceLock;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Uniforms {
    mvp: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    mode: [f32; 4], // x = 0.0 matcap, 1.0 wireframe
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadingMode {
    Matcap,
    Wireframe,
}

#[derive(Debug, Clone, Copy)]
pub struct CameraOrbit {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}

impl Default for CameraOrbit {
    fn default() -> Self {
        Self {
            yaw: 0.65,
            pitch: 0.38,
            distance: 2.6,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

impl CameraOrbit {
    pub fn orbit(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw += delta_yaw;
        self.pitch = (self.pitch + delta_pitch).clamp(-1.45, 1.45);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.pan_x += dx * self.distance * 0.35;
        self.pan_y += dy * self.distance * 0.35;
    }

    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(0.6, 12.0);
    }
}

#[derive(Debug, Clone)]
pub struct MeshStats {
    pub format: &'static str,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub bbox_min: Vec3,
    pub bbox_max: Vec3,
}

impl MeshStats {
    pub fn bbox_size(&self) -> Vec3 {
        self.bbox_max - self.bbox_min
    }
}

#[derive(Debug, Clone)]
pub struct LoadedMesh {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
    pub stats: MeshStats,
}

/// Normalize mesh vertices into a unit sphere centered at origin while preserving original bbox stats.
fn normalize_mesh(
    mut vertices: Vec<MeshVertex>,
    indices: Vec<u32>,
    format: &'static str,
) -> Result<LoadedMesh> {
    anyhow::ensure!(
        !vertices.is_empty() && indices.len() >= 3,
        "3D mesh contains no triangles"
    );

    let mut min_v = Vec3::splat(f32::INFINITY);
    let mut max_v = Vec3::splat(f32::NEG_INFINITY);
    for v in &vertices {
        let p = Vec3::from_array(v.position);
        min_v = min_v.min(p);
        max_v = max_v.max(p);
    }
    let center = (min_v + max_v) * 0.5;
    let extent = (max_v - min_v).max_element().max(1e-5);
    let inv_scale = 1.6 / extent;

    for v in &mut vertices {
        let p = (Vec3::from_array(v.position) - center) * inv_scale;
        v.position = p.to_array();
    }

    let stats = MeshStats {
        format,
        vertex_count: vertices.len(),
        triangle_count: indices.len() / 3,
        bbox_min: min_v,
        bbox_max: max_v,
    };

    Ok(LoadedMesh {
        vertices,
        indices,
        stats,
    })
}

/// Load `.obj`, `.gltf`, `.glb`, or `.stl` meshes into a normalized `LoadedMesh`.
pub fn load_mesh_from_path(path: &Path) -> Result<LoadedMesh> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "glb" | "gltf" => load_gltf(path),
        "obj" => load_obj(path),
        "stl" => load_stl(path),
        _ => anyhow::bail!("unsupported 3D format: .{ext}"),
    }
}

fn load_gltf(path: &Path) -> Result<LoadedMesh> {
    let (doc, buffers, _) = gltf::import(path)
        .with_context(|| format!("failed to load glTF/GLB {}", path.display()))?;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for mesh in doc.meshes() {
        for prim in mesh.primitives() {
            let reader = prim.reader(|buf| Some(&buffers[buf.index()]));
            let Some(pos_iter) = reader.read_positions() else {
                continue;
            };
            let positions: Vec<[f32; 3]> = pos_iter.collect();
            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|it| it.collect())
                .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
            let base_color = prim.material().pbr_metallic_roughness().base_color_factor();
            let color = [base_color[0], base_color[1], base_color[2]];

            let base_index = vertices.len() as u32;
            for (pos, norm) in positions.iter().zip(normals.iter()) {
                vertices.push(MeshVertex {
                    position: *pos,
                    normal: *norm,
                    color,
                });
            }

            if let Some(idx_reader) = reader.read_indices() {
                for i in idx_reader.into_u32() {
                    indices.push(base_index + i);
                }
            } else {
                for i in 0..positions.len() as u32 {
                    indices.push(base_index + i);
                }
            }
        }
    }

    normalize_mesh(vertices, indices, "glTF/GLB")
}

fn load_obj(path: &Path) -> Result<LoadedMesh> {
    let load_opts = tobj::LoadOptions {
        triangulate: true,
        single_index: true,
        ..Default::default()
    };
    let (models, _) = tobj::load_obj(path, &load_opts)
        .with_context(|| format!("failed to load OBJ {}", path.display()))?;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for model in models {
        let m = model.mesh;
        let base_index = vertices.len() as u32;
        let has_normals = m.normals.len() == m.positions.len();
        for i in (0..m.positions.len()).step_by(3) {
            let pos = [m.positions[i], m.positions[i + 1], m.positions[i + 2]];
            let norm = if has_normals {
                [m.normals[i], m.normals[i + 1], m.normals[i + 2]]
            } else {
                [0.0, 1.0, 0.0]
            };
            vertices.push(MeshVertex {
                position: pos,
                normal: norm,
                color: [0.68, 0.75, 0.84],
            });
        }
        for idx in m.indices {
            indices.push(base_index + idx);
        }
    }

    if vertices.iter().all(|v| v.normal == [0.0, 1.0, 0.0]) {
        compute_flat_normals(&mut vertices, &indices);
    }

    normalize_mesh(vertices, indices, "OBJ")
}

fn load_stl(path: &Path) -> Result<LoadedMesh> {
    let mut file =
        BufReader::new(File::open(path).with_context(|| format!("failed to open {}", path.display()))?);
    let stl = stl_io::read_stl(&mut file)
        .with_context(|| format!("failed to parse STL {}", path.display()))?;

    let mut vertices = Vec::with_capacity(stl.faces.len() * 3);
    let mut indices = Vec::with_capacity(stl.faces.len() * 3);

    for face in &stl.faces {
        let normal = [face.normal[0], face.normal[1], face.normal[2]];
        let base = vertices.len() as u32;
        for &vi in &face.vertices {
            let p = stl.vertices[vi];
            vertices.push(MeshVertex {
                position: [p[0], p[1], p[2]],
                normal,
                color: [0.72, 0.77, 0.85],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    normalize_mesh(vertices, indices, "STL")
}

fn compute_flat_normals(vertices: &mut [MeshVertex], indices: &[u32]) {
    let mut accum = vec![Vec3::ZERO; vertices.len()];
    for tri in indices.as_chunks::<3>().0 {
        let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if a >= vertices.len() || b >= vertices.len() || c >= vertices.len() {
            continue;
        }
        let p0 = Vec3::from_array(vertices[a].position);
        let p1 = Vec3::from_array(vertices[b].position);
        let p2 = Vec3::from_array(vertices[c].position);
        let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        accum[a] += n;
        accum[b] += n;
        accum[c] += n;
    }
    for (v, n) in vertices.iter_mut().zip(accum) {
        v.normal = n.normalize_or_zero().to_array();
    }
}

const SHADER_WGSL: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    mode: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) color: vec3<f32>,
};

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip_pos = uniforms.mvp * vec4<f32>(in.position, 1.0);
    out.world_normal = normalize((uniforms.model * vec4<f32>(in.normal, 0.0)).xyz);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    if (uniforms.mode.x > 0.5) {
        return vec4<f32>(0.38, 0.72, 1.0, 1.0);
    }
    let n = normalize(in.world_normal);
    let key_light = normalize(vec3<f32>(0.55, 0.85, 0.65));
    let fill_light = normalize(vec3<f32>(-0.7, 0.3, -0.4));
    let rim_light = normalize(vec3<f32>(0.0, -0.4, -0.9));

    let diff_key = max(dot(n, key_light), 0.0);
    let diff_fill = max(dot(n, fill_light), 0.0) * 0.35;
    let fresnel = pow(1.0 - max(dot(n, vec3<f32>(0.0, 0.0, 1.0)), 0.0), 2.5) * 0.28;
    let rim = max(dot(n, rim_light), 0.0) * 0.22;

    let studio = 0.24 + diff_key * 0.78 + diff_fill + rim;
    let lit = in.color * studio + vec3<f32>(0.65, 0.82, 1.0) * fresnel;
    return vec4<f32>(clamp(lit, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

/// Offscreen Metal-backed `wgpu 31` 3D preview renderer.
/// Lazily created on first 3D inspection and droppable on memory pressure.
pub struct Mesh3DRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    solid_pipeline: wgpu::RenderPipeline,
    wire_pipeline: Option<wgpu::RenderPipeline>,
    bind_group_layout: wgpu::BindGroupLayout,
}

impl Mesh3DRenderer {
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });

        let adapter = smol::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| anyhow::anyhow!("failed to acquire Metal wgpu adapter: {e}"))?;

        let supports_wire = adapter.features().contains(wgpu::Features::POLYGON_MODE_LINE);
        let required_features = if supports_wire {
            wgpu::Features::POLYGON_MODE_LINE
        } else {
            wgpu::Features::empty()
        };

        let (device, queue) = smol::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("Vitro 3D Metal Device"),
            required_features,
            required_limits: wgpu::Limits::downlevel_defaults(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
            default_queue: wgpu::QueueDescriptor::default(),
        }))
        .map_err(|e| anyhow::anyhow!("failed to create wgpu Metal device: {e}"))?;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Vitro 3D Matcap Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_WGSL.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Vitro 3D Uniforms Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Vitro 3D Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let solid_pipeline = build_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            wgpu::PolygonMode::Fill,
            "Vitro Solid Pipeline",
        );
        let wire_pipeline = if supports_wire {
            Some(build_pipeline(
                &device,
                &pipeline_layout,
                &shader,
                wgpu::PolygonMode::Line,
                "Vitro Wireframe Pipeline",
            ))
        } else {
            None
        };

        Ok(Self {
            device,
            queue,
            solid_pipeline,
            wire_pipeline,
            bind_group_layout,
        })
    }

    /// Render `mesh` offscreen on Metal at `width × height` into a BGRA8 `PreviewBitmap`.
    pub fn render(
        &self,
        mesh: &LoadedMesh,
        camera: CameraOrbit,
        shading: ShadingMode,
        width: u32,
        height: u32,
    ) -> Result<PreviewBitmap> {
        let width = width.clamp(64, 1280);
        let height = height.clamp(64, 960);

        let color_tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Vitro 3D Color Target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let depth_tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Vitro 3D Depth Target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let aspect = width as f32 / height as f32;
        let proj = perspective_rh_zo(40f32.to_radians(), aspect, 0.05, 50.0);
        let eye = Vec3::new(
            camera.distance * camera.pitch.cos() * camera.yaw.sin() + camera.pan_x,
            camera.distance * camera.pitch.sin() + camera.pan_y,
            camera.distance * camera.pitch.cos() * camera.yaw.cos(),
        );
        let target = Vec3::new(camera.pan_x, camera.pan_y, 0.0);
        let view = look_at_rh(eye, target, Vec3::Y);
        let model = Mat4::IDENTITY;
        let mvp = proj * view * model;

        let use_wire = shading == ShadingMode::Wireframe && self.wire_pipeline.is_some();
        let uniforms = Uniforms {
            mvp: mvp.to_cols_array_2d(),
            model: model.to_cols_array_2d(),
            mode: [if use_wire { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
        };

        let uniform_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Vitro 3D Uniforms"),
                contents: bytemuck::bytes_of(&uniforms),
                usage: wgpu::BufferUsages::UNIFORM,
            });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Vitro 3D BindGroup"),
            layout: &self.bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            }],
        });

        let vbuf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Vitro 3D Vertex Buffer"),
                contents: bytemuck::cast_slice(&mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let ibuf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Vitro 3D Index Buffer"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });

        let unpadded_bytes_per_row = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(align) * align;
        let readback_size = (padded_bytes_per_row * height) as u64;

        let readback_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Vitro 3D Readback"),
            size: readback_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Vitro 3D Render Encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Vitro 3D Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.055,
                            g: 0.065,
                            b: 0.088,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            let pipeline = if use_wire {
                self.wire_pipeline.as_ref().unwrap_or(&self.solid_pipeline)
            } else {
                &self.solid_pipeline
            };
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_vertex_buffer(0, vbuf.slice(..));
            pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
        }

        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &color_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        self.queue.submit(Some(encoder.finish()));

        let slice = readback_buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .context("wgpu map_async channel dropped")?
            .context("wgpu buffer mapping failed")?;

        let mapped = slice
            .get_mapped_range()
            .context("wgpu readback get_mapped_range failed")?;
        let mut bgra = Vec::with_capacity((width * height * 4) as usize);
        for row in 0..height as usize {
            let start = row * padded_bytes_per_row as usize;
            let end = start + unpadded_bytes_per_row as usize;
            bgra.extend_from_slice(&mapped[start..end]);
        }
        drop(mapped);
        readback_buf.unmap();

        rgba_to_bgra_in_place(&mut bgra);
        Ok(PreviewBitmap {
            width,
            height,
            bgra,
        })
    }
}

fn perspective_rh_zo(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let r = z_far / (z_near - z_far);
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, r, -1.0),
        Vec4::new(0.0, 0.0, r * z_near, 0.0),
    )
}

fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);
    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

fn build_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    polygon_mode: wgpu::PolygonMode,
    label: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        offset: 0,
                        shader_location: 0,
                        format: wgpu::VertexFormat::Float32x3,
                    },
                    wgpu::VertexAttribute {
                        offset: 12,
                        shader_location: 1,
                        format: wgpu::VertexFormat::Float32x3,
                    },
                    wgpu::VertexAttribute {
                        offset: 24,
                        shader_location: 2,
                        format: wgpu::VertexFormat::Float32x3,
                    },
                ],
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

static SHARED_RENDERER: OnceLock<Mutex<Option<Mesh3DRenderer>>> = OnceLock::new();

fn renderer_slot() -> &'static Mutex<Option<Mesh3DRenderer>> {
    SHARED_RENDERER.get_or_init(|| Mutex::new(None))
}

/// Render a 3D mesh using the lazily initialized Metal `wgpu` renderer.
pub fn render_mesh_preview(
    mesh: &LoadedMesh,
    camera: CameraOrbit,
    shading: ShadingMode,
    width: u32,
    height: u32,
) -> Result<PreviewBitmap> {
    let mut guard = renderer_slot().lock();
    if guard.is_none() {
        *guard = Some(Mesh3DRenderer::new()?);
    }
    let renderer = guard.as_ref().expect("renderer initialized");
    renderer.render(mesh, camera, shading, width, height)
}

/// Immediately release GPU resources on macOS memory pressure or when closing 3D previews.
pub fn release_shared_3d_renderer() {
    if let Some(slot) = SHARED_RENDERER.get() {
        *slot.lock() = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn loads_obj_and_renders_via_wgpu_metal() {
        let dir = TempDir::new().expect("temp dir");
        let obj_path = dir.path().join("tetra.obj");
        fs::write(
            &obj_path,
            "v 0.0 1.0 0.0\nv -1.0 -1.0 1.0\nv 1.0 -1.0 1.0\nv 0.0 -1.0 -1.0\nf 1 2 3\nf 1 3 4\nf 1 4 2\nf 2 4 3\n",
        )
        .unwrap();

        let mesh = load_mesh_from_path(&obj_path).expect("load obj");
        assert_eq!(mesh.stats.triangle_count, 4);

        let bmp = render_mesh_preview(&mesh, CameraOrbit::default(), ShadingMode::Matcap, 320, 240)
            .expect("render metal");
        assert_eq!(bmp.width, 320);
        assert_eq!(bmp.height, 240);
        assert_eq!(bmp.bgra.len(), 320 * 240 * 4);

        let wire =
            render_mesh_preview(&mesh, CameraOrbit::default(), ShadingMode::Wireframe, 320, 240)
                .expect("render wireframe");
        assert_eq!(wire.bgra.len(), 320 * 240 * 4);
        release_shared_3d_renderer();
    }
}
