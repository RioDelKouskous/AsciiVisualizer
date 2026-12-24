use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use std::sync::atomic::{AtomicU64, Ordering};

const SAMPLE_COUNT: u32 = 6;
const MAX_TRACE_STEPS: u32 = 600;
const ATLAS_COLUMNS: u32 = 10;
const ATLAS_ROWS: u32 = 10;
const TILE_WIDTH: u32 = 8;
const TILE_HEIGHT: u32 = 12;
const ATLAS_WIDTH: u32 = ATLAS_COLUMNS * TILE_WIDTH;
const ATLAS_HEIGHT: u32 = ATLAS_ROWS * TILE_HEIGHT;

static NEXT_TON618_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy)]
struct FrameState {
    width: usize,
    height: usize,
    time: f32,
    cell_aspect: f32,
    sequence: u64,
}

pub(super) struct Ton618Gpu {
    frame: Option<FrameState>,
}

impl Ton618Gpu {
    pub(super) fn new() -> Self {
        Self { frame: None }
    }

    pub(super) fn update_frame(
        &mut self,
        width: usize,
        height: usize,
        time: f32,
        cell_aspect: f32,
    ) {
        self.frame = Some(FrameState {
            width,
            height,
            time,
            cell_aspect: cell_aspect.clamp(0.25, 1.0),
            sequence: NEXT_TON618_SEQUENCE.fetch_add(1, Ordering::Relaxed),
        });
    }

    pub(super) fn paint(
        &self,
        ui: &mut egui::Ui,
        target_format: wgpu::TextureFormat,
        cell_width: f32,
        cell_height: f32,
        color_scale: f32,
    ) -> bool {
        let Some(frame) = self.frame else { return false; };
        let rect = ui.max_rect();
        let callback = Ton618Callback {
            rect,
            target_format,
            frame,
            cell_width,
            cell_height,
            color_scale: color_scale.clamp(0.65, 1.35),
        };
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(rect, callback));
        true
    }
}

struct Ton618Callback {
    rect: egui::Rect,
    target_format: wgpu::TextureFormat,
    frame: FrameState,
    cell_width: f32,
    cell_height: f32,
    color_scale: f32,
}

impl egui_wgpu::CallbackTrait for Ton618Callback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let recreate = callback_resources
            .get::<Ton618Resources>()
            .is_none_or(|resources| resources.target_format != self.target_format);
        if recreate {
            callback_resources.insert(Ton618Resources::new(device, queue, self.target_format));
        }

        let Some(resources) = callback_resources.get_mut::<Ton618Resources>() else {
            return Vec::new();
        };
        resources.ensure_dimensions(device, self.frame.width, self.frame.height);

        let ppp = screen.pixels_per_point;
        let mut draw = Vec::with_capacity(48);
        for value in [
            self.rect.width() * ppp,
            self.rect.height() * ppp,
            self.cell_width * ppp,
            self.cell_height * ppp,
        ] {
            draw.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [self.frame.width as u32, self.frame.height as u32, 0, 0] {
            draw.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [self.color_scale, 0.0, 0.0, 0.0] {
            draw.extend_from_slice(&value.to_ne_bytes());
        }
        queue.write_buffer(&resources.draw_params, 0, &draw);

        if !resources.rays_valid {
            let unit = (21.5 / self.frame.width.max(1) as f32)
                .max(12.5 * self.frame.cell_aspect / self.frame.height.max(1) as f32);
            let mut trace = Vec::with_capacity(48);
            for value in [
                self.frame.width as u32,
                self.frame.height as u32,
                SAMPLE_COUNT,
                MAX_TRACE_STEPS,
            ] {
                trace.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                9.0_f32.to_radians(),
                24.0,
                unit,
                self.frame.cell_aspect,
            ] {
                trace.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [2.6_f32, 9.0, 0.0, 0.0] {
                trace.extend_from_slice(&value.to_ne_bytes());
            }
            queue.write_buffer(&resources.trace_params, 0, &trace);

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("NEXUS TON 618 ray-path precomputation"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.trace_pipeline);
            pass.set_bind_group(0, &resources.trace_bind_group, &[]);
            pass.dispatch_workgroups(
                self.frame.width.div_ceil(8) as u32,
                self.frame.height.div_ceil(8) as u32,
                1,
            );
            drop(pass);
            resources.rays_valid = true;
        }

        if resources.last_sequence != Some(self.frame.sequence) {
            let mut scene = Vec::with_capacity(32);
            for value in [
                self.frame.width as u32,
                self.frame.height as u32,
                SAMPLE_COUNT,
                0,
            ] {
                scene.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [self.frame.time, 0.0, 0.0, 0.0] {
                scene.extend_from_slice(&value.to_ne_bytes());
            }
            queue.write_buffer(&resources.scene_params, 0, &scene);

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("NEXUS TON 618 live plasma and glyph matching"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.scene_pipeline);
            pass.set_bind_group(0, &resources.scene_bind_group, &[]);
            pass.dispatch_workgroups(
                self.frame.width.div_ceil(8) as u32,
                self.frame.height.div_ceil(8) as u32,
                1,
            );
            drop(pass);
            resources.last_sequence = Some(self.frame.sequence);
        }

        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(resources) = callback_resources.get::<Ton618Resources>() else { return; };
        render_pass.set_pipeline(&resources.draw_pipeline);
        render_pass.set_bind_group(0, &resources.draw_bind_group, &[]);
        render_pass.draw(
            0..6,
            0..(self.frame.width * self.frame.height) as u32,
        );
    }
}

struct Ton618Resources {
    target_format: wgpu::TextureFormat,

    trace_pipeline: wgpu::ComputePipeline,
    trace_params: wgpu::Buffer,
    trace_buffer: wgpu::Buffer,
    trace_bind_group: wgpu::BindGroup,

    scene_pipeline: wgpu::ComputePipeline,
    scene_params: wgpu::Buffer,
    scene_bind_group: wgpu::BindGroup,
    patterns_buffer: wgpu::Buffer,
    output_buffer: wgpu::Buffer,

    draw_pipeline: wgpu::RenderPipeline,
    draw_params: wgpu::Buffer,
    draw_bind_group: wgpu::BindGroup,
    _atlas: wgpu::Texture,
    sampler: wgpu::Sampler,

    width: usize,
    height: usize,
    rays_valid: bool,
    last_sequence: Option<u64>,
}

impl Ton618Resources {
    fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_format: wgpu::TextureFormat,
    ) -> Self {
        let trace_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS TON 618 relativistic ray tracer"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ton618_trace.wgsl").into()),
        });
        let trace_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("NEXUS TON 618 ray precomputation pipeline"),
            layout: None,
            module: &trace_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS TON 618 plasma and glyph matcher"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ton618_scene.wgsl").into()),
        });
        let scene_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("NEXUS TON 618 animated shading pipeline"),
            layout: None,
            module: &scene_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let draw_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS TON 618 95-character ASCII atlas renderer"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ton618_draw.wgsl").into()),
        });
        let draw_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("NEXUS TON 618 instanced glyph renderer"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &draw_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &draw_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview: None,
            cache: None,
        });

        let trace_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 trace parameters"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let scene_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 scene parameters"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let draw_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 draw parameters"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let trace_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 precomputed ray samples"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 packed ASCII cells"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let pattern_values = build_glyph_patterns();
        let mut pattern_bytes = Vec::with_capacity(pattern_values.len() * 4);
        for value in pattern_values {
            pattern_bytes.extend_from_slice(&value.to_ne_bytes());
        }
        let patterns_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 95-glyph shape signatures"),
            size: pattern_bytes.len().max(16) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&patterns_buffer, 0, &pattern_bytes);

        let atlas_pixels = build_atlas();
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("NEXUS TON 618 printable ASCII glyph atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_WIDTH,
                height: ATLAS_HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &atlas,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas_pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ATLAS_WIDTH),
                rows_per_image: Some(ATLAS_HEIGHT),
            },
            wgpu::Extent3d {
                width: ATLAS_WIDTH,
                height: ATLAS_HEIGHT,
                depth_or_array_layers: 1,
            },
        );

        let view = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("NEXUS TON 618 crisp bitmap sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let trace_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 ray trace bindings"),
            layout: &trace_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: trace_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: trace_buffer.as_entire_binding(),
                },
            ],
        });
        let scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 shading bindings"),
            layout: &scene_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: trace_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: patterns_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: output_buffer.as_entire_binding(),
                },
            ],
        });
        let draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 glyph draw bindings"),
            layout: &draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: draw_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        Self {
            target_format,
            trace_pipeline,
            trace_params,
            trace_buffer,
            trace_bind_group,
            scene_pipeline,
            scene_params,
            scene_bind_group,
            patterns_buffer,
            output_buffer,
            draw_pipeline,
            draw_params,
            draw_bind_group,
            _atlas: atlas,
            sampler,
            width: 0,
            height: 0,
            rays_valid: false,
            last_sequence: None,
        }
    }

    fn ensure_dimensions(&mut self, device: &wgpu::Device, width: usize, height: usize) {
        if self.width == width && self.height == height {
            return;
        }

        let cells = width.saturating_mul(height).max(1);
        let ray_bytes = cells
            .saturating_mul(SAMPLE_COUNT as usize)
            .saturating_mul(48)
            .max(4);
        let output_bytes = cells.saturating_mul(4).max(4);

        self.trace_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 resized ray sample buffer"),
            size: ray_bytes as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        self.output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 resized ASCII output buffer"),
            size: output_bytes as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        self.width = width;
        self.height = height;
        self.rays_valid = false;
        self.last_sequence = None;
        self.rebuild_bind_groups(device);
    }

    fn rebuild_bind_groups(&mut self, device: &wgpu::Device) {
        self.trace_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 resized ray trace bindings"),
            layout: &self.trace_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.trace_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.trace_buffer.as_entire_binding(),
                },
            ],
        });

        self.scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 resized shading bindings"),
            layout: &self.scene_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.scene_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.trace_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.patterns_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.output_buffer.as_entire_binding(),
                },
            ],
        });

        let view = self._atlas.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS TON 618 resized draw bindings"),
            layout: &self.draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.draw_params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.output_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
    }
}

fn build_atlas() -> Vec<u8> {
    let mut pixels = vec![0_u8; (ATLAS_WIDTH * ATLAS_HEIGHT) as usize];
    for (glyph_index, rows) in super::font::FONT8X8.iter().enumerate() {
        let tile_x = (glyph_index as u32 % ATLAS_COLUMNS) * TILE_WIDTH;
        let tile_y = (glyph_index as u32 / ATLAS_COLUMNS) * TILE_HEIGHT;
        for (row, bits) in rows.iter().enumerate() {
            for column in 0..8_u32 {
                if bits & (1_u8 << column) != 0 {
                    let px = tile_x + column;
                    let py = tile_y + 2 + row as u32;
                    pixels[(py * ATLAS_WIDTH + px) as usize] = 255;
                }
            }
        }
    }
    pixels
}

fn build_glyph_patterns() -> Vec<f32> {
    const SAMPLE_POINTS: [(f32, f32); 6] = [
        (0.28, 0.20),
        (0.72, 0.20),
        (0.28, 0.50),
        (0.72, 0.50),
        (0.28, 0.80),
        (0.72, 0.80),
    ];
    const SAMPLE_RADIUS: f32 = 1.65;

    let mut raw = [[0.0_f32; 6]; 95];
    let mut maxima = [0.001_f32; 6];

    for (glyph_index, rows) in super::font::FONT8X8.iter().enumerate() {
        for (sample_index, (fx, fy)) in SAMPLE_POINTS.iter().copied().enumerate() {
            let center_x = fx * 8.0;
            let center_y = fy * 8.0;
            let mut coverage = 0.0;
            let mut count = 0.0;
            for y in 0..8 {
                for x in 0..8 {
                    let dx = x as f32 + 0.5 - center_x;
                    let dy = y as f32 + 0.5 - center_y;
                    if dx * dx + dy * dy <= SAMPLE_RADIUS * SAMPLE_RADIUS {
                        if rows[y] & (1_u8 << x) != 0 {
                            coverage += 1.0;
                        }
                        count += 1.0;
                    }
                }
            }
            let value = coverage / count.max(1.0);
            raw[glyph_index][sample_index] = value;
            maxima[sample_index] = maxima[sample_index].max(value);
        }
    }

    let mut output = Vec::with_capacity(95 * 8);
    for glyph in 0..95 {
        for sample in 0..6 {
            raw[glyph][sample] /= maxima[sample];
        }
        output.extend_from_slice(&[
            raw[glyph][0],
            raw[glyph][1],
            raw[glyph][2],
            raw[glyph][3],
            raw[glyph][4],
            raw[glyph][5],
            0.0,
            0.0,
        ]);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{build_atlas, build_glyph_patterns, ATLAS_HEIGHT, ATLAS_WIDTH};

    #[test]
    fn ton618_builds_full_printable_ascii_atlas_and_signatures() {
        let atlas = build_atlas();
        let patterns = build_glyph_patterns();
        assert_eq!(atlas.len(), (ATLAS_WIDTH * ATLAS_HEIGHT) as usize);
        assert_eq!(patterns.len(), 95 * 8);
        assert!(atlas.iter().any(|pixel| *pixel == 255));
        assert!(patterns.iter().any(|value| *value > 0.0));
    }

    #[test]
    fn ton618_gpu_shaders_validate() {
        let shaders = [
            ("TON 618 ray tracing", include_str!("ton618_trace.wgsl")),
            ("TON 618 scene shading", include_str!("ton618_scene.wgsl")),
            ("TON 618 ASCII draw", include_str!("ton618_draw.wgsl")),
        ];
        for (name, source) in shaders {
            let module = naga::front::wgsl::parse_str(source)
                .unwrap_or_else(|error| panic!("{name} WGSL parsing failed: {error:?}"));
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|error| panic!("{name} WGSL validation failed: {error:?}"));
        }
    }
}
