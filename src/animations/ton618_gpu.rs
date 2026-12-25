use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use std::sync::atomic::{AtomicU64, Ordering};

const SAMPLE_COUNT: u32 = 24;
const RAY_SAMPLE_STRIDE_BYTES: usize = 48;
const MAX_TRACE_STEPS: u32 = 600;
const ATLAS_COLUMNS: u32 = 10;
const ATLAS_ROWS: u32 = 10;
const TILE_WIDTH: u32 = 16;
const TILE_HEIGHT: u32 = 32;
const ATLAS_WIDTH: u32 = ATLAS_COLUMNS * TILE_WIDTH;
const ATLAS_HEIGHT: u32 = ATLAS_ROWS * TILE_HEIGHT;
const GLYPH_COUNT: usize = 95;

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

        let aspect_changed = resources.trace_aspect.is_none_or(|aspect| {
            (aspect - self.frame.cell_aspect).abs() > 0.0001
        });
        if !resources.rays_valid || aspect_changed {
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
                0.0,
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
            resources.trace_aspect = Some(self.frame.cell_aspect);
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
    gas_buffer: wgpu::Buffer,
    output_buffer: wgpu::Buffer,

    draw_pipeline: wgpu::RenderPipeline,
    draw_params: wgpu::Buffer,
    draw_bind_group: wgpu::BindGroup,
    _atlas: wgpu::Texture,
    sampler: wgpu::Sampler,

    width: usize,
    height: usize,
    rays_valid: bool,
    trace_aspect: Option<f32>,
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
            size: (SAMPLE_COUNT as usize * RAY_SAMPLE_STRIDE_BYTES) as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 packed ASCII cells"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let (atlas_pixels, pattern_values) = build_glyph_assets();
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

        let gas_values = build_gas_texture();
        let mut gas_bytes = Vec::with_capacity(gas_values.len() * 4);
        for value in gas_values {
            gas_bytes.extend_from_slice(&value.to_ne_bytes());
        }
        let gas_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS TON 618 precomputed turbulent gas texture"),
            size: gas_bytes.len().max(16) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&gas_buffer, 0, &gas_bytes);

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
            label: Some("NEXUS TON 618 antialiased Hack glyph sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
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
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: gas_buffer.as_entire_binding(),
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
            gas_buffer,
            output_buffer,
            draw_pipeline,
            draw_params,
            draw_bind_group,
            _atlas: atlas,
            sampler,
            width: 0,
            height: 0,
            rays_valid: false,
            trace_aspect: None,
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
            .saturating_mul(RAY_SAMPLE_STRIDE_BYTES)
            .max(RAY_SAMPLE_STRIDE_BYTES);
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
        self.trace_aspect = None;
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
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: self.gas_buffer.as_entire_binding(),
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

fn gas_hash(mut value: u32) -> u32 {
    value = value.wrapping_mul(0x9E37_79B9).wrapping_add(0x85EB_CA6B);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value
}

fn gas_random(value: u32) -> f32 {
    (gas_hash(value) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn build_gas_texture() -> Vec<f32> {
    const TEX_R: usize = 48;
    const TEX_PHI: usize = 512;

    let mut waves = [(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32); 24];
    let mut norm_squared = 0.0_f32;
    for (index, wave) in waves.iter_mut().enumerate() {
        let seed = index as u32 + 7;
        let arm_count = 1.0 + (gas_hash(seed) % 14) as f32;
        let radial_twist = gas_random(seed + 101) * 5.0 - 2.5;
        let phase = gas_random(seed + 211) * std::f32::consts::TAU;
        let amplitude = 0.4 + gas_random(seed + 307) * 0.6;
        *wave = (arm_count, radial_twist, phase, amplitude);
        norm_squared += amplitude * amplitude;
    }
    let normalization = (norm_squared * 0.5).max(0.0001).sqrt();

    let mut texture = Vec::with_capacity(TEX_R * TEX_PHI);
    for row in 0..TEX_R {
        let radius = 2.6 + (9.0 - 2.6) * row as f32 / (TEX_R - 1) as f32;
        let ring = 0.85 + 0.15 * (radius * 9.0).sin();
        for column in 0..TEX_PHI {
            let angle = column as f32 / TEX_PHI as f32 * std::f32::consts::TAU;
            let mut modulation = 0.0_f32;
            for (arm_count, radial_twist, phase, amplitude) in waves {
                modulation += amplitude
                    * (arm_count * angle + radial_twist * radius + phase).sin();
            }
            let fine_eddies = (angle * 37.0 + radius * 9.0
                + (angle * 11.0 + radius * 3.0).sin() * 1.7).sin();
            let hairline_filaments = (angle * 73.0 - radius * 24.0
                + (angle * 17.0).cos()).cos();
            let gas = ring
                * (1.0 + 0.34 * modulation / normalization
                    + 0.085 * fine_eddies + 0.035 * hairline_filaments).clamp(0.18, 1.8);
            texture.push(gas);
        }
    }
    texture
}

fn build_glyph_assets() -> (Vec<u8>, Vec<f32>) {
    use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};

    const SAMPLE_COLUMNS: u32 = 4;
    const SAMPLE_ROWS: u32 = 6;
    const SAMPLE_COUNT: usize = (SAMPLE_COLUMNS * SAMPLE_ROWS) as usize;
    const FONT_SIZE: f32 = 26.0;

    let font = FontArc::try_from_slice(epaint_default_fonts::HACK_REGULAR)
        .expect("egui's bundled Hack monospace font must be valid");
    let scale = PxScale::from(FONT_SIZE);
    let scaled = font.as_scaled(scale);
    let baseline = (TILE_HEIGHT as f32 - (scaled.ascent() - scaled.descent())) * 0.5
        + scaled.ascent();

    let mut atlas = vec![0_u8; (ATLAS_WIDTH * ATLAS_HEIGHT) as usize];
    let mut raw = [[0.0_f32; SAMPLE_COUNT]; GLYPH_COUNT];


    for glyph_index in 0..GLYPH_COUNT {
        let character = char::from_u32(32 + glyph_index as u32)
            .expect("printable ASCII codepoint must be valid");
        let glyph_id = font.glyph_id(character);
        let advance = scaled.h_advance(glyph_id);
        let tile_x = (glyph_index as u32 % ATLAS_COLUMNS) * TILE_WIDTH;
        let tile_y = (glyph_index as u32 / ATLAS_COLUMNS) * TILE_HEIGHT;
        let left = (TILE_WIDTH as f32 - advance).max(0.0) * 0.5;
        let glyph = glyph_id.with_scale_and_position(
            scale,
            point(tile_x as f32 + left, tile_y as f32 + baseline),
        );

        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let origin_x = bounds.min.x.floor() as i32;
            let origin_y = bounds.min.y.floor() as i32;
            outlined.draw(|x, y, coverage| {
                let px = origin_x + x as i32;
                let py = origin_y + y as i32;
                let tile_left = tile_x as i32;
                let tile_top = tile_y as i32;
                if px >= tile_left
                    && px < tile_left + TILE_WIDTH as i32
                    && py >= tile_top
                    && py < tile_top + TILE_HEIGHT as i32
                {
                    let index = py as usize * ATLAS_WIDTH as usize + px as usize;
                    atlas[index] = (coverage.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            });
        }

        // FpvPrince's cinematic renderer samples a 4x6 grid inside each cell.
        // Match each glyph against average ink coverage in those same 24 regions.
        for sample_index in 0..SAMPLE_COUNT {
            let column = (sample_index as u32) % SAMPLE_COLUMNS;
            let row = (sample_index as u32) / SAMPLE_COLUMNS;
            let min_x = column * TILE_WIDTH / SAMPLE_COLUMNS;
            let max_x = (column + 1) * TILE_WIDTH / SAMPLE_COLUMNS;
            let min_y = row * TILE_HEIGHT / SAMPLE_ROWS;
            let max_y = (row + 1) * TILE_HEIGHT / SAMPLE_ROWS;
            let mut coverage_sum = 0.0_f32;
            let mut pixel_count = 0.0_f32;

            for y in min_y..max_y {
                for x in min_x..max_x {
                    let atlas_x = tile_x + x;
                    let atlas_y = tile_y + y;
                    let pixel = atlas[(atlas_y * ATLAS_WIDTH + atlas_x) as usize];
                    coverage_sum += pixel as f32 / 255.0;
                    pixel_count += 1.0;
                }
            }

            let value = coverage_sum / pixel_count.max(1.0);
            raw[glyph_index][sample_index] = value;
        }
    }

    // Match FpvPrince's global glyph normalization: scale all 24 regions by
    // the third-densest printable glyph, preserving the relative ink weight.
    let mut top_means = [0.0_f32; 3];
    for glyph in 0..GLYPH_COUNT {
        let mean = raw[glyph].iter().sum::<f32>() / SAMPLE_COUNT as f32;
        if mean > top_means[0] {
            top_means[2] = top_means[1];
            top_means[1] = top_means[0];
            top_means[0] = mean;
        } else if mean > top_means[1] {
            top_means[2] = top_means[1];
            top_means[1] = mean;
        } else if mean > top_means[2] {
            top_means[2] = mean;
        }
    }
    let pattern_scale = top_means[2].max(0.001);

    // Pack each glyph's 24 shape samples as six vec4 values for WGSL.
    let mut patterns = Vec::with_capacity(GLYPH_COUNT * SAMPLE_COUNT);
    for glyph in 0..GLYPH_COUNT {
        for sample in 0..SAMPLE_COUNT {
            raw[glyph][sample] /= pattern_scale;
        }
        patterns.extend_from_slice(&raw[glyph]);
    }

    (atlas, patterns)
}

#[cfg(test)]
mod tests {
    use super::{build_gas_texture, build_glyph_assets, ATLAS_HEIGHT, ATLAS_WIDTH, GLYPH_COUNT, SAMPLE_COUNT};

    #[test]
    fn ton618_precomputes_finite_wrapped_gas_texture() {
        let gas = build_gas_texture();
        assert_eq!(gas.len(), 48 * 512);
        assert!(gas.iter().all(|value| value.is_finite() && *value >= 0.0));
        assert!(gas.iter().any(|value| *value > 1.0));
    }

    #[test]
    fn ton618_builds_full_printable_ascii_atlas_and_signatures() {
        let (atlas, patterns) = build_glyph_assets();
        assert_eq!(atlas.len(), (ATLAS_WIDTH * ATLAS_HEIGHT) as usize);
        assert_eq!(patterns.len(), GLYPH_COUNT * SAMPLE_COUNT as usize);
        assert!(atlas.iter().any(|pixel| *pixel > 0));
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
