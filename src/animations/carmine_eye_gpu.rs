use super::{EyeCellGeometry, EyeFrameParams, IrisTexture};
use crate::engine::{Cell, Frame};
use eframe::egui_wgpu::{self, wgpu};
use wgpu::util::DeviceExt;
use std::sync::{
    mpsc::{self, Receiver, TryRecvError},
    Mutex,
};

struct ReadbackSlot {
    buffer: wgpu::Buffer,
    receiver: Option<Mutex<Receiver<Result<(), wgpu::BufferAsyncError>>>>,
    sequence: u64,
}

pub(super) struct CarmineEyeGpu {
    pipeline: wgpu::ComputePipeline,
    params_buffer: wgpu::Buffer,
    texture_buffer: Option<wgpu::Buffer>,
    geometry_buffer: Option<wgpu::Buffer>,
    output_buffer: Option<wgpu::Buffer>,
    bind_group: Option<wgpu::BindGroup>,
    staging: Vec<ReadbackSlot>,
    width: usize,
    height: usize,
    geometry_key: Option<(usize, usize, u32, u32)>,
    sequence: u64,
}

impl CarmineEyeGpu {
    pub(super) fn new(render_state: &egui_wgpu::RenderState) -> Self {
        let device = &render_state.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("NEXUS Carmine Eye compute shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("carmine_eye.wgsl").into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("NEXUS Carmine Eye compute pipeline"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Carmine Eye frame parameters"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            params_buffer,
            texture_buffer: None,
            geometry_buffer: None,
            output_buffer: None,
            bind_group: None,
            staging: Vec::new(),
            width: 0,
            height: 0,
            geometry_key: None,
            sequence: 0,
        }
    }

    fn ensure_scene(
        &mut self,
        render_state: &egui_wgpu::RenderState,
        width: usize,
        height: usize,
        geometry_key: (usize, usize, u32, u32),
        geometry: &[EyeCellGeometry],
        texture: &IrisTexture,
    ) {
        let device = &render_state.device;
        let texture_changed = self.texture_buffer.is_none();
        let geometry_changed = self.geometry_key != Some(geometry_key);
        let dimensions_changed = self.width != width || self.height != height;

        if texture_changed {
            let mut bytes = Vec::with_capacity(texture.rgb.len() * 16);
            for rgb in &texture.rgb {
                push_vec4(&mut bytes, [rgb[0], rgb[1], rgb[2], 0.0]);
            }
            self.texture_buffer = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Carmine Eye 256x256 iris texture"),
                contents: &bytes,
                usage: wgpu::BufferUsages::STORAGE,
            }));
        }

        if geometry_changed {
            let mut bytes = Vec::with_capacity(geometry.len() * 80);
            for cell in geometry {
                push_vec4(&mut bytes, [cell.ax, cell.ay, cell.tx, cell.ty]);
                push_vec4(&mut bytes, [cell.abs_x, cell.aperture_arch, cell.outer_arch, cell.organic_edge]);
                push_vec4(&mut bytes, [cell.screen_radius, cell.screen_angle, cell.noise, cell.nx]);
                push_vec4(&mut bytes, [cell.ny, cell.nz, cell.skin_noise[0], cell.skin_noise[1]]);
                push_vec4(&mut bytes, [cell.skin_noise[2], cell.fine_fibres, cell.capillaries, cell.speed_glyph as u32 as f32]);
            }
            self.geometry_buffer = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Carmine Eye static per-cell geometry"),
                contents: &bytes,
                usage: wgpu::BufferUsages::STORAGE,
            }));
        }

        if dimensions_changed {
            let output_size = (width * height * 16) as u64;
            self.output_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Carmine Eye GPU cell output"),
                size: output_size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }));
            self.staging = (0..3)
                .map(|_| ReadbackSlot {
                    buffer: device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("Carmine Eye asynchronous readback"),
                        size: output_size,
                        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }),
                    receiver: None,
                    sequence: 0,
                })
                .collect();
        }

        if texture_changed || geometry_changed || dimensions_changed {
            let bind_group_layout = self.pipeline.get_bind_group_layout(0);
            self.bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Carmine Eye compute bindings"),
                layout: &bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.params_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: self.geometry_buffer.as_ref().expect("geometry buffer initialized").as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: self.texture_buffer.as_ref().expect("iris buffer initialized").as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: self.output_buffer.as_ref().expect("output buffer initialized").as_entire_binding(),
                    },
                ],
            }));
        }

        self.width = width;
        self.height = height;
        self.geometry_key = Some(geometry_key);
    }

    fn collect_readbacks(&mut self, device: &wgpu::Device, frame: &mut Frame) {
        let _ = device.poll(wgpu::PollType::Poll);
        let mut ready = Vec::<(u64, usize)>::new();

        for (index, slot) in self.staging.iter_mut().enumerate() {
            let result = slot.receiver.as_ref().map(|receiver| {
                match receiver.lock() {
                    Ok(receiver) => receiver.try_recv(),
                    Err(_) => Err(TryRecvError::Disconnected),
                }
            });
            match result {
                Some(Ok(Ok(()))) => ready.push((slot.sequence, index)),
                Some(Ok(Err(_))) | Some(Err(TryRecvError::Disconnected)) => {
                    slot.receiver = None;
                }
                Some(Err(TryRecvError::Empty)) | None => {}
            }
        }

        ready.sort_unstable_by_key(|(sequence, _)| *sequence);
        let newest = ready.last().map(|(_, index)| *index);

        if let Some(index) = newest {
            let mapped = self.staging[index].buffer.slice(..).get_mapped_range();
            frame.resize_with(self.height, || Vec::with_capacity(self.width));
            for row in frame.iter_mut() {
                row.resize(self.width, None);
                row.fill(None);
            }

            for cell_index in 0..self.width * self.height {
                let offset = cell_index * 16;
                let glyph = read_u32(&mapped[offset..offset + 4]);
                if glyph == 0 {
                    continue;
                }
                let red = read_u32(&mapped[offset + 4..offset + 8]).min(255) as u8;
                let green = read_u32(&mapped[offset + 8..offset + 12]).min(255) as u8;
                let blue = read_u32(&mapped[offset + 12..offset + 16]).min(255) as u8;
                frame[cell_index / self.width][cell_index % self.width] = Some(Cell {
                    character: char::from_u32(glyph).unwrap_or(' '),
                    color: [red, green, blue],
                });
            }
            drop(mapped);
        }

        for (_, index) in ready {
            let slot = &mut self.staging[index];
            slot.buffer.unmap();
            slot.receiver = None;
        }
    }

    pub(super) fn render(
        &mut self,
        render_state: &egui_wgpu::RenderState,
        width: usize,
        height: usize,
        geometry_key: (usize, usize, u32, u32),
        geometry: &[EyeCellGeometry],
        texture: &IrisTexture,
        time: f32,
        gaze: [f32; 2],
        slit: f32,
        dilation: f32,
        lid_open: f32,
        aspect: f32,
        eye_scale: f32,
        params: EyeFrameParams,
        frame: &mut Frame,
    ) {
        self.ensure_scene(render_state, width, height, geometry_key, geometry, texture);
        self.collect_readbacks(&render_state.device, frame);

        let Some(slot_index) = self.staging.iter().position(|slot| slot.receiver.is_none()) else {
            return;
        };

        let mut uniform = Vec::with_capacity(80);
        for value in [width as u32, height as u32, 0, 0] {
            uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [time, gaze[0], gaze[1], slit] {
            uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [dilation, params.rush_strength, lid_open, 0.0] {
            uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [aspect, eye_scale, params.cy, params.sy] {
            uniform.extend_from_slice(&value.to_ne_bytes());
        }
        for value in [params.cp, params.sp, params.pupil_radius, 0.0] {
            uniform.extend_from_slice(&value.to_ne_bytes());
        }
        render_state.queue.write_buffer(&self.params_buffer, 0, &uniform);

        let output_buffer = self.output_buffer.as_ref().expect("output buffer initialized");
        let bind_group = self.bind_group.as_ref().expect("compute bindings initialized");
        let mut encoder = render_state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Carmine Eye compute commands"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Carmine Eye shading pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.dispatch_workgroups(width.div_ceil(8) as u32, height.div_ceil(8) as u32, 1);
        }

        let slot = &mut self.staging[slot_index];
        encoder.copy_buffer_to_buffer(output_buffer, 0, &slot.buffer, 0, (width * height * 16) as u64);
        render_state.queue.submit(Some(encoder.finish()));

        let (sender, receiver) = mpsc::channel();
        slot.sequence = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        slot.receiver = Some(Mutex::new(receiver));
        slot.buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
    }
}

fn push_vec4(output: &mut Vec<u8>, values: [f32; 4]) {
    for value in values {
        output.extend_from_slice(&value.to_ne_bytes());
    }
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}
