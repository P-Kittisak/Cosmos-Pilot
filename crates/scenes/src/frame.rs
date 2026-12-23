//! สิ่งที่ต้องวาดในหนึ่งเฟรม เป็นข้อมูลล้วน ไม่รู้จักเบราว์เซอร์หรือ WebGL

use crate::cloud::CloudKind;
use glam::{Mat4, Quat, Vec3, Vec4, vec3};
use std::f32::consts::TAU;

pub type Rgb = [f32; 3];
pub type Rgba = [f32; 4];

pub const WHITE: Rgb = [1.0, 0.97, 0.9];
pub const AMBER: Rgb = [1.0, 0.7, 0.33];
pub const CYAN: Rgb = [0.45, 0.85, 1.0];
pub const BLUE: Rgb = [0.35, 0.55, 1.0];
pub const RED: Rgb = [1.0, 0.36, 0.28];
pub const GREEN: Rgb = [0.45, 0.95, 0.6];
pub const VIOLET: Rgb = [0.72, 0.5, 1.0];
pub const GREY: Rgb = [0.6, 0.62, 0.68];

pub fn a(c: Rgb, alpha: f32) -> Rgba {
    [c[0], c[1], c[2], alpha]
}

pub fn mix(x: Rgb, y: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| x[i] + (y[i] - x[i]) * t)
}

/// สีของวัตถุดำที่อุณหภูมิ `k` เคลวิน (ค่าประมาณ เร่งความอิ่มสีให้แยกออก)
pub fn blackbody(k: f32) -> Rgb {
    const STOPS: [(f32, Rgb); 7] = [
        (1000.0, [1.0, 0.22, 0.05]),
        (3000.0, [1.0, 0.5, 0.22]),
        (4500.0, [1.0, 0.72, 0.42]),
        (6000.0, [1.0, 0.92, 0.75]),
        (8000.0, [0.9, 0.94, 1.0]),
        (12000.0, [0.68, 0.8, 1.0]),
        (30000.0, [0.5, 0.65, 1.0]),
    ];
    let k = k.clamp(STOPS[0].0, STOPS[6].0);
    let i = STOPS.iter().rposition(|s| s.0 <= k).unwrap_or(0).min(5);
    mix(STOPS[i].1, STOPS[i + 1].1, (k - STOPS[i].0) / (STOPS[i + 1].0 - STOPS[i].0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mat {
    /// รับแสง สีเดียว
    Flat(Rgb),
    /// เรืองแสงเอง สีเดียว
    Glow(Rgb),
    /// แผนที่พื้นผิวจริง `lon0` คือลองจิจูดตะวันออกที่ขอบซ้ายของภาพ
    Tex {
        name: &'static str,
        tint: Rgb,
        lon0: f32,
    },
    Earth,
    /// ชั้นเมฆโปร่ง ใช้ความสว่างของภาพเป็นความทึบ
    Clouds(&'static str),
    Rock(Rgb, Rgb),
    Ice(Rgb, Rgb),
    Gas(Rgb, Rgb),
    /// ผิวดาวฤกษ์ ค่าที่สองคือความหนาแน่นของจุดมืด
    Star(Rgb, f32),
    Lava(Rgb),
    /// เปลือกโปร่ง เห็นขอบชัดกว่ากลาง
    Ghost(Rgb, f32),
    /// แผนที่รังสีพื้นหลังไมโครเวฟจำลอง
    Cmb,
}

#[derive(Clone, Debug)]
pub struct Sphere {
    pub pos: Vec3,
    pub scale: Vec3,
    pub rot: Quat,
    pub mat: Mat,
    /// ความขรุขระของรูปทรง 0 คือทรงกลมเรียบ
    pub lumpy: f32,
    pub seed: f32,
    /// ผ่าออกหนึ่งในสี่เพื่อดูข้างใน
    pub cut: bool,
    /// สิ่งที่บังแสง (ตำแหน่ง, รัศมี)
    pub shade: Option<Vec4>,
    /// ขอบเงามืดและเงามัวตรงตำแหน่งนี้ (รัศมีใน, รัศมีนอก) ถ้าไม่ระบุใช้ค่าประมาณ
    pub umbra: Option<(f32, f32)>,
    /// สีของแสงที่เหลือในเงามืด (แสงแดงจากบรรยากาศโลกตอนจันทรุปราคา)
    pub dusk: Rgb,
    /// แสงเฉพาะของดาวดวงนี้ แทนแสงของฉาก
    pub lit_from: Option<Vec3>,
    /// วงแหวนที่ทอดเงา (รัศมีใน, นอก เทียบกับรัศมีดาว)
    pub ring: Option<(f32, f32)>,
    /// บรรยากาศ (สี, ความหนาเทียบกับรัศมี)
    pub air: Option<(Rgb, f32)>,
}

impl Sphere {
    pub fn rot(&mut self, q: Quat) -> &mut Self {
        self.rot = q;
        self
    }
    pub fn scale(&mut self, s: Vec3) -> &mut Self {
        self.scale *= s;
        self
    }
    pub fn lumpy(&mut self, amount: f32, seed: f32) -> &mut Self {
        self.lumpy = amount;
        self.seed = seed;
        self
    }
    pub fn cut(&mut self, on: bool) -> &mut Self {
        self.cut = on;
        self
    }
    pub fn shade(&mut self, pos: Vec3, r: f32) -> &mut Self {
        self.shade = Some(pos.extend(r));
        self
    }
    pub fn air(&mut self, c: Rgb, h: f32) -> &mut Self {
        self.air = Some((c, h));
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub pos: Vec3,
    pub size: f32,
    pub color: Rgba,
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub a: Vec3,
    pub b: Vec3,
    pub ca: Rgba,
    pub cb: Rgba,
    pub width: f32,
}

/// จุดยอดของผิว normal เป็นศูนย์หมายถึงไม่คิดแสงเงา
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub color: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RingKind {
    /// วงแหวนดาวเสาร์จากภาพจริง
    Saturn,
    /// วงแหวนบางหลายเส้น
    Thin(Rgb),
    /// จานร้อน สว่างด้านใน
    Hot(Rgb),
    /// แถบฝุ่นทึบ
    Dust(Rgb),
    /// พื้นที่เรียบโปร่ง
    Zone(Rgb),
}

#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub pos: Vec3,
    pub rot: Quat,
    pub inner: f32,
    pub outer: f32,
    pub kind: RingKind,
    pub alpha: f32,
    /// ดาวที่ทอดเงาลงบนวงแหวน
    pub planet_r: f32,
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub kind: CloudKind,
    pub model: Mat4,
    pub alpha: f32,
    /// เวลาที่ใช้หมุนแต่ละจุดตามคาบของมันเอง
    pub time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FogKind {
    /// เปลือกก๊าซรอบดาวที่กำลังตาย
    Planetary,
    /// เมฆก่อกำเนิดดาว
    Emission,
    /// เศษดาวหลังระเบิด ค่าคือความร้อน 1 ถึง 0
    Remnant(f32),
    /// จานฝุ่นแบน
    Disk,
    /// ก๊าซจากดาวนิวตรอนชนกัน ค่าคือความร้อน 1 ถึง 0
    Kilonova(f32),
}

/// ก๊าซเรืองแสงในทรงกลม คำนวณตามแนวสายตา บินทะลุได้
#[derive(Clone, Copy, Debug)]
pub struct Fog {
    pub pos: Vec3,
    pub rot: Quat,
    pub r: f32,
    pub kind: FogKind,
    pub power: f32,
}

#[derive(Clone, Debug)]
pub struct Anchor {
    pub name: String,
    pub pos: Vec3,
    /// ทิศที่จุดนี้หันออก ถ้ามี จุดจะซ่อนเมื่ออยู่ด้านหลัง
    pub normal: Option<Vec3>,
}

#[derive(Clone, Debug)]
pub struct Label {
    pub pos: Vec3,
    pub text: String,
    /// หัวข้อที่จะเปิดเมื่อคลิก
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Backdrop {
    Stars(f32),
    /// หลุมดำรัศมี 1 หน่วยที่จุดกำเนิด คำนวณเส้นทางแสงจริง
    Hole {
        disk: f32,
        beaming: bool,
        source: Option<Vec3>,
        mass: f32,
    },
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub light: Vec3,
    pub ambient: f32,
    pub backdrop: Backdrop,
    /// ระยะจากดวงอาทิตย์ (au) ถ้าให้เห็นดวงอาทิตย์จริงบนฟ้าในทิศ `light`
    pub sun_au: Option<f32>,
    pub spheres: Vec<Sphere>,
    pub dots: Vec<Dot>,
    pub lines: Vec<Line>,
    pub tris: Vec<Vertex>,
    pub rings: Vec<Ring>,
    pub clouds: Vec<Cloud>,
    pub fogs: Vec<Fog>,
    pub anchors: Vec<Anchor>,
    pub labels: Vec<Label>,
    pub readouts: Vec<(&'static str, String)>,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            light: vec3(60.0, 25.0, 45.0),
            ambient: 0.06,
            backdrop: Backdrop::Stars(1.0),
            sun_au: None,
            spheres: Vec::new(),
            dots: Vec::new(),
            lines: Vec::new(),
            tris: Vec::new(),
            rings: Vec::new(),
            clouds: Vec::new(),
            fogs: Vec::new(),
            anchors: Vec::new(),
            labels: Vec::new(),
            readouts: Vec::new(),
        }
    }
}

impl Frame {
    pub fn sphere(&mut self, pos: Vec3, r: f32, mat: Mat) -> &mut Sphere {
        self.spheres.push(Sphere {
            pos,
            scale: Vec3::splat(r),
            rot: Quat::IDENTITY,
            mat,
            lumpy: 0.0,
            seed: 0.0,
            cut: false,
            shade: None,
            umbra: None,
            dusk: [0.03; 3],
            lit_from: None,
            ring: None,
            air: None,
        });
        let last = self.spheres.len() - 1;
        &mut self.spheres[last]
    }

    /// ดาวฤกษ์พร้อมแสงฟุ้ง
    pub fn star(&mut self, pos: Vec3, r: f32, c: Rgb) -> &mut Sphere {
        self.glow(pos, r * 5.0, c, 0.55);
        self.sphere(pos, r, Mat::Star(c, 0.0))
    }

    pub fn dot(&mut self, pos: Vec3, size: f32, color: Rgba) {
        self.dots.push(Dot { pos, size, color });
    }

    pub fn glow(&mut self, pos: Vec3, size: f32, c: Rgb, power: f32) {
        self.dot(pos, size, a(c, power));
    }

    pub fn line(&mut self, from: Vec3, to: Vec3, c: Rgba, width: f32) {
        self.lines.push(Line { a: from, b: to, ca: c, cb: c, width });
    }

    pub fn path(&mut self, points: &[Vec3], c: Rgba, width: f32) {
        for w in points.windows(2) {
            self.line(w[0], w[1], c, width);
        }
    }

    /// เส้นทางที่จางลงไปทางต้นทาง
    pub fn trail(&mut self, points: &[Vec3], c: Rgb, width: f32) {
        let n = points.len().max(2) as f32 - 1.0;
        for (i, w) in points.windows(2).enumerate() {
            let (p, q) = (i as f32 / n, (i + 1) as f32 / n);
            self.lines.push(Line { a: w[0], b: w[1], ca: a(c, p * p), cb: a(c, q * q), width });
        }
    }

    pub fn circle(&mut self, center: Vec3, rot: Quat, r: f32, c: Rgba, width: f32) {
        let pts: Vec<Vec3> = (0..=96).map(|i| center + rot * (polar(r, i as f32 / 96.0 * TAU))).collect();
        self.path(&pts, c, width);
    }

    pub fn dashed(&mut self, from: Vec3, to: Vec3, c: Rgba, width: f32) {
        let n = 24;
        for i in (0..n).step_by(2) {
            self.line(from.lerp(to, i as f32 / n as f32), from.lerp(to, (i + 1) as f32 / n as f32), c, width);
        }
    }

    pub fn arrow(&mut self, from: Vec3, to: Vec3, c: Rgb, width: f32) {
        self.line(from, to, a(c, 0.9), width);
        let len = (to - from).length();
        if len > 1e-4 {
            let d = (to - from) / len;
            let h = (len * 0.3).min(0.35);
            self.cone(to - d * h, to, h * 0.35, 0.0, a(c, 1.0));
        }
    }

    pub fn tri(&mut self, p: [Vec3; 3], c: Rgba, lit: bool) {
        let n = if lit { (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero() } else { Vec3::ZERO };
        for q in p {
            self.tris.push(Vertex { pos: q, normal: n, color: c });
        }
    }

    pub fn quad(&mut self, p: [Vec3; 4], c: Rgba, lit: bool) {
        self.tri([p[0], p[1], p[2]], c, lit);
        self.tri([p[0], p[2], p[3]], c, lit);
    }

    /// ท่อหรือกรวยจาก `from` ไป `to`
    pub fn cone(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, c: Rgba) {
        self.cone_fade(from, to, r0, r1, c, c);
    }

    pub fn cone_fade(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, c0: Rgba, c1: Rgba) {
        let q = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y));
        const N: usize = 28;
        let v = |i: usize, end: bool| {
            let d = q * polar(1.0, i as f32 / N as f32 * TAU);
            if end {
                Vertex { pos: to + d * r1, normal: d, color: c1 }
            } else {
                Vertex { pos: from + d * r0, normal: d, color: c0 }
            }
        };
        for i in 0..N {
            self.tris.extend([v(i, false), v(i, true), v(i + 1, true), v(i, false), v(i + 1, true), v(i + 1, false)]);
        }
    }

    pub fn cuboid(&mut self, center: Vec3, half: Vec3, rot: Quat, c: Rgba) {
        for (n, u) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let w = n.cross(u);
            for s in [1.0, -1.0] {
                let at = |i: f32, j: f32| center + rot * ((n * s + u * i + w * j * s) * half);
                self.quad([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], c, true);
            }
        }
    }

    /// ผิวตาข่าย `f(u, v)` เมื่อ u, v อยู่ใน 0..1 วาดทั้งผิวโปร่งและเส้นตาราง
    pub fn surface(&mut self, n: usize, f: impl Fn(f32, f32) -> (Vec3, Rgba), line_alpha: f32) {
        let at: Vec<Vec<(Vec3, Rgba)>> =
            (0..=n).map(|i| (0..=n).map(|j| f(i as f32 / n as f32, j as f32 / n as f32)).collect()).collect();
        for i in 0..n {
            for j in 0..n {
                let q = [at[i][j], at[i + 1][j], at[i + 1][j + 1], at[i][j + 1]];
                for k in [0, 1, 2, 0, 2, 3] {
                    self.tris.push(Vertex { pos: q[k].0, normal: Vec3::ZERO, color: q[k].1 });
                }
            }
        }
        if line_alpha > 0.0 {
            let fade = |c: Rgba| [c[0], c[1], c[2], line_alpha];
            for i in 0..=n {
                for j in 0..n {
                    let (p, q) = (at[i][j], at[i][j + 1]);
                    self.lines.push(Line { a: p.0, b: q.0, ca: fade(p.1), cb: fade(q.1), width: 1.0 });
                    let (p, q) = (at[j][i], at[j + 1][i]);
                    self.lines.push(Line { a: p.0, b: q.0, ca: fade(p.1), cb: fade(q.1), width: 1.0 });
                }
            }
        }
    }

    pub fn ring(&mut self, pos: Vec3, rot: Quat, inner: f32, outer: f32, kind: RingKind, alpha: f32) -> &mut Ring {
        self.rings.push(Ring { pos, rot, inner, outer, kind, alpha, planet_r: 0.0 });
        let last = self.rings.len() - 1;
        &mut self.rings[last]
    }

    pub fn cloud(&mut self, kind: CloudKind, model: Mat4, alpha: f32, time: f32) {
        self.clouds.push(Cloud { kind, model, alpha, time });
    }

    pub fn fog(&mut self, pos: Vec3, rot: Quat, r: f32, kind: FogKind, power: f32) {
        self.fogs.push(Fog { pos, rot, r, kind, power });
    }

    pub fn anchor(&mut self, name: impl Into<String>, pos: Vec3) {
        self.anchors.push(Anchor { name: name.into(), pos, normal: None });
    }

    pub fn anchor_on(&mut self, name: impl Into<String>, pos: Vec3, normal: Vec3) {
        self.anchors.push(Anchor { name: name.into(), pos, normal: Some(normal) });
    }

    pub fn label(&mut self, pos: Vec3, text: impl Into<String>) {
        self.labels.push(Label { pos, text: text.into(), link: None });
    }

    pub fn link(&mut self, pos: Vec3, text: impl Into<String>, slug: &str) {
        self.labels.push(Label { pos, text: text.into(), link: Some(slug.into()) });
    }

    pub fn read(&mut self, label: &'static str, value: impl Into<String>) {
        self.readouts.push((label, value.into()));
    }

    /// จริงถ้าทุกตัวเลขวาดได้ ใช้ในเทสต์
    pub fn is_finite(&self) -> bool {
        self.light.is_finite()
            && self.spheres.iter().all(|s| s.pos.is_finite() && s.scale.is_finite() && s.rot.is_finite())
            && self
                .dots
                .iter()
                .all(|d| d.pos.is_finite() && d.size.is_finite() && d.color.iter().all(|c| c.is_finite()))
            && self.lines.iter().all(|l| l.a.is_finite() && l.b.is_finite())
            && self.tris.iter().all(|v| v.pos.is_finite() && v.normal.is_finite())
            && self.rings.iter().all(|r| r.pos.is_finite() && r.inner.is_finite() && r.outer.is_finite())
            && self.clouds.iter().all(|c| c.model.is_finite() && c.time.is_finite())
            && self.anchors.iter().all(|x| x.pos.is_finite())
            && self.labels.iter().all(|x| x.pos.is_finite())
    }
}

/// จุดบนวงกลมในระนาบ xz
pub fn polar(r: f32, angle: f32) -> Vec3 {
    vec3(r * angle.cos(), 0.0, -r * angle.sin())
}

/// ทิศจากศูนย์กลางดาวไปยังละติจูดและลองจิจูดตะวันออก (องศา)
pub fn lat_lon(lat: f32, lon: f32) -> Vec3 {
    let (lat, lon) = (lat.to_radians(), lon.to_radians());
    vec3(lat.cos() * lon.cos(), lat.sin(), -lat.cos() * lon.sin())
}

pub fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
