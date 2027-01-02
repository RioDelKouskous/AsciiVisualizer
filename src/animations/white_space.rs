//! WHITE SPACE: a quiet white room drawn in pencil, animated frame by frame.
//!
//! Nothing moves smoothly. The whole page is redrawn eight times a second from
//! one of three jitter seeds, which gives the "boiling line" of hand-drawn
//! animation, and every moving part advances on the same drawing count.

use crate::engine::sketch::{Mark, PAGE_HEIGHT, Sketch};
use crate::engine::{Animation, Frame, Interaction};

const DRAWINGS_PER_SECOND: f32 = 8.0;
const PAPER: [u8; 3] = [247, 246, 241];
const INK: [u8; 3] = [34, 33, 36];
const GRAPHITE: [u8; 3] = [104, 102, 108];

type P = [f32; 2];

/// Collects marks for one drawing.
struct Pencil {
    marks: Vec<Mark>,
    /// Which of the three redraws this is.
    variant: u32,
    /// Advances with every stroke so neighbouring lines wobble differently.
    stroke: u32,
}

fn noise(a: u32, b: u32) -> f32 {
    let mut v = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 32767.5 - 1.0
}

/// Points along an ellipse arc, angles in turns.
fn arc(c: P, rx: f32, ry: f32, from: f32, to: f32) -> Vec<P> {
    let steps = ((to - from).abs() * (rx + ry) / 6.0).ceil().clamp(6.0, 90.0) as usize;
    (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32) * std::f32::consts::TAU;
            [c[0] + a.cos() * rx, c[1] + a.sin() * ry]
        })
        .collect()
}

/// A smooth curve through the given points (Catmull-Rom).
fn curve(points: &[P]) -> Vec<P> {
    let mut out = Vec::new();
    let n = points.len();
    for i in 0..n.saturating_sub(1) {
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(n - 1)];
        for step in 0..10 {
            let t = step as f32 / 10.0;
            let (t2, t3) = (t * t, t * t * t);
            let axis = |k: usize| {
                0.5 * (2.0 * p1[k]
                    + (p2[k] - p0[k]) * t
                    + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2
                    + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t3)
            };
            out.push([axis(0), axis(1)]);
        }
    }
    if let Some(last) = points.last() {
        out.push(*last);
    }
    out
}

impl Pencil {
    fn seed(&mut self) -> u32 {
        self.stroke = self.stroke.wrapping_add(1);
        self.stroke.wrapping_mul(131).wrapping_add(self.variant.wrapping_mul(977_003))
    }

    /// Re-sample a path at even spacing and push each sample off it a little.
    fn wobble(&mut self, path: &[P], amount: f32) -> Vec<P> {
        let seed = self.seed();
        let mut out = Vec::new();
        let mut index = 0u32;
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = (dx * dx + dy * dy).sqrt();
            let steps = (length / 22.0).ceil().max(1.0) as usize;
            let (nx, ny) = if length > 0.01 { (-dy / length, dx / length) } else { (0.0, 0.0) };
            for step in 0..steps {
                let t = step as f32 / steps as f32;
                let shift = noise(seed, index) * amount;
                out.push([a[0] + dx * t + nx * shift, a[1] + dy * t + ny * shift]);
                index += 1;
            }
        }
        if let Some(last) = path.last() {
            out.push([
                last[0] + noise(seed, index) * amount,
                last[1] + noise(seed, index + 1) * amount,
            ]);
        }
        out
    }

    /// A pencil line: one firm pass and one faint, looser pass beside it.
    fn line(&mut self, path: &[P], width: f32) {
        let firm = self.wobble(path, 1.3);
        self.marks.push(Mark::Line { points: firm, width, color: INK, alpha: 235 });
        let loose = self.wobble(path, 3.0);
        self.marks.push(Mark::Line { points: loose, width: width * 0.45, color: GRAPHITE, alpha: 120 });
    }

    fn faint(&mut self, path: &[P], width: f32, alpha: u8) {
        let points = self.wobble(path, 1.6);
        self.marks.push(Mark::Line { points, width, color: GRAPHITE, alpha });
    }

    fn fill(&mut self, points: Vec<P>, color: [u8; 3]) {
        self.marks.push(Mark::Fill { points, color });
    }

    /// Outline a convex shape and hide whatever it covers.
    fn solid(&mut self, mut points: Vec<P>, color: [u8; 3], width: f32) {
        self.fill(points.clone(), color);
        if let Some(first) = points.first().copied() {
            points.push(first);
        }
        self.line(&points, width);
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [u8; 3], width: f32) {
        self.fill(vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]], color);
        // Four separate strokes that overshoot the corners, as a hand would.
        self.line(&[[x - 5.0, y], [x + w + 4.0, y]], width);
        self.line(&[[x + w, y - 4.0], [x + w, y + h + 5.0]], width);
        self.line(&[[x + w + 5.0, y + h], [x - 3.0, y + h]], width);
        self.line(&[[x, y + h + 4.0], [x, y - 5.0]], width);
    }

    /// Diagonal shading strokes inside a rectangle.
    fn hatch(&mut self, x: f32, y: f32, w: f32, h: f32, gap: f32, alpha: u8) {
        let mut offset = gap;
        while offset < w + h {
            let a = [x + (offset - h).max(0.0), y + offset.min(h)];
            let b = [x + offset.min(w), y + (offset - w).max(0.0)];
            self.faint(&[a, b], 1.4, alpha);
            offset += gap;
        }
    }

    /// Scribbled tone filling an ellipse, for ground shadows.
    fn scribble(&mut self, c: P, rx: f32, ry: f32, alpha: u8) {
        let mut path = Vec::new();
        let count = (rx / 7.0) as usize;
        for i in 0..=count {
            let t = i as f32 / count.max(1) as f32 * 2.0 - 1.0;
            let x = c[0] + t * rx;
            let reach = (1.0 - t * t).max(0.0).sqrt() * ry;
            let y = if i % 2 == 0 { c[1] - reach } else { c[1] + reach };
            path.push([x, y]);
        }
        self.faint(&path, 1.3, alpha);
    }
}

pub struct WhiteSpace {
    width: usize,
    height: usize,
    cell_aspect: f32,
    clock: f32,
    drawing: u32,
    lamp_on: bool,
    door_open: bool,
    radio_on: bool,
    /// Drawing number at which the bird was last startled.
    startled_at: Option<u32>,
    sketch: Sketch,
}

impl WhiteSpace {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            cell_aspect: 0.56,
            clock: 0.0,
            drawing: 0,
            lamp_on: true,
            door_open: false,
            radio_on: false,
            startled_at: None,
            sketch: Sketch { paper: PAPER, width: 1600.0, marks: Vec::new() },
        };
        scene.redraw();
        scene
    }

    /// A still drawing for the library, sized for a preview of the given shape.
    pub fn preview(time: f32, aspect: f32) -> Sketch {
        let mut scene = Self::new(160, 90);
        scene.drawing = (time * DRAWINGS_PER_SECOND) as u32;
        scene.sketch.width = PAGE_HEIGHT * aspect.clamp(0.5, 3.0);
        scene.redraw();
        scene.sketch
    }

    fn page_width(&self) -> f32 {
        PAGE_HEIGHT * (self.width as f32 * self.cell_aspect / self.height as f32).clamp(0.4, 4.0)
    }

    fn redraw(&mut self) {
        let width = self.sketch.width;
        let t = self.drawing;
        let mut pen = Pencil { marks: Vec::with_capacity(900), variant: t % 3, stroke: 0 };
        // The furniture was composed on a 1600 unit page; shrink to fit narrow ones.
        let fit = (width / 1500.0).min(1.0);
        let cx = 800.0;

        self.draw_ground(&mut pen);
        self.draw_window(&mut pen, [cx - 60.0, 205.0], t);
        self.draw_door(&mut pen, cx - 540.0, t);
        self.draw_armchair(&mut pen, cx - 120.0);
        self.draw_lamp(&mut pen, cx + 175.0);
        self.draw_table_and_radio(&mut pen, cx + 430.0, t);
        self.draw_bird(&mut pen, [cx + 120.0, 742.0], t);
        self.draw_balloon(&mut pen, [cx + 560.0, 250.0], t);
        self.draw_paper_plane(&mut pen, cx, t);

        // Map the 1600 unit composition onto the real page.
        let map = |p: &mut P| {
            p[0] = width * 0.5 + (p[0] - cx) * fit;
            p[1] = 640.0 + (p[1] - 640.0) * fit;
        };
        for mark in &mut pen.marks {
            match mark {
                Mark::Fill { points, .. } | Mark::Line { points, .. } => points.iter_mut().for_each(map),
                Mark::Dot { at, .. } => map(at),
            }
        }

        // Paper grain and stray flecks stay put while the drawing boils.
        for i in 0..(width * 0.55) as u32 {
            let at = [
                (noise(i, 11) * 0.5 + 0.5) * width,
                (noise(i, 29) * 0.5 + 0.5) * PAGE_HEIGHT,
            ];
            let radius = 0.8 + (noise(i, 47) + 1.0) * 0.5;
            pen.marks.push(Mark::Dot { at, radius, color: GRAPHITE, alpha: 38 });
        }
        self.sketch.marks = pen.marks;
    }

    fn draw_ground(&self, pen: &mut Pencil) {
        // No walls: only a few broken floor lines that fade toward the edges.
        for (y, from, to, alpha) in [
            (700.0, -200.0, 420.0, 90),
            (706.0, 520.0, 1180.0, 70),
            (696.0, 1290.0, 1800.0, 90),
            (800.0, 60.0, 300.0, 55),
            (838.0, 900.0, 1320.0, 55),
        ] {
            pen.faint(&[[from, y], [(from + to) * 0.5, y + 3.0], [to, y - 2.0]], 1.6, alpha);
        }
        // Rug.
        let rug = arc([800.0, 745.0], 430.0, 88.0, 0.0, 1.0);
        pen.line(&rug, 2.6);
        pen.faint(&arc([800.0, 745.0], 392.0, 74.0, 0.0, 1.0), 1.4, 150);
        for i in 0..26 {
            let a = i as f32 / 26.0 * std::f32::consts::TAU;
            let from = [800.0 + a.cos() * 430.0, 745.0 + a.sin() * 88.0];
            let to = [800.0 + a.cos() * 456.0, 745.0 + a.sin() * 101.0];
            pen.faint(&[from, to], 1.3, 140);
        }
    }

    fn draw_window(&self, pen: &mut Pencil, c: P, t: u32) {
        // A window with no wall around it; clouds pass through the panes.
        let (x, y, w, h) = (c[0] - 110.0, c[1] - 105.0, 220.0, 210.0);
        pen.rect(x, y, w, h, PAPER, 3.0);
        for k in 0..2 {
            let drift = ((t as f32 * 2.5 + k as f32 * 120.0) % 250.0) - 40.0;
            let left = x + drift;
            let base = y + 55.0 + k as f32 * 78.0;
            let cloud = curve(&[
                [left, base],
                [left + 12.0, base - 20.0],
                [left + 30.0, base - 14.0],
                [left + 45.0, base - 30.0],
                [left + 68.0, base - 10.0],
                [left + 82.0, base],
                [left, base + 2.0],
            ]);
            // Keep only the part inside the frame.
            let inside: Vec<P> = cloud.into_iter().filter(|p| p[0] > x + 6.0 && p[0] < x + w - 6.0).collect();
            if inside.len() > 2 {
                pen.faint(&inside, 1.8, 170);
            }
        }
        pen.line(&[[c[0], y - 3.0], [c[0] + 1.0, y + h + 2.0]], 2.4);
        pen.line(&[[x - 2.0, c[1]], [x + w + 3.0, c[1] - 1.0]], 2.4);
        pen.rect(x - 16.0, y + h, w + 32.0, 14.0, PAPER, 2.4);
    }

    fn draw_door(&self, pen: &mut Pencil, x: f32, t: u32) {
        let (top, bottom, w) = (330.0, 695.0, 190.0);
        pen.scribble([x + 40.0, bottom + 12.0], 150.0, 11.0, 90);
        pen.rect(x - w * 0.5 - 14.0, top - 14.0, w + 28.0, bottom - top + 14.0, PAPER, 3.0);
        let left = x - w * 0.5;
        if self.door_open {
            // Darkness beyond, and the leaf swung toward us.
            pen.fill(vec![[left, top], [left + w, top], [left + w, bottom], [left, bottom]], INK);
            for i in 0..5 {
                let star = [left + 30.0 + i as f32 * 33.0, top + 60.0 + noise(i, 3) * 45.0 + i as f32 * 38.0];
                let r = if (t / 3 + i) % 4 == 0 { 4.0 } else { 2.2 };
                pen.marks.push(Mark::Dot { at: star, radius: r, color: PAPER, alpha: 235 });
            }
            pen.solid(
                vec![[left, top], [left - 88.0, top + 34.0], [left - 88.0, bottom + 30.0], [left, bottom]],
                PAPER,
                3.0,
            );
            pen.line(&arc([left - 66.0, 535.0], 7.0, 9.0, 0.0, 1.05), 2.4);
        } else {
            pen.rect(left, top, w, bottom - top, PAPER, 2.6);
            pen.rect(left + 26.0, top + 30.0, w - 52.0, 130.0, PAPER, 1.8);
            pen.rect(left + 26.0, top + 190.0, w - 52.0, 140.0, PAPER, 1.8);
            pen.line(&arc([left + w - 24.0, 525.0], 9.0, 9.0, 0.0, 1.05), 2.6);
        }
    }

    fn draw_armchair(&self, pen: &mut Pencil, x: f32) {
        pen.scribble([x, 736.0], 170.0, 16.0, 110);
        // Legs first so the seat hides their tops.
        for dx in [-105.0, 95.0] {
            pen.line(&[[x + dx, 700.0], [x + dx + dx.signum() * 8.0, 735.0]], 4.0);
        }
        // Back.
        let mut back = arc([x, 500.0], 112.0, 96.0, 0.5, 1.0);
        back.extend([[x + 112.0, 640.0], [x - 112.0, 640.0]]);
        pen.solid(back, PAPER, 3.2);
        pen.faint(&curve(&[[x - 70.0, 475.0], [x, 452.0], [x + 70.0, 476.0]]), 1.5, 150);
        for row in 0..2 {
            for col in 0..3 {
                let at = [x - 50.0 + col as f32 * 50.0, 505.0 + row as f32 * 50.0];
                pen.line(&arc(at, 4.0, 4.0, 0.0, 1.0), 1.8);
            }
        }
        // Seat and arms.
        pen.rect(x - 128.0, 620.0, 256.0, 82.0, PAPER, 3.0);
        pen.faint(&[[x - 118.0, 652.0], [x + 118.0, 650.0]], 1.6, 160);
        for side in [-1.0_f32, 1.0] {
            let cx = x + side * 140.0;
            pen.rect(cx - 30.0, 588.0, 60.0, 112.0, PAPER, 3.0);
            let mut roll = arc([cx, 588.0], 36.0, 24.0, 0.0, 1.0);
            roll.pop();
            pen.solid(roll, PAPER, 3.0);
            pen.line(&arc([cx, 588.0], 16.0, 10.0, 0.1, 1.2), 1.6);
        }
        pen.hatch(x + 30.0, 658.0, 80.0, 40.0, 13.0, 120);
    }

    fn draw_lamp(&self, pen: &mut Pencil, x: f32) {
        pen.scribble([x, 716.0], 70.0, 9.0, 100);
        pen.solid(arc([x, 710.0], 48.0, 12.0, 0.0, 1.0), PAPER, 2.8);
        pen.line(&curve(&[[x, 708.0], [x - 4.0, 560.0], [x + 2.0, 405.0]]), 4.0);
        let shade = vec![[x - 38.0, 340.0], [x + 38.0, 340.0], [x + 74.0, 428.0], [x - 74.0, 428.0]];
        pen.solid(shade, if self.lamp_on { PAPER } else { [120, 118, 122] }, 3.2);
        pen.line(&[[x + 40.0, 428.0], [x + 41.0, 470.0]], 1.4);
        pen.line(&arc([x + 41.0, 477.0], 6.0, 7.0, 0.0, 1.0), 1.8);
        if self.lamp_on {
            for i in 0..7 {
                let dx = -72.0 + i as f32 * 24.0;
                let reach = 34.0 + noise(i, pen.variant) * 9.0;
                pen.faint(&[[x + dx, 446.0], [x + dx * 1.35, 446.0 + reach]], 1.6, 150);
            }
            pen.hatch(x - 70.0, 360.0, 30.0, 60.0, 14.0, 70);
        } else {
            pen.hatch(x - 55.0, 345.0, 115.0, 78.0, 10.0, 200);
        }
    }

    fn draw_table_and_radio(&self, pen: &mut Pencil, x: f32, t: u32) {
        pen.scribble([x, 722.0], 120.0, 11.0, 100);
        for dx in [-72.0, 72.0] {
            pen.line(&[[x + dx, 610.0], [x + dx * 1.18, 720.0]], 3.6);
        }
        pen.rect(x - 100.0, 596.0, 200.0, 18.0, PAPER, 3.0);
        // Radio.
        pen.rect(x - 70.0, 508.0, 140.0, 88.0, PAPER, 3.0);
        for row in 0..5 {
            let y = 524.0 + row as f32 * 14.0;
            pen.faint(&[[x - 56.0, y], [x + 4.0, y]], 2.0, 200);
        }
        pen.line(&arc([x + 38.0, 538.0], 17.0, 17.0, 0.0, 1.05), 2.4);
        pen.line(&[[x + 38.0, 538.0], [x + 47.0, 528.0]], 2.2);
        pen.line(&arc([x + 38.0, 574.0], 8.0, 8.0, 0.0, 1.05), 2.0);
        pen.line(&[[x + 40.0, 508.0], [x + 104.0, 420.0]], 2.4);
        pen.line(&arc([x + 106.0, 417.0], 4.0, 4.0, 0.0, 1.0), 2.0);
        if self.radio_on {
            for note in 0..3u32 {
                let age = (t + note * 7) % 21;
                let rise = age as f32 * 9.0;
                let nx = x - 40.0 + note as f32 * 30.0 + if (age / 2) % 2 == 0 { -7.0 } else { 7.0 };
                let ny = 488.0 - rise;
                pen.solid(arc([nx, ny], 8.0, 6.0, 0.0, 1.0), INK, 2.0);
                pen.line(&[[nx + 8.0, ny], [nx + 9.0, ny - 30.0], [nx + 20.0, ny - 20.0]], 2.2);
            }
        }
    }

    fn draw_bird(&self, pen: &mut Pencil, home: P, t: u32) {
        // It hops about on the rug; a click sends it on a short flight.
        let flight = self.startled_at.map(|at| t.wrapping_sub(at)).filter(|age| *age < 20);
        let mut at = home;
        let mut flapping = false;
        if let Some(age) = flight {
            let k = age as f32 / 20.0;
            at = [home[0] + (k * std::f32::consts::TAU).sin() * 170.0, home[1] - (k * std::f32::consts::PI).sin() * 320.0];
            flapping = true;
        } else if t % 24 < 2 {
            at[1] -= 22.0;
        }
        let [x, y] = at;
        pen.line(&curve(&[[x - 22.0, y - 4.0], [x - 55.0, y - 20.0], [x - 50.0, y - 6.0], [x - 20.0, y + 6.0]]), 2.4);
        pen.solid(arc([x, y], 30.0, 22.0, 0.0, 1.0), PAPER, 2.8);
        let peck = flight.is_none() && (t / 2) % 17 == 0;
        let head = if peck { [x + 32.0, y - 4.0] } else { [x + 22.0, y - 22.0] };
        pen.solid(arc(head, 17.0, 16.0, 0.0, 1.0), PAPER, 2.8);
        pen.solid(vec![[head[0] + 15.0, head[1] - 4.0], [head[0] + 30.0, head[1] + 2.0], [head[0] + 15.0, head[1] + 7.0]], INK, 1.6);
        pen.marks.push(Mark::Dot { at: [head[0] + 5.0, head[1] - 3.0], radius: 3.0, color: INK, alpha: 255 });
        let lift = if flapping && t % 2 == 0 { -40.0 } else { 10.0 };
        pen.line(&curve(&[[x + 8.0, y - 4.0], [x - 8.0, y + lift], [x - 24.0, y + 2.0]]), 2.4);
        if !flapping {
            for dx in [-6.0, 10.0] {
                pen.line(&[[x + dx, y + 21.0], [x + dx + 2.0, home[1] + 36.0]], 2.0);
            }
        }
    }

    fn draw_balloon(&self, pen: &mut Pencil, at: P, t: u32) {
        let bob = ((t as f32 * 0.22).sin() * 14.0).round();
        let [x, y] = [at[0], at[1] + bob];
        pen.solid(arc([x, y], 52.0, 64.0, 0.0, 1.0), PAPER, 3.0);
        pen.line(&arc([x - 12.0, y - 18.0], 22.0, 28.0, 0.5, 0.72), 1.8);
        pen.solid(vec![[x - 8.0, y + 73.0], [x, y + 63.0], [x + 8.0, y + 73.0]], PAPER, 2.0);
        let sway = (t as f32 * 0.3).sin() * 16.0;
        pen.faint(&curve(&[[x, y + 73.0], [x + sway, y + 130.0], [x - sway, y + 190.0], [x + sway * 0.5, y + 250.0]]), 1.6, 220);
    }

    fn draw_paper_plane(&self, pen: &mut Pencil, cx: f32, t: u32) {
        // Crosses the page every dozen seconds, leaving a dashed trail.
        let k = (t % 96) as f32 / 64.0;
        if k > 1.15 {
            return;
        }
        let path = |k: f32| [cx - 950.0 + k * 1900.0, 150.0 + (k * 7.0).sin() * 55.0 + k * 40.0];
        for i in 1..9 {
            let a = path(k - i as f32 * 0.028);
            let b = path(k - i as f32 * 0.028 - 0.012);
            pen.faint(&[a, b], 1.8, 170 - i * 17);
        }
        let [x, y] = path(k);
        pen.solid(vec![[x + 40.0, y], [x - 30.0, y - 22.0], [x - 12.0, y]], PAPER, 2.4);
        pen.solid(vec![[x + 40.0, y], [x - 12.0, y], [x - 24.0, y + 18.0]], [205, 203, 200], 2.4);
    }

    fn toggle_at(&mut self, x: f32, y: f32) {
        let fit = (self.sketch.width / 1500.0).min(1.0);
        // Back into the 1600 unit composition.
        let px = 800.0 + (x - self.sketch.width * 0.5) / fit;
        let py = 640.0 + (y - 640.0) / fit;
        let within = |l: f32, r: f32, t: f32, b: f32| px >= l && px <= r && py >= t && py <= b;
        if within(150.0, 370.0, 310.0, 700.0) {
            self.door_open = !self.door_open;
        } else if within(890.0, 1060.0, 320.0, 500.0) {
            self.lamp_on = !self.lamp_on;
        } else if within(1150.0, 1310.0, 490.0, 600.0) {
            self.radio_on = !self.radio_on;
        } else if within(860.0, 980.0, 690.0, 800.0) {
            self.startled_at = Some(self.drawing);
        }
    }
}

impl Animation for WhiteSpace {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.sketch.width = self.page_width();
        self.redraw();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.clock += delta.clamp(0.0, 0.1);
        let step = 1.0 / DRAWINGS_PER_SECOND;
        if self.clock >= step {
            self.clock %= step;
            self.drawing = self.drawing.wrapping_add(1);
            self.redraw();
        }
        vec![vec![None; self.width]; self.height]
    }

    fn sketch(&self) -> Option<&Sketch> {
        Some(&self.sketch)
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.max(0.1);
    }

    fn handle_interaction(&mut self, input: Interaction) {
        if input.primary_pressed {
            if let Some([x, y]) = input.cursor {
                self.toggle_at(
                    x / self.width as f32 * self.sketch.width,
                    y / self.height as f32 * PAGE_HEIGHT,
                );
                self.redraw();
            }
        }
    }

    fn background_color(&self) -> Option<[u8; 3]> {
        Some(PAPER)
    }
}
