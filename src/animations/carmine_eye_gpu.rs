use super::{EyeCellGeometry, EyeFrameParams, IrisTexture};
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use std::sync::Arc;
use wgpu::util::DeviceExt;

const ATLAS_COLUMNS: u32 = 5;
const ATLAS_ROWS: u32 = 4;
const GLYPH_TILE_WIDTH: u32 = 8;
const GLYPH_TILE_HEIGHT: u32 = 12;
const GLYPH_WIDTH: u32 = 5;
const GLYPH_HEIGHT: u32 = 7;

#[derive(Clone, Copy)]
struct GpuFrame {
    width: usize,
    height: usize,
    time: f32,
    gaze: [f32; 2],
    slit: f32,
    dilation: f32,
    lid_open: f32,
    aspect: f32,
    eye_scale: f32,
    params: EyeFrameParams,
    sequence: u64,
}

pub(super) struct CarmineEyeGpu {
    geometry_key: Option<(usize, usize, u32, u32)>,
    geometry_bytes: Arc<[u8]>,
    iris_bytes: Arc<[u8]>,
    frame: Option<GpuFrame>,
    next_sequence: u64,
}

impl CarmineEyeGpu {
    pub(super) fn new(texture: &IrisTexture) -> Self {
        let mut iris_bytes = Vec::with_capacity(texture.rgb.len() * 16);
        for rgb in &texture.rgb {
            push_vec4(&mut iris_bytes, [rgb[0], rgb[1], rgb[2], 0.0]);
        }

        Self {
            geometry_key: None,
            geometry_bytes: Arc::from([]),
            iris_bytes: Arc::from(iris_bytes.into_boxed_slice()),
            frame: None,
            next_sequence: 1,
        }
    }

    pub(super) fn update_scene(
        &mut self,
        geometry_key: (usize, usize, u32, u32),
        geometry: &[EyeCellGeometry],
    ) {
        if self.geometry_key == Some(geometry_key) {
            return;
        }

        let mut bytes = Vec::with_capacity(geometry.len() * 80);
        for cell in geometry {
            push_vec4(&mut bytes, [cell.ax, cell.ay, cell.tx, cell.ty]);
            push_vec4(
                &mut bytes,
                [cell.abs_x, cell.aperture_arch, cell.outer_arch, cell.organic_edge],
            );
            push_vec4(
                &mut bytes,
                [cell.screen_radius, cell.screen_angle, cell.noise, cell.nx],
            );
            push_vec4(
                &mut bytes,
                [cell.ny, cell.nz, cell.skin_noise[0], cell.skin_noise[1]],
            );
            push_vec4(
                &mut bytes,
                [
                    cell.skin_noise[2],
                    cell.fine_fibres,
                    cell.capillaries,
                    cell.speed_glyph as u32 as f32,
                ],
            );
        }

        self.geometry_bytes = Arc::from(bytes.into_boxed_slice());
        self.geometry_key = Some(geometry_key);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_frame(
        &mut self,
        width: usize,
        height: usize,
        time: f32,
        gaze: [f32; 2],
        slit: f32,
        dilation: f32,
        lid_open: f32,
        aspect: f32,
        eye_scale: f32,
        params: EyeFrameParams,
    ) {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        self.frame = Some(GpuFrame {
            width,
            height,
            time,
            gaze,
            slit,
            dilation,
            lid_open,
            aspect,
            eye_scale,
            params,
            sequence,
        });
    }

    pub(super) fn paint(
        &self,
        ui: &mut egui::Ui,
        target_format: wgpu::TextureFormat,
        cell_width_points: f32,
        cell_height_points: f32,
        color_scale: f32,
    ) -> bool {
        let Some(frame) = self.frame else {
            return false;
        };

        let rect = ui.max_rect();
        let callback = CarmineEyeCallback {
            rect,
            target_format,
            width: frame.width,
            height: frame.height,
            geometry_key: self.geometry_key.expect("GPU scene geometry was initialized"),
            geometry_bytes: Arc::clone(&self.geometry_bytes),
            iris_bytes: Arc::clone(&self.iris_bytes),
            cell_width_points,
            cell_height_points,
            color_scale: color_scale.clamp(0.65, 1.35),
            frame,
        };

        ui.painter()
            .add(egui_wgpu::Callback::new_paint_callback(rect, callback));
        true
    }
}

struct CarmineEyeCallback {
    rect: egui::Rect,
    target_format: wgpu::TextureFormat,
    width: usize,
    height: usize,
    geometry_key: (usize, usize, u32, u32),
    geometry_bytes: Arc<[u8]>,
    iris_bytes: Arc<[u8]>,
    cell_width_points: f32,
    cell_height_points: f32,
    color_scale: f32,
    frame: GpuFrame,
}

impl egui_wgpu::CallbackTrait for CarmineEyeCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen_descriptor: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let recreate = callback_resources
            .get::<CarmineEyeRenderResources>()
            .is_none_or(|resources| resources.target_format != self.target_format);

        if recreate {
            callback_resources.insert(CarmineEyeRenderResources::new(
                device,
                queue,
                self.target_format,
                &self.iris_bytes,
            ));
        }

        let Some(resources) = callback_resources.get_mut::<CarmineEyeRenderResources>() else {
            return Vec::new();
        };

        resources.ensure_scene(
            device,
            self.width,
            self.height,
            self.geometry_key,
            &self.geometry_bytes,
        );

        let pixels_per_point = screen_descriptor.pixels_per_point;
        let mut draw_uniform = Vec::with_capacity(48);
        for value in [
            self.rect.width() * pixels_per_point,
            self.rect.height() * pixels_per_point,
            self.cell_width_points * pixels_per_point,
            self.cell_height_points * pixels_per_point,
        ] {
            draw_uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [self.width as u32, self.height as u32, 0, 0] {
            draw_uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [self.color_scale, 0.0, 0.0, 0.0] {
            draw_uniform.extend_from_slice(&value.to_ne_bytes());
        }
        queue.write_buffer(&resources.draw_params_buffer, 0, &draw_uniform);

        if resources.last_sequence != Some(self.frame.sequence) {
            let mut compute_uniform = Vec::with_capacity(80);
            for value in [self.width as u32, self.height as u32, 0, 0] {
                compute_uniform.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [self.frame.time, self.frame.gaze[0], self.frame.gaze[1], self.frame.slit] {
                compute_uniform.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.dilation,
                self.frame.params.rush_strength,
                self.frame.lid_open,
                0.0,
            ] {
                compute_uniform.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.aspect,
                self.frame.eye_scale,
                self.frame.params.cy,
                self.frame.params.sy,
            ] {
                compute_uniform.extend_from_slice(&value.to_ne_bytes());
            }
            for value in [
                self.frame.params.cp,
                self.frame.params.sp,
                self.frame.params.pupil_radius,
                0.0,
            ] {
                compute_uniform.extend_from_slice(&value.to_ne_bytes());
            }
            queue.write_buffer(&resources.compute_params_buffer, 0, &compute_uniform);

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("NEXUS Carmine Eye GPU shading"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.compute_pipeline);
            pass.set_bind_group(0, &resources.compute_bind_group, &[]);
            pass.dispatch_workgroups(
                self.width.div_ceil(8) as u32,
                self.height.div_ceil(8) as u32,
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
        let Some(resources) = callback_resources.get::<CarmineEyeRenderResources>() else {
            return;
        };

        render_pass.set_pipeline(&resources.draw_pipeline);
        render_pass.set_bind_group(0, &resources.draw_bind_group, &[]);
        render_pass.draw(0..6, 0..(self.width * self.height) as u32);
    }
}

struct CarmineEyeRenderResources {
    target_format: wgpu::TextureFormat,
    compute_pipeline: wgpu::ComputePipeline,
    compute_params_buffer: wgpu::Buffer,
    geometry_buffer: wgpu::Buffer,
    iris_buffer: wgpu::Buffer,
    output_buffer: wgpu::Buffer,
    compute_bind_group: wgpu::BindGroup,
    draw_pipeline: wgpu::RenderPipeline,
    draw_params_buffer: wgpu::Buffer,
    draw_bind_group: wgpu::BindGroup,
    _glyph_atlas: wgpu::Texture,
    glyph_sampler: wgpu::Sampler,
    width: usize,
    height: usize,
    geometry_key: Option<(usize, usize, u32, u32)>,
    last_sequence: Option<u64>,
}

impl CarmineEyeRenderResources {
    fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_format: wgpu::TextureFormat,
        iris_bytes: &[u8],
    ) -> Self {
        let compute_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS Carmine Eye compute shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("carmine_eye.wgsl").into()),
        });
        let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("NEXUS Carmine Eye compute pipeline"),
            layout: None,
            module: &compute_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let draw_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS Carmine Eye glyph draw shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("carmine_eye_draw.wgsl").into()),
        });
        let draw_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("NEXUS Carmine Eye batched glyph pipeline"),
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

        let compute_params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Carmine Eye compute uniforms"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let draw_params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Carmine Eye glyph draw uniforms"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let geometry_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Carmine Eye initial geometry"),
            contents: &[0_u8; 80],
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        let iris_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Carmine Eye iris texture"),
            contents: iris_bytes,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Carmine Eye GPU character buffer"),
            size: 16,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let atlas_bytes = build_glyph_atlas();
        let glyph_atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("NEXUS 5x7 ASCII glyph atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_COLUMNS * GLYPH_TILE_WIDTH,
                height: ATLAS_ROWS * GLYPH_TILE_HEIGHT,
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
                texture: &glyph_atlas,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas_bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ATLAS_COLUMNS * GLYPH_TILE_WIDTH),
                rows_per_image: Some(ATLAS_ROWS * GLYPH_TILE_HEIGHT),
            },
            wgpu::Extent3d {
                width: ATLAS_COLUMNS * GLYPH_TILE_WIDTH,
                height: ATLAS_ROWS * GLYPH_TILE_HEIGHT,
                depth_or_array_layers: 1,
            },
        );
        let glyph_atlas_view = glyph_atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let glyph_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("NEXUS nearest-filter ASCII glyph sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let compute_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Carmine Eye compute bindings"),
            layout: &compute_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: compute_params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: geometry_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: iris_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: output_buffer.as_entire_binding(),
                },
            ],
        });

        let draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Carmine Eye glyph draw bindings"),
            layout: &draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: draw_params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&glyph_atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&glyph_sampler),
                },
            ],
        });

        Self {
            target_format,
            compute_pipeline,
            compute_params_buffer,
            geometry_buffer,
            iris_buffer,
            output_buffer,
            compute_bind_group,
            draw_pipeline,
            draw_params_buffer,
            draw_bind_group,
            _glyph_atlas: glyph_atlas,
            glyph_sampler,
            width: 0,
            height: 0,
            geometry_key: None,
            last_sequence: None,
        }
    }

    fn ensure_scene(
        &mut self,
        device: &wgpu::Device,
        width: usize,
        height: usize,
        geometry_key: (usize, usize, u32, u32),
        geometry_bytes: &[u8],
    ) {
        let geometry_changed = self.geometry_key != Some(geometry_key);
        let dimensions_changed = self.width != width || self.height != height;

        if geometry_changed {
            self.geometry_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Carmine Eye cached cell geometry"),
                contents: geometry_bytes,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            });
            self.geometry_key = Some(geometry_key);
        }

        if dimensions_changed {
            self.output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Carmine Eye GPU character buffer"),
                size: (width * height * 4).max(4) as u64,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            });
            self.width = width;
            self.height = height;
        }

        if geometry_changed || dimensions_changed {
            self.rebuild_bind_groups(device);
            self.last_sequence = None;
        }
    }

    fn rebuild_bind_groups(&mut self, device: &wgpu::Device) {
        self.compute_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Carmine Eye compute bindings"),
            layout: &self.compute_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.compute_params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.geometry_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.iris_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.output_buffer.as_entire_binding(),
                },
            ],
        });

        self.draw_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Carmine Eye glyph draw bindings"),
            layout: &self.draw_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.draw_params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.output_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(
                        &self._glyph_atlas.create_view(&wgpu::TextureViewDescriptor::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.glyph_sampler),
                },
            ],
        });
    }
}

fn build_glyph_atlas() -> Vec<u8> {
    // The bitmap order matches ASCII_RAMP in carmine_eye.rs:
    // space . , : ; ! | / \ ~ - = + * x o X % # @
    const GLYPHS: [[u8; 7]; 20] = [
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
    ];

    let width = (ATLAS_COLUMNS * GLYPH_TILE_WIDTH) as usize;
    let height = (ATLAS_ROWS * GLYPH_TILE_HEIGHT) as usize;
    let mut pixels = vec![0_u8; width * height];

    for (glyph_index, rows) in GLYPHS.iter().enumerate() {
        let tile_x = (glyph_index as u32 % ATLAS_COLUMNS) * GLYPH_TILE_WIDTH;
        let tile_y = (glyph_index as u32 / ATLAS_COLUMNS) * GLYPH_TILE_HEIGHT;
        for (glyph_y, bits) in rows.iter().enumerate() {
            for glyph_x in 0..GLYPH_WIDTH {
                if *bits & (1_u8 << (GLYPH_WIDTH - 1 - glyph_x)) != 0 {
                    let x = (tile_x + 1 + glyph_x) as usize;
                    let y = (tile_y + 2 + glyph_y as u32) as usize;
                    pixels[y * width + x] = 255;
                }
            }
        }
    }

    pixels
}

fn push_vec4(output: &mut Vec<u8>, values: [f32; 4]) {
    for value in values {
        output.extend_from_slice(&value.to_ne_bytes());
    }
}


#[cfg(test)]
mod shader_validation_tests {
    #[test]
    fn carmine_eye_wgsl_shaders_validate() {
        let shaders = [
            ("compute", include_str!("carmine_eye.wgsl")),
            ("glyph draw", include_str!("carmine_eye_draw.wgsl")),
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
