use crate::{models::World, scene::*};
use bytemuck::{Pod, Zeroable};
use eframe::{egui::TextureId, egui_wgpu::RenderState};
use std::{f32::consts::TAU, ops::Range};
use wgpu::{util::DeviceExt, *};

#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: V,
    pub yaw: f32,
    pub pitch: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: V(0., 3.05, 9.),
            yaw: 0.,
            pitch: 0.225,
        }
    }
}
impl Camera {
    pub fn right(self) -> V {
        V(self.yaw.cos(), 0., self.yaw.sin())
    }
    pub fn ahead(self) -> V {
        V(self.yaw.sin(), 0., -self.yaw.cos())
    }
    pub fn forward(self) -> V {
        self.ahead() * self.pitch.cos() - UP * self.pitch.sin()
    }
    pub fn up(self) -> V {
        self.ahead() * self.pitch.sin() + UP * self.pitch.cos()
    }
    pub fn ray(self, x: f32, y: f32) -> V {
        self.forward() + self.right() * (x * FOV) + self.up() * (y * FOV)
    }
    pub fn project(self, p: V) -> Option<(f32, f32)> {
        let d = p - self.eye;
        let z = d.dot(self.forward());
        (z > 0.06).then(|| {
            (
                d.dot(self.right()) / (FOV * z),
                d.dot(self.up()) / (FOV * z),
            )
        })
    }
}
const FOV: f32 = 0.536;
#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
struct Vertex {
    p: [f32; 3],
    n: [f32; 3],
}
fn v(V(x, y, z): V, V(a, b, c): V) -> Vertex {
    Vertex {
        p: [x, y, z],
        n: [a, b, c],
    }
}
#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
pub struct Instance {
    pub pos: [f32; 4],
    pub size: [f32; 4],
    pub color: [f32; 4],
    pub rot: [f32; 4],
}
pub const SKY: usize = 0;
pub const BALL: usize = 1;
pub const MINI: usize = 2;
pub const CYL: usize = 3;
pub const CUBE: usize = 4;
pub const RING: usize = 5;
pub const GEM: usize = 6;
pub const LEAF: usize = 7;
pub const SHADE: usize = 8;
pub const SOAP: usize = 9;
pub const COUNT: usize = 10;

fn grid(out: &mut Vec<Vertex>, cols: usize, rows: usize, f: impl Fn(f32, f32) -> Vertex) {
    for j in 0..rows {
        for i in 0..cols {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                out.push(f(
                    (i + a) as f32 / cols as f32,
                    (j + b) as f32 / rows as f32,
                ))
            }
        }
    }
}
fn shapes() -> (Vec<Vertex>, Vec<Range<u32>>) {
    let mut t = Vec::new();
    let mut ranges = Vec::new();
    for k in 0..COUNT {
        let start = t.len() as u32;
        match k {
            SKY | SHADE => grid(&mut t, 1, 1, |u, w| v(V(u * 2. - 1., w * 2. - 1., 0.), UP)),
            BALL | MINI | SOAP => {
                let q = if k == MINI { 5 } else { 18 };
                grid(&mut t, q * 2, q, |a, b| {
                    let (s, c) = (a * TAU).sin_cos();
                    let (y, r) = ((b - 0.5) * TAU * 0.5).sin_cos();
                    let p = V(r * s, y, r * c);
                    v(p, p)
                })
            }
            CYL => {
                grid(&mut t, 80, 1, |u, w| {
                    let (s, c) = (u * TAU).sin_cos();
                    v(V(s, w * 2. - 1., c), V(s, 0., c))
                });
                for y in [-1., 1.] {
                    grid(&mut t, 80, 1, |u, w| {
                        let (s, c) = (u * TAU).sin_cos();
                        v(V(w * s, y, w * c), UP * y)
                    })
                }
            }
            CUBE => {
                for s in [-1., 1.] {
                    for axis in 0..3 {
                        grid(&mut t, 1, 1, |u, w| {
                            let a = u * 2. - 1.;
                            let b = w * 2. - 1.;
                            match axis {
                                0 => v(V(s, a, b), V(s, 0., 0.)),
                                1 => v(V(a, s, b), UP * s),
                                _ => v(V(a, b, s), V(0., 0., s)),
                            }
                        })
                    }
                }
            }
            RING => grid(&mut t, 56, 12, |u, w| {
                let (s, c) = (u * TAU).sin_cos();
                let (a, b) = (w * TAU).sin_cos();
                let n = V(s * a, c * a, b);
                v(V(s, c, 0.) + n * 0.088, n)
            }),
            GEM => {
                let point = |i: usize| {
                    let (x, y) = (i as f32 * TAU / 10.).sin_cos();
                    V(x, y, 0.) * if i.is_multiple_of(2) { 1. } else { 0.53 }
                };
                for i in 0..10 {
                    for z in [-1., 1.] {
                        let a = point(i);
                        let b = point(i + 1);
                        let n = V(a.1 - b.1, b.0 - a.0, 0.) * 1.6;
                        let tip = V(0., 0., z);
                        t.extend([
                            v(tip * 0.39, tip),
                            v(a, n),
                            v(b, n),
                            v(a, n),
                            v(b, n),
                            v((a + b) * 0.5 + tip * 0.04, n),
                        ]);
                    }
                }
            }
            LEAF => t.extend([
                v(V(-1., 0., 0.), UP),
                v(V(1., 0., 0.), UP),
                v(V(0.6, 1., 0.), UP),
            ]),
            _ => unreachable!(),
        }
        ranges.push(start..t.len() as u32)
    }
    (t, ranges)
}
const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
struct Target {
    id: TextureId,
    w: u32,
    h: u32,
    view: TextureView,
    aa: TextureView,
    depth: TextureView,
}
pub struct Renderer {
    pipeline: RenderPipeline,
    bind: BindGroup,
    globals: Buffer,
    vertex: Buffer,
    ranges: Vec<Range<u32>>,
    instances: Buffer,
    target: Option<Target>,
    world: World,
    timer: Option<crate::gpu_time::Timer>,
}
impl Renderer {
    pub fn new(rs: &RenderState) -> Self {
        let d = &rs.device;
        let module = d.create_shader_module(include_wgsl!("aqua.wgsl"));
        let pipeline=d.create_render_pipeline(&RenderPipelineDescriptor{
            label:Some("Aqua"),layout:None,
            vertex:VertexState{module:&module,entry_point:Some("vertex"),compilation_options:Default::default(),
                buffers:&[Some(VertexBufferLayout{array_stride:24,step_mode:VertexStepMode::Vertex,attributes:&vertex_attr_array![0=>Float32x3,1=>Float32x3]}),
                Some(VertexBufferLayout{array_stride:64,step_mode:VertexStepMode::Instance,attributes:&vertex_attr_array![2=>Float32x4,3=>Float32x4,4=>Float32x4,5=>Float32x4]})]},
            primitive:Default::default(),
            depth_stencil:Some(DepthStencilState{format:DEPTH,depth_write_enabled:Some(true),depth_compare:Some(CompareFunction::LessEqual),stencil:Default::default(),bias:Default::default()}),
            multisample:MultisampleState{count:4,..Default::default()},
            fragment:Some(FragmentState{module:&module,entry_point:Some("pixel"),compilation_options:Default::default(),
                targets:&[Some(ColorTargetState{format:FORMAT,blend:Some(BlendState::ALPHA_BLENDING),write_mask:ColorWrites::ALL})]}),
            multiview_mask:None,cache:None,
        });
        let globals = d.create_buffer(&BufferDescriptor {
            label: None,
            size: 96,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let (verts, ranges) = shapes();
        let vertex = d.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&verts),
            usage: BufferUsages::VERTEX,
        });
        let instances = Self::buffer(d, 1024 * 1024);
        Self {
            pipeline,
            bind,
            globals,
            vertex,
            ranges,
            instances,
            target: None,
            world: World::default(),
            timer: crate::gpu_time::Timer::new(d),
        }
    }
    fn buffer(d: &Device, size: u64) -> Buffer {
        d.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
    pub fn gpu_ms(&self) -> Option<f32> {
        self.timer.as_ref().and_then(|q| q.ms)
    }
    pub fn draw(
        &mut self,
        rs: &RenderState,
        scene: &Scene,
        game: Option<&Game>,
        cam: Camera,
        time: f32,
        [w, h]: [u32; 2],
    ) -> TextureId {
        let d = &rs.device;
        if self.target.as_ref().is_none_or(|t| t.w != w || t.h != h) {
            let texture = |format, sample_count| {
                let usage = if sample_count == 1 {
                    TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING
                } else {
                    TextureUsages::RENDER_ATTACHMENT
                };
                d.create_texture(&TextureDescriptor {
                    label: None,
                    size: Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count,
                    dimension: TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
            };
            let view = texture(FORMAT, 1);
            let mut renderer = rs.renderer.write();
            let id = if let Some(old) = &self.target {
                renderer.update_egui_texture_from_wgpu_texture(
                    d,
                    &view,
                    FilterMode::Linear,
                    old.id,
                );
                old.id
            } else {
                renderer.register_native_texture(d, &view, FilterMode::Linear)
            };
            self.target = Some(Target {
                id,
                w,
                h,
                view,
                aa: texture(FORMAT, 4),
                depth: texture(DEPTH, 4),
            });
        }
        let t = self.target.as_ref().unwrap();
        self.world.build(scene, game, time, cam);
        let [r, g, b] = scene.water.map(|x| x as f32 / 255.);
        let globals = [
            cam.eye.four(time),
            cam.forward().four(FOV),
            cam.right().four(w as f32 / h as f32),
            cam.up().four(scene.clouds),
            [r, g, b, 0.],
            [w as f32, h as f32, 0., 0.],
        ];
        rs.queue
            .write_buffer(&self.globals, 0, bytemuck::cast_slice(&globals));
        let data = bytemuck::cast_slice(&self.world.flat);
        if self.instances.size() < data.len() as u64 {
            self.instances = Self::buffer(d, data.len().next_power_of_two() as u64)
        }
        rs.queue.write_buffer(&self.instances, 0, data);
        if let Some(timer) = &mut self.timer {
            timer.poll(&rs.queue)
        }
        let mut enc = d.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("Lagoon"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &t.aa,
                    resolve_target: Some(&t.view),
                    depth_slice: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: self.timer.as_ref().and_then(|q| q.writes()),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.vertex.slice(..));
            pass.set_vertex_buffer(1, self.instances.slice(..));
            let mut start = 0;
            for (i, batch) in self.world.batches.iter().enumerate() {
                let end = start + batch.len() as u32;
                if end > start {
                    pass.draw(self.ranges[i].clone(), start..end)
                }
                start = end;
            }
        }
        if let Some(timer) = &self.timer {
            timer.resolve(&mut enc)
        }
        rs.queue.submit([enc.finish()]);
        if let Some(timer) = &mut self.timer {
            timer.map()
        }
        t.id
    }
}
