use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use std::sync::atomic::{AtomicU64, Ordering};

const ATLAS_COLUMNS: u32 = 5;
const ATLAS_ROWS: u32 = 5;
const TILE_WIDTH: u32 = 8;
const TILE_HEIGHT: u32 = 12;
static NEXT_DELUXE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy)]
struct FrameState {
    width: usize,
    height: usize,
    time: f32,
    scene: u32,
    level_event_mode: f32,
    pointer: [f32; 2],
    pointer_active: bool,
    primary_down: bool,
    flashlight_on: bool,
    click_position: [f32; 2],
    supernova: f32,
    flashlight_pulse: f32,
    warp_pulse: f32,
    sequence: u64,
}

pub(super) struct DeluxeGpu {
    frame: Option<FrameState>,
}

impl DeluxeGpu {
    pub(super) fn new() -> Self {
        Self { frame: None }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_frame(
        &mut self,
        width: usize,
        height: usize,
        time: f32,
        scene: u32,
        level_event_mode: f32,
        pointer: [f32; 2],
        pointer_active: bool,
        primary_down: bool,
        flashlight_on: bool,
        click_position: [f32; 2],
        supernova: f32,
        flashlight_pulse: f32,
        warp_pulse: f32,
    ) {
        let sequence = NEXT_DELUXE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        self.frame = Some(FrameState {
            width,
            height,
            time,
            scene,
            level_event_mode,
            pointer,
            pointer_active,
            primary_down,
            flashlight_on,
            click_position,
            supernova,
            flashlight_pulse,
            warp_pulse,
            sequence,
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
        let callback = DeluxeCallback {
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

struct DeluxeCallback {
    rect: egui::Rect,
    target_format: wgpu::TextureFormat,
    frame: FrameState,
    cell_width: f32,
    cell_height: f32,
    color_scale: f32,
}

impl egui_wgpu::CallbackTrait for DeluxeCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let recreate = callback_resources
            .get::<DeluxeResources>()
            .is_none_or(|resources| resources.target_format != self.target_format);
        if recreate {
            callback_resources.insert(DeluxeResources::new(device, queue, self.target_format));
        }
        let Some(resources) = callback_resources.get_mut::<DeluxeResources>() else {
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
        for value in [self.color_scale, self.frame.scene as f32, 0.0, 0.0] {
            draw.extend_from_slice(&value.to_ne_bytes());
        }
        queue.write_buffer(&resources.draw_params, 0, &draw);

        if resources.last_sequence != Some(self.frame.sequence) {
            let screen_aspect = (self.rect.width() / self.rect.height().max(1.0)).max(0.35);
            let mut compute = Vec::with_capacity(80);
            for value in [self.frame.width as u32, self.frame.height as u32, self.frame.scene, 0] {
                compute.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [self.frame.time, screen_aspect, self.frame.level_event_mode, 0.0] {
                compute.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.pointer[0],
                self.frame.pointer[1],
                self.frame.click_position[0],
                self.frame.click_position[1],
            ] {
                compute.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.supernova,
                self.frame.flashlight_pulse,
                self.frame.warp_pulse,
                0.0,
            ] {
                compute.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.pointer_active as u32,
                self.frame.primary_down as u32,
                self.frame.flashlight_on as u32,
                0,
            ] {
                compute.extend_from_slice(&value.to_ne_bytes());
            }
            queue.write_buffer(&resources.compute_params, 0, &compute);

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("NEXUS Deluxe world compute"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.compute_pipeline);
            pass.set_bind_group(0, &resources.compute_bind_group, &[]);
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
        let Some(resources) = callback_resources.get::<DeluxeResources>() else { return; };
        render_pass.set_pipeline(&resources.draw_pipeline);
        render_pass.set_bind_group(0, &resources.draw_bind_group, &[]);
        render_pass.draw(0..6, 0..(self.frame.width * self.frame.height) as u32);
    }
}

struct DeluxeResources {
    target_format: wgpu::TextureFormat,
    compute_pipeline: wgpu::ComputePipeline,
    compute_params: wgpu::Buffer,
    output_buffer: wgpu::Buffer,
    compute_bind_group: wgpu::BindGroup,
    draw_pipeline: wgpu::RenderPipeline,
    draw_params: wgpu::Buffer,
    draw_bind_group: wgpu::BindGroup,
    _atlas: wgpu::Texture,
    sampler: wgpu::Sampler,
    width: usize,
    height: usize,
    last_sequence: Option<u64>,
}

impl DeluxeResources {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, target_format: wgpu::TextureFormat) -> Self {
        let compute_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS Deluxe scene compute shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("deluxe_scene.wgsl").into()),
        });
        let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("NEXUS Deluxe scene compute pipeline"),
            layout: None,
            module: &compute_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let draw_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS Deluxe ASCII glyph shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("deluxe_draw.wgsl").into()),
        });
        let draw_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("NEXUS Deluxe instanced ASCII renderer"),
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

        let compute_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS Deluxe compute parameters"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let draw_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS Deluxe draw parameters"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS Deluxe GPU character buffer"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let atlas_pixels = build_atlas();
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("NEXUS shared compact ASCII glyph atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_COLUMNS * TILE_WIDTH,
                height: ATLAS_ROWS * TILE_HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // Upload the compact 5×7 glyph atlas once when the renderer is created.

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
                bytes_per_row: Some(ATLAS_COLUMNS * TILE_WIDTH),
                rows_per_image: Some(ATLAS_ROWS * TILE_HEIGHT),
            },
            wgpu::Extent3d {
                width: ATLAS_COLUMNS * TILE_WIDTH,
                height: ATLAS_ROWS * TILE_HEIGHT,
                depth_or_array_layers: 1,
            },
        );

        let view = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("NEXUS nearest-neighbour glyph sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let compute_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS Deluxe compute bindings"),
            layout: &compute_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: compute_params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: output_buffer.as_entire_binding() },
            ],
        });
        let draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS Deluxe glyph draw bindings"),
            layout: &draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: draw_params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: output_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });

        Self {
            target_format,
            compute_pipeline,
            compute_params,
            output_buffer,
            compute_bind_group,
            draw_pipeline,
            draw_params,
            draw_bind_group,
            _atlas: atlas,
            sampler,
            width: 0,
            height: 0,
            last_sequence: None,
        }
    }

    fn ensure_dimensions(&mut self, device: &wgpu::Device, width: usize, height: usize) {
        if self.width == width && self.height == height { return; }
        self.output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("NEXUS Deluxe resized GPU character buffer"),
            size: (width.saturating_mul(height).saturating_mul(4)).max(4) as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        self.width = width;
        self.height = height;
        self.rebuild_bind_groups(device);
        self.last_sequence = None;
    }

    fn rebuild_bind_groups(&mut self, device: &wgpu::Device) {
        self.compute_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS Deluxe resized compute bindings"),
            layout: &self.compute_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.compute_params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: self.output_buffer.as_entire_binding() },
            ],
        });

        let view = self._atlas.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("NEXUS Deluxe resized glyph draw bindings"),
            layout: &self.draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.draw_params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: self.output_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
    }
}

fn build_atlas() -> Vec<u8> {
    const GLYPHS: [[u8; 7]; 21] = [
        [0b00000; 7],
        [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100],
        [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        [0b00000, 0b00100, 0b00100, 0b00000, 0b00110, 0b00100, 0b01000],
        [0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100],
        [0b00100; 7],
        [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        [0b10000, 0b01000, 0b01000, 0b00100, 0b00010, 0b00010, 0b00001],
        [0b00000, 0b00000, 0b01001, 0b10110, 0b00000, 0b00000, 0b00000],
        [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        [0b00000, 0b11111, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000],
        [0b00100, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00100],
        [0b00000, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b00000],
        [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        [0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000],
        [0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b01010, 0b10001],
        [0b11001, 0b11010, 0b00100, 0b01000, 0b10110, 0b00110, 0b00000],
        [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b01010],
        [0b01110, 0b10001, 0b10111, 0b10101, 0b10111, 0b10000, 0b01110],
        [0b11111; 7],
    ];
    let width = (ATLAS_COLUMNS * TILE_WIDTH) as usize;
    let height = (ATLAS_ROWS * TILE_HEIGHT) as usize;
    let mut pixels = vec![0_u8; width * height];
    for (glyph, rows) in GLYPHS.iter().enumerate() {
        let tile_x = (glyph as u32 % ATLAS_COLUMNS) * TILE_WIDTH;
        let tile_y = (glyph as u32 / ATLAS_COLUMNS) * TILE_HEIGHT;
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..5_u32 {
                if bits & (1_u8 << (4 - col)) != 0 {
                    let px = (tile_x + 1 + col) as usize;
                    let py = (tile_y + 2 + row as u32) as usize;
                    pixels[py * width + px] = 255;
                }
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    #[test]
    fn deluxe_wgsl_shaders_validate() {
        let shaders = [
            ("deluxe scene", include_str!("deluxe_scene.wgsl")),
            ("Deluxe ASCII draw", include_str!("deluxe_draw.wgsl")),
        ];
        for (name, source) in shaders {
            let module = naga::front::wgsl::parse_str(source)
                .unwrap_or_else(|error| panic!("{name} WGSL parsing failed: {error:?}"));
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            );
            validator.validate(&module)
                .unwrap_or_else(|error| panic!("{name} WGSL validation failed: {error:?}"));
        }
    }
}
