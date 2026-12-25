use crate::engine::{Animation, Cell, Frame, Glow};

pub struct LongHour {
    width: usize,
    height: usize,
    time: f32,
    cell_aspect: f32,
    glows: Vec<Glow>,
}

impl LongHour {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width: width.max(1), height: height.max(1), time: 0.0, cell_aspect: 0.66, glows: Vec::with_capacity(4) }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 { return; }
        if let Some(cell) = frame.get_mut(y as usize).and_then(|row| row.get_mut(x as usize)) {
            *cell = Some(Cell { character, color });
        }
    }

    fn line(frame: &mut Frame, a: (f32, f32), b: (f32, f32), glyph: char, color: [u8; 3]) {
        let (mut x0, mut y0) = (a.0.round() as i32, a.1.round() as i32);
        let (x1, y1) = (b.0.round() as i32, b.1.round() as i32);
        let dx = (x1 - x0).abs(); let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs(); let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            Self::put(frame, x0, y0, glyph, color);
            if x0 == x1 && y0 == y1 { break; }
            let twice = 2 * error;
            if twice >= dy { error += dy; x0 += sx; }
            if twice <= dx { error += dx; y0 += sy; }
        }
    }

    fn hash(x: i32, y: i32) -> u32 {
        let mut n = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B) ^ 0xC2B2_AE35;
        n ^= n >> 16; n = n.wrapping_mul(0x7FEB_352D); n ^ (n >> 15)
    }

    fn noise(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32; let iy = y.floor() as i32;
        let fx = x - x.floor(); let fy = y - y.floor();
        let s = |v: f32| v * v * (3.0 - 2.0 * v);
        let a = Self::hash(ix, iy) as f32 / u32::MAX as f32;
        let b = Self::hash(ix + 1, iy) as f32 / u32::MAX as f32;
        let c = Self::hash(ix, iy + 1) as f32 / u32::MAX as f32;
        let d = Self::hash(ix + 1, iy + 1) as f32 / u32::MAX as f32;
        let top = a + (b - a) * s(fx); let bottom = c + (d - c) * s(fx);
        top + (bottom - top) * s(fy)
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [(a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
         (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
         (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8]
    }

    fn smooth(a: f32, b: f32, x: f32) -> f32 {
        let t = ((x - a) / (b - a).max(0.0001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let w = self.width as f32; let h = self.height as f32;
        for y in 0..self.height {
            let v = y as f32 / h.max(1.0);
            let tint = Self::smooth(0.06, 0.80, v);
            let base = Self::mix([8, 13, 27], [117, 65, 43], tint * 0.82);
            for x in 0..self.width {
                let cloud = Self::noise(x as f32 * 0.045 + self.time * 0.018, y as f32 * 0.11);
                let hash = Self::hash((x / 2) as i32, (y / 2) as i32);
                let (glyph, color) = if v < 0.44 && hash % 149 == 0 {
                    (if hash % 3 == 0 { '+' } else { '.' }, [135, 160, 185])
                } else if cloud > 0.74 && v < 0.52 {
                    (if cloud > 0.84 { '~' } else { '.' }, Self::mix(base, [88, 79, 84], (cloud - 0.70) * 1.3))
                } else {
                    (' ', base)
                };
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }
        let cx = (w * 0.20) as i32; let cy = (h * 0.43) as i32; let r = (h * 0.105).max(3.0);
        for y in (cy as f32 - r * 1.8) as i32..=(cy as f32 + r * 1.8) as i32 {
            for x in (cx as f32 - r * 1.8) as i32..=(cx as f32 + r * 1.8) as i32 {
                let d = (((x-cx).pow(2) + (y-cy).pow(2)) as f32).sqrt();
                if d < r * 1.8 {
                    let halo = (1.0 - d / (r * 1.8)).clamp(0.0, 1.0);
                    Self::put(frame, x, y, if d < r { if (x+y)%4==0 {'='} else {'-'} } else {'.'},
                        Self::mix([29,22,32], [185,91,55], halo * 0.48));
                }
            }
        }
    }

    fn draw_desert(&self, frame: &mut Frame) {
        let w = self.width as f32; let h = self.height as f32;
        for x in 0..self.width {
            let xf = x as f32;
            let ridge = (h * (0.70 + (xf * 0.032).sin() * 0.025 + (xf * 0.083).sin() * 0.010)).round() as i32;
            for y in ridge.max(0)..self.height as i32 {
                let depth = (y as f32 / h.max(1.0)).clamp(0.0, 1.0);
                let color = Self::mix([87,54,46], [23,24,31], Self::smooth(0.69,1.0,depth));
                let hash = Self::hash((x/2) as i32,y);
                let glyph = if y==ridge { if hash&1==0 {'_'} else {'~'} } else if hash%47==0 {'.'} else if hash%31==0 {','} else {' '};
                Self::put(frame,x as i32,y,glyph,color);
            }
        }
        for band in 0..5 {
            let y = h * (0.79 + band as f32 * 0.035);
            let start = (self.time * (2.4 + band as f32 * 0.55) * 0.2).rem_euclid(w+18.0)-18.0;
            for step in 0..(self.width+18) {
                let x = start + step as f32;
                if x>=0.0 && x<w && step%7<5 {
                    Self::put(frame,x as i32,(y+(x*0.07+self.time).sin()*0.7) as i32,'-',[82,61,50]);
                }
            }
        }
    }

    fn draw_tower(&self, frame: &mut Frame) {
        let w=self.width as f32; let h=self.height as f32; if self.width<18 || self.height<12 {return;}
        let cx=w*0.62; let left=cx-w*0.205; let right=cx+w*0.205; let top=h*0.18; let base=h*0.94;
        Self::line(frame,(left+7.0,top+h*0.10),(left,base),'/',[90,77,69]);
        Self::line(frame,(right-7.0,top+h*0.10),(right,base),'\\',[116,87,70]);
        Self::line(frame,(left+7.0,top+h*0.10),(right-7.0,top+h*0.10),'=',[137,103,78]);
        Self::line(frame,(left,base),(right,base),'_',[72,60,56]);
        for step in 0..11 {
            let t=step as f32/11.0; let y=top+h*0.10+(base-top-h*0.10)*t;
            let span=7.0+0.205*w*t;
            Self::line(frame,(cx-span,y),(cx+span,y),'-',if step%2==0 {[77,65,61]} else {[102,79,66]});
            for x in [cx-span+3.0,cx+span-3.0] { Self::put(frame,x as i32,y as i32+1,':',[147,106,78]); }
        }
        for offset in [-0.17_f32,-0.145,0.145,0.17] {
            Self::line(frame,(cx+w*offset,h*0.54),(cx+w*offset+offset.signum()*1.5,base),'|',[108,87,71]);
        }
        Self::line(frame,(cx-w*0.12,h*0.81),(cx+w*0.12,h*0.81),'=',[143,102,72]);
        Self::line(frame,(cx-w*0.09,h*0.94),(cx-w*0.09,h*0.82),'|',[89,72,65]);
        Self::line(frame,(cx+w*0.09,h*0.94),(cx+w*0.09,h*0.82),'|',[89,72,65]);
    }

    fn draw_clock(&self, frame: &mut Frame) {
        let w=self.width as f32; let h=self.height as f32; let cx=w*0.62; let cy=h*0.385; let r=h*0.235;
        for y in 0..self.height {
            for x in 0..self.width {
                let dx=(x as f32-cx)*self.cell_aspect; let dy=y as f32-cy; let d=(dx*dx+dy*dy).sqrt(); let angle=dy.atan2(dx);
                if d>r+1.4 {continue;}
                if d>r-1.7 {
                    let metal=0.5+0.5*(angle*8.0+self.time*0.015).sin();
                    Self::put(frame,x as i32,y as i32,if d>r-0.35 {'O'} else if metal>0.65 {'#'} else {'='},Self::mix([73,50,42],[208,154,87],metal));
                } else {
                    let paper=Self::noise(x as f32*0.16,y as f32*0.24);
                    let minute=((angle+std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU)/std::f32::consts::TAU*60.0).round() as i32%60;
                    if d>r*0.80 && d<r*0.91 {
                        Self::put(frame,x as i32,y as i32,if minute%5==0 {'|'} else {'.'},if minute%5==0 {[71,50,44]} else {[141,100,67]});
                    } else {
                        Self::put(frame,x as i32,y as i32,if paper>0.63 {'.'} else {' '},Self::mix([124,84,58],[215,184,137],paper*0.42+0.34));
                    }
                }
            }
        }
        let n=(r*0.72) as i32;
        for (dx,dy,ch) in [(-1,-n,'X'),(0,-n,'I'),(1,-n,'I'),((n as f32 / self.cell_aspect) as i32,0,'I'),(-((n as f32 / self.cell_aspect) as i32),0,'I'),(-1,n,'V'),(0,n,'I')] {
            Self::put(frame,cx as i32+dx,cy as i32+dy,ch,[76,48,39]);
        }
        let hand=|a:f32,len:f32| (cx+a.sin()*len/self.cell_aspect,cy-a.cos()*len);
        let center=(cx,cy);
        Self::line(frame,center,hand(self.time*0.0012,r*0.47),'-',[77,42,34]);
        Self::line(frame,center,hand(self.time*0.014,r*0.72),'/',[69,42,35]);
        Self::line(frame,center,hand(self.time*0.085,r*0.82),'|',[137,43,36]);
        Self::put(frame,cx as i32,cy as i32,'@',[229,174,102]);
    }

    fn draw_gears(&self, frame: &mut Frame) {
        let w=self.width as f32; let h=self.height as f32; let center_x=w*0.62;
        for (i,(offset,radius,speed)) in [(-0.105_f32,h*0.075,0.20_f32),(0.105,h*0.062,-0.16),(0.0,h*0.040,0.12)].into_iter().enumerate() {
            let cx=center_x+w*offset; let cy=h*(0.68+i as f32*0.016); let phase=self.time*speed+i as f32*0.7; let teeth=12+i*2;
            for tooth in 0..teeth {
                let a=phase+tooth as f32*std::f32::consts::TAU/teeth as f32;
                Self::line(frame,(cx+a.cos()*(radius-1.0)/self.cell_aspect,cy+a.sin()*(radius-1.0)),(cx+a.cos()*(radius+1.4)/self.cell_aspect,cy+a.sin()*(radius+1.4)),if tooth%2==0 {'/'} else {'\\'},[167,112,66]);
            }
            for y in 0..self.height {
                for x in 0..self.width {
                    let dx=(x as f32-cx)*self.cell_aspect; let dy=y as f32-cy; let d=(dx*dx+dy*dy).sqrt();
                    if (d-radius).abs()<0.85 { Self::put(frame,x as i32,y as i32,if (dy.atan2(dx)-phase).sin()>0.0 {'-'} else {'='},[194,139,79]); }
                    else if d<radius*0.32 { Self::put(frame,x as i32,y as i32,if d<radius*0.16 {'@'} else {'o'},[111,69,47]); }
                }
            }
        }
        let anchor=(center_x,h*0.755); let swing=(self.time*0.62).sin()*0.105*w; let bob=(anchor.0+swing,anchor.1+h*0.15);
        Self::line(frame,anchor,bob,'|',[174,123,71]);
        Self::put(frame,bob.0 as i32,bob.1 as i32,'O',[215,162,94]);
    }

    fn draw_dust(&self, frame: &mut Frame) {
        let w=self.width as f32; let h=self.height as f32;
        for i in 0..(self.width/2).max(12) {
            let seed=Self::hash(i as i32*19+7,31); let speed=0.45+(seed%1000) as f32/1000.0*1.1;
            let x=(seed as f32/u32::MAX as f32*w+self.time*speed*5.0).rem_euclid(w);
            let y=h*(0.56+(Self::hash(i as i32,71) as f32/u32::MAX as f32)*0.34)+(self.time*0.7+i as f32).sin()*1.3;
            Self::put(frame,x as i32,y as i32,if i%4==0 {':'} else {'.'},[156,112,74]);
        }
        for x in [w*0.17,w*0.84] {
            Self::line(frame,(x-6.0,h*0.91),(x+6.0,h*0.90),'/',[88,68,51]);
            Self::put(frame,x as i32,h as i32-3,'o',[147,102,65]);
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear(); let w=self.width as f32; let h=self.height as f32; let pulse=0.5+0.5*(self.time*0.22).sin();
        self.glows.push(Glow{x:w*0.62,y:h*0.385,radius:(h*0.23).max(5.0),color:[209,147,88],intensity:0.075+pulse*0.035});
        self.glows.push(Glow{x:w*0.20,y:h*0.43,radius:(w*0.14).max(6.0),color:[226,112,68],intensity:0.09});
        self.glows.push(Glow{x:w*0.62,y:h*0.70,radius:(w*0.10).max(4.0),color:[170,104,66],intensity:0.045});
    }
}

impl Default for LongHour { fn default() -> Self { Self::new(80,40) } }
impl Animation for LongHour {
    fn resize(&mut self,width:usize,height:usize){self.width=width.max(1);self.height=height.max(1);self.update_glows();}
    fn update(&mut self,delta:f32)->Frame{
        self.time+=delta.clamp(0.0,0.05);let mut frame=vec![vec![None;self.width];self.height];
        if self.width==0||self.height==0{return frame;}
        self.draw_sky(&mut frame);self.draw_desert(&mut frame);self.draw_tower(&mut frame);self.draw_clock(&mut frame);self.draw_gears(&mut frame);self.draw_dust(&mut frame);self.update_glows();frame
    }
    fn glows(&self)->&[Glow]{&self.glows}
}
