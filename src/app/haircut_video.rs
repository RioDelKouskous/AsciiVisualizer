use eframe::egui;
use rand::Rng;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use trend_video::{DecodeLimits, VideoDecoder};

const VIDEO_PATH: &str =
    r"D:\AiFolder\AsciiVisualizer\assets\pictures\PowerOfAHaircut.mp4";
const PLAYBACK_RATE: f64 = 1.45;
const AMBIENT_MAX_EDGE: usize = 96;

struct DecodedFrame {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

pub struct HaircutVideo {
    path: PathBuf,
    latest_frame: Arc<Mutex<Option<DecodedFrame>>>,
    cancel: Option<Arc<AtomicBool>>,
    finished: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    started: bool,
    finished_at: Option<Instant>,
    main_texture: Option<egui::TextureHandle>,
    ambient_texture: Option<egui::TextureHandle>,
    frame_size: Option<[usize; 2]>,
}

impl HaircutVideo {
    /// Returns a pending overlay for one in ten launches, but only when the
    /// user's local MP4 exists. The clip is never copied into the repository.
    pub fn roll() -> Option<Self> {
        let path = resolve_video_path()?;
        let mut rng = rand::rng();
        if rng.random_range(0_u8..3_u8) != 0 {
            return None;
        }
        
        Some(Self {
            path,
            latest_frame: Arc::new(Mutex::new(None)),
            cancel: None,
            finished: Arc::new(AtomicBool::new(false)),
            error: Arc::new(Mutex::new(None)),
            started: false,
            finished_at: None,
            main_texture: None,
            ambient_texture: None,
            frame_size: None,
        })
    }

    fn start_worker(&mut self) {
        if self.started {
            return;
        }
        self.started = true;

        let latest_frame = Arc::clone(&self.latest_frame);
        let cancel = Arc::new(AtomicBool::new(false));
        let finished = Arc::clone(&self.finished);
        let error = Arc::clone(&self.error);
        let worker_cancel = Arc::clone(&cancel);
        let path = self.path.clone();

        self.cancel = Some(cancel);

        let spawn_result = thread::Builder::new()
            .name("NEXUS haircut easter egg".to_owned())
            .spawn(move || {
                let result = decode_video(&path, &latest_frame, &worker_cancel);
                if let Err(message) = result {
                    if !worker_cancel.load(Ordering::Acquire) {
                        if let Ok(mut slot) = error.lock() {
                            *slot = Some(message);
                        }
                    }
                }
                finished.store(true, Ordering::Release);
            });

        if let Err(spawn_error) = spawn_result {
            if let Ok(mut slot) = self.error.lock() {
                *slot = Some(format!("Could not start the video decoder: {spawn_error}"));
            }
            self.finished.store(true, Ordering::Release);
        }
    }

    /// Draws the clip in its native aspect ratio over a blurred, darkened copy
    /// of its own colors. Returns true once playback has finished.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> bool {
        self.start_worker();

        // Keep only the freshest decoded frame instead of displaying a backlog.
        // If decoding briefly outruns the UI, stale pending frames are overwritten.
        let newest_frame = self.latest_frame
            .lock()
            .ok()
            .and_then(|mut pending| pending.take());
        if let Some(frame) = newest_frame {
            self.upload_frame(ctx, frame);
        }

        let is_finished = self.finished.load(Ordering::Acquire);
        if is_finished && self.finished_at.is_none() {
            self.finished_at = Some(Instant::now());
        }

        if is_finished && self.main_texture.is_none() {
            self.report_error();
            return true;
        }

        if let Some(video_texture) = &self.main_texture {
            let screen = ui.max_rect();
            let painter = ui.painter_at(screen);
            let uv = egui::Rect::from_min_max(
                egui::pos2(0.0, 0.0),
                egui::pos2(1.0, 1.0),
            );

            painter.rect_filled(screen, 0.0, egui::Color32::BLACK);

            // The blurred copy fills every empty area with the clip's ambient
            // colors; the dark veil keeps the centered source readable.
            if let Some(ambient_texture) = &self.ambient_texture {
                painter.image(
                    ambient_texture.id(),
                    screen,
                    uv,
                    egui::Color32::WHITE,
                );
                painter.rect_filled(
                    screen,
                    0.0,
                    egui::Color32::from_black_alpha(112),
                );
            }

            let [video_width, video_height] = self.frame_size.unwrap_or([16, 9]);
            let video_aspect = video_width as f32 / video_height.max(1) as f32;
            let screen_aspect = screen.width() / screen.height().max(1.0);
            let video_rect = if video_aspect >= screen_aspect {
                let height = screen.width() / video_aspect.max(0.01);
                egui::Rect::from_center_size(
                    screen.center(),
                    egui::vec2(screen.width(), height),
                )
            } else {
                let width = screen.height() * video_aspect;
                egui::Rect::from_center_size(
                    screen.center(),
                    egui::vec2(width, screen.height()),
                )
            };

            painter.image(
                video_texture.id(),
                video_rect,
                uv,
                egui::Color32::WHITE,
            );
        }

        if is_finished
            && self.finished_at.is_some_and(|finished_at| {
                finished_at.elapsed() >= Duration::from_millis(90)
            })
        {
            self.report_error();
            return true;
        }

        ctx.request_repaint_after(Duration::from_millis(8));
        false
    }

    fn upload_frame(&mut self, ctx: &egui::Context, frame: DecodedFrame) {
        let size = [frame.width, frame.height];
        let image = egui::ColorImage::from_rgba_unmultiplied(size, &frame.rgba);
        if let Some(texture) = &mut self.main_texture {
            texture.set(image, egui::TextureOptions::LINEAR);
        } else {
            self.main_texture = Some(ctx.load_texture(
                "nexus-haircut-video",
                image,
                egui::TextureOptions::LINEAR,
            ));
        }

        let (ambient_width, ambient_height, ambient_rgba) =
            build_ambient_image(&frame.rgba, frame.width, frame.height);
        let ambient_image = egui::ColorImage::from_rgba_unmultiplied(
            [ambient_width, ambient_height],
            &ambient_rgba,
        );
        if let Some(texture) = &mut self.ambient_texture {
            texture.set(ambient_image, egui::TextureOptions::LINEAR);
        } else {
            self.ambient_texture = Some(ctx.load_texture(
                "nexus-haircut-ambient",
                ambient_image,
                egui::TextureOptions::LINEAR,
            ));
        }

        self.frame_size = Some(size);
    }

    fn report_error(&mut self) {
        if let Ok(mut slot) = self.error.lock() {
            if let Some(message) = slot.take() {
                eprintln!("Fairy Fountain video easter egg: {message}");
            }
        }
    }
}

impl Drop for HaircutVideo {
    fn drop(&mut self) {
        if let Some(cancel) = &self.cancel {
            cancel.store(true, Ordering::Release);
        }
    }
}

fn resolve_video_path() -> Option<PathBuf> {
    let relative = PathBuf::from("assets/pictures/PowerOfAHaircut.mp4");
    let mut candidates = vec![PathBuf::from(VIDEO_PATH), relative];

    if let Ok(executable) = std::env::current_exe() {
        if let Some(directory) = executable.parent() {
            candidates.push(directory.join("assets/pictures/PowerOfAHaircut.mp4"));
            if let Some(project_root) = directory.parent().and_then(Path::parent) {
                candidates.push(project_root.join("assets/pictures/PowerOfAHaircut.mp4"));
            }
        }
    }

    candidates.into_iter().find(|path| path.is_file())
}

fn decode_video(
    path: &Path,
    latest_frame: &Mutex<Option<DecodedFrame>>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let mut decoder = VideoDecoder::open(path, DecodeLimits::default())
        .map_err(|error| format!("Could not open {}: {error}", path.display()))?;
    let duration = decoder.info().duration;
    if duration.is_zero() {
        return Err("The MP4 reports an empty duration.".to_owned());
    }

    let playback_started = Instant::now();
    let mut last_timestamp = None;

    while !cancel.load(Ordering::Acquire) {
        let media_time = Duration::from_secs_f64(
            playback_started.elapsed().as_secs_f64() * PLAYBACK_RATE,
        );
        if media_time >= duration {
            break;
        }

        match decoder
            .frame_for_time(media_time)
            .map_err(|error| format!("Video frame decode failed: {error}"))?
        {
            Some(frame) => {
                let timestamp = frame.timestamp();
                if last_timestamp == Some(timestamp) {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }

                let view = frame
                    .view()
                    .map_err(|error| format!("Could not read decoded video frame: {error}"))?;
                let width = view.width() as usize;
                let height = view.height() as usize;
                let row_bytes = width
                    .checked_mul(4)
                    .ok_or_else(|| "Decoded frame width overflowed.".to_owned())?;
                if width == 0 || height == 0 || view.stride() < row_bytes {
                    return Err("The decoder returned an invalid frame size.".to_owned());
                }

                let total_bytes = row_bytes
                    .checked_mul(height)
                    .ok_or_else(|| "Decoded frame allocation overflowed.".to_owned())?;
                let required_source_bytes = (height - 1)
                    .checked_mul(view.stride())
                    .and_then(|offset| offset.checked_add(row_bytes))
                    .ok_or_else(|| "Decoded frame stride overflowed.".to_owned())?;
                if required_source_bytes > view.pixels().len() {
                    return Err("The decoded frame buffer was shorter than its stride.".to_owned());
                }

                let mut rgba = Vec::with_capacity(total_bytes);
                for y in 0..height {
                    let start = y * view.stride();
                    rgba.extend_from_slice(&view.pixels()[start..start + row_bytes]);
                }

                last_timestamp = Some(timestamp);
                let decoded = DecodedFrame {
                    width,
                    height,
                    rgba,
                };
                match latest_frame.lock() {
                    Ok(mut pending) => *pending = Some(decoded),
                    Err(_) => return Err("The video frame hand-off lock was poisoned.".to_owned()),
                }
            }
            None => thread::sleep(Duration::from_millis(2)),
        }
    }

    Ok(())
}

fn build_ambient_image(
    source: &[u8],
    source_width: usize,
    source_height: usize,
) -> (usize, usize, Vec<u8>) {
    let largest_side = source_width.max(source_height).max(1);
    let scale = (AMBIENT_MAX_EDGE as f32 / largest_side as f32).min(1.0);
    let width = ((source_width as f32 * scale).round() as usize).max(12);
    let height = ((source_height as f32 * scale).round() as usize).max(12);
    let mut reduced = vec![0_u8; width * height * 4];

    // Sample a small grid per output pixel. This keeps the ambilight texture
    // inexpensive to rebuild even when the source video is full HD.
    for y in 0..height {
        let y0 = y * source_height / height;
        let y1 = (((y + 1) * source_height / height).max(y0 + 1)).min(source_height);
        for x in 0..width {
            let x0 = x * source_width / width;
            let x1 = (((x + 1) * source_width / width).max(x0 + 1)).min(source_width);
            let mut sum = [0_u32; 3];
            let mut samples = 0_u32;

            for sample_y in 0..4 {
                let sy = (y0 + ((2 * sample_y + 1) * (y1 - y0) / 8)).min(source_height - 1);
                for sample_x in 0..4 {
                    let sx = (x0 + ((2 * sample_x + 1) * (x1 - x0) / 8)).min(source_width - 1);
                    let source_index = (sy * source_width + sx) * 4;
                    sum[0] += source[source_index] as u32;
                    sum[1] += source[source_index + 1] as u32;
                    sum[2] += source[source_index + 2] as u32;
                    samples += 1;
                }
            }

            let target_index = (y * width + x) * 4;
            reduced[target_index] = (sum[0] / samples) as u8;
            reduced[target_index + 1] = (sum[1] / samples) as u8;
            reduced[target_index + 2] = (sum[2] / samples) as u8;
            reduced[target_index + 3] = 255;
        }
    }

    // A separable five-tap blur turns the reduced image into soft ambient light.
    const WEIGHTS: [u32; 5] = [1, 2, 3, 2, 1];
    let mut horizontal = vec![0_u8; reduced.len()];
    let mut blurred = vec![0_u8; reduced.len()];

    for y in 0..height {
        for x in 0..width {
            let target = (y * width + x) * 4;
            let mut sum = [0_u32; 3];
            let mut weight_sum = 0_u32;
            for tap in 0..5 {
                let sample_x = (x as isize + tap as isize - 2)
                    .clamp(0, width as isize - 1) as usize;
                let weight = WEIGHTS[tap];
                let index = (y * width + sample_x) * 4;
                for channel in 0..3 {
                    sum[channel] += reduced[index + channel] as u32 * weight;
                }
                weight_sum += weight;
            }
            for channel in 0..3 {
                horizontal[target + channel] = (sum[channel] / weight_sum) as u8;
            }
            horizontal[target + 3] = 255;
        }
    }

    for y in 0..height {
        for x in 0..width {
            let target = (y * width + x) * 4;
            let mut sum = [0_u32; 3];
            let mut weight_sum = 0_u32;
            for tap in 0..5 {
                let sample_y = (y as isize + tap as isize - 2)
                    .clamp(0, height as isize - 1) as usize;
                let weight = WEIGHTS[tap];
                let index = (sample_y * width + x) * 4;
                for channel in 0..3 {
                    sum[channel] += horizontal[index + channel] as u32 * weight;
                }
                weight_sum += weight;
            }
            for channel in 0..3 {
                blurred[target + channel] = (sum[channel] / weight_sum) as u8;
            }
            blurred[target + 3] = 255;
        }
    }

    (width, height, blurred)
}
