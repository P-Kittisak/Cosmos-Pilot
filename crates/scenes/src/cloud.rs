//! กลุ่มจุดจำนวนมาก (กาแล็กซี แถบดาวเคราะห์น้อย เนบิวลา) สร้างครั้งเดียวแล้วใช้ซ้ำ

use crate::frame::{Rgb, mix, polar};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub struct CloudPoint {
    pub pos: Vec3,
    pub size: f32,
    pub color: [f32; 4],
    /// ความเร็วเชิงมุมรอบแกน y (เรเดียนต่อหน่วยเวลา)
    pub spin: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Spiral,
    Elliptical,
    Lenticular,
    Irregular,
    /// แกนกลางกับวงแหวน แยกกันด้วยช่องว่าง
    Ring,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Galaxy {
    pub shape: Shape,
    pub arms: u32,
    /// มุมเปิดของแขน (องศา) ยิ่งน้อยยิ่งม้วนแน่น
    pub pitch: f32,
    /// ความยาวคาน 0 คือไม่มี
    pub bar: f32,
    pub bulge: f32,
    pub thick: f32,
    pub core: Rgb,
    pub disk: Rgb,
    /// สัดส่วนบริเวณก่อตัวดาวสีชมพู
    pub hii: f32,
    pub count: u32,
    pub seed: u32,
}

impl Galaxy {
    pub const SPIRAL: Self = Self {
        shape: Shape::Spiral,
        arms: 2,
        pitch: 16.0,
        bar: 0.0,
        bulge: 0.18,
        thick: 0.03,
        core: [1.0, 0.82, 0.55],
        disk: [0.6, 0.75, 1.0],
        hii: 0.05,
        count: 42000,
        seed: 1,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CloudKind {
    Galaxy(Galaxy),
    /// แถบวัตถุโคจรรอบจุดกำเนิดตามกฎเคปเลอร์ `gaps` คือช่องว่างเคิร์กวูด
    Belt {
        inner: f32,
        outer: f32,
        thick: f32,
        color: Rgb,
        count: u32,
        gaps: bool,
        seed: u32,
    },
    /// กลุ่มนำและตามที่ 60 องศา
    Trojans {
        r: f32,
        color: Rgb,
    },
    Shell {
        inner: f32,
        outer: f32,
        color: Rgb,
        count: u32,
        size: f32,
        seed: u32,
    },
    /// กลุ่มก๊าซเป็นริ้ว
    Nebula {
        a: Rgb,
        b: Rgb,
        count: u32,
        seed: u32,
    },
    Web,
    /// ดาวในทรงกลม
    Field {
        r: f32,
        count: u32,
        seed: u32,
    },
}

impl CloudKind {
    /// ชื่อสำหรับเก็บผลที่สร้างแล้ว
    pub fn key(&self) -> String {
        format!("{self:?}")
    }

    pub fn generate(&self) -> Vec<CloudPoint> {
        match *self {
            Self::Galaxy(g) => galaxy(&g),
            Self::Belt { inner, outer, thick, color, count, gaps, seed } => {
                let mut r = Rng::new(seed);
                let mut out = Vec::with_capacity(count as usize);
                while out.len() < count as usize {
                    let d = (r.f() * (outer * outer - inner * inner) + inner * inner).sqrt();
                    // ตำแหน่งการสั่นพ้องกับดาวพฤหัสบดี 4:1, 3:1, 5:2, 7:3, 2:1 ในแถบที่ยืดจาก 2.06 ถึง 3.27 au
                    let au = 2.06 + (d - inner) / (outer - inner) * 1.21;
                    if gaps && [2.06, 2.5, 2.82, 2.95, 3.27].iter().any(|g| (au - g).abs() < 0.028) {
                        continue;
                    }
                    let v = r.f();
                    out.push(CloudPoint {
                        pos: polar(d, r.f() * TAU) + Vec3::Y * r.gauss() * thick,
                        size: 0.02 + 0.03 * v * v * v,
                        color: [color[0], color[1], color[2], 0.35 + 0.5 * v],
                        spin: d.powf(-1.5),
                    });
                }
                out
            }
            Self::Trojans { r: d, color } => {
                let mut r = Rng::new(9);
                (0..1400)
                    .map(|i| {
                        let side = if i % 5 < 3 { PI / 3.0 } else { -PI / 3.0 };
                        CloudPoint {
                            pos: polar(d * (1.0 + 0.025 * r.gauss()), side + 0.17 * r.gauss())
                                + Vec3::Y * r.gauss() * d * 0.03,
                            size: 0.035,
                            color: [color[0], color[1], color[2], 0.6],
                            spin: 0.0,
                        }
                    })
                    .collect()
            }
            Self::Shell { inner, outer, color, count, size, seed } => {
                let mut r = Rng::new(seed);
                (0..count)
                    .map(|_| CloudPoint {
                        pos: r.dir() * (inner + (outer - inner) * r.f()),
                        size: size * (0.5 + r.f()),
                        color: [color[0], color[1], color[2], 0.25 + 0.5 * r.f()],
                        spin: 0.0,
                    })
                    .collect()
            }
            Self::Nebula { a, b, count, seed } => {
                let mut r = Rng::new(seed);
                let hubs: Vec<(Vec3, Vec3)> = (0..14).map(|_| (r.dir() * r.f() * 0.75, r.dir() * 0.45)).collect();
                (0..count)
                    .map(|_| {
                        let (h, d) = hubs[(r.f() * 13.99) as usize];
                        let p = h + d * r.gauss() * 0.6 + r.dir() * r.gauss().abs() * 0.13;
                        let c = mix(a, b, p.length() * 0.9 + 0.2 * r.gauss());
                        CloudPoint { pos: p, size: 0.02 + 0.09 * r.f(), color: [c[0], c[1], c[2], 0.10], spin: 0.0 }
                    })
                    .collect()
            }
            Self::Web => web(),
            Self::Field { r: radius, count, seed } => {
                let mut r = Rng::new(seed);
                (0..count)
                    .map(|_| {
                        let t = r.f();
                        let c = mix([1.0, 0.75, 0.5], [0.65, 0.78, 1.0], t);
                        CloudPoint {
                            pos: r.dir() * radius * r.f().cbrt(),
                            size: 0.03 + 0.03 * r.f(),
                            color: [c[0], c[1], c[2], 0.8],
                            spin: 0.0,
                        }
                    })
                    .collect()
            }
        }
    }
}

/// กาแล็กซีรัศมีราว 1 หน่วยในระนาบ xz
fn galaxy(g: &Galaxy) -> Vec<CloudPoint> {
    let mut r = Rng::new(g.seed);
    let mut out = Vec::with_capacity(g.count as usize);
    let n = g.count as f32;
    let mut put = |pos: Vec3, size: f32, c: Rgb, alpha: f32| {
        out.push(CloudPoint { pos, size, color: [c[0], c[1], c[2], alpha], spin: 0.0 });
    };
    let old = g.core;
    match g.shape {
        Shape::Elliptical => {
            for _ in 0..g.count {
                // ความหนาแน่นสูงกลาง จางออกเรื่อยๆ ใกล้เคียงโปรไฟล์ของ de Vaucouleurs
                let d = 0.02 + 0.98 * r.f().powf(2.6);
                let p = r.dir() * d * vec3(1.0, 1.0 - g.thick, 1.0 - g.thick * 0.5);
                put(p, 0.007 + 0.012 * r.f(), mix(old, [1.0, 0.62, 0.4], d + 0.1 * r.gauss()), 0.32);
            }
            for _ in 0..260 {
                put(r.dir() * (0.25 + 0.9 * r.f()), 0.02, [1.0, 0.9, 0.75], 0.55);
            }
        }
        Shape::Irregular => {
            let hubs: Vec<(Vec3, f32)> = (0..11)
                .map(|_| (vec3(r.gauss() * 0.42, r.gauss() * 0.06, r.gauss() * 0.26), 0.08 + 0.16 * r.f()))
                .collect();
            for i in 0..g.count {
                let (h, s) = hubs[(r.f() * 10.99) as usize];
                let spread = if i % 3 == 0 { 0.36 } else { s };
                let p = h * if i % 3 == 0 { 0.5 } else { 1.0 }
                    + vec3(r.gauss() * spread, r.gauss() * spread * g.thick * 4.0, r.gauss() * spread * 0.7);
                let pink = i % 3 != 0 && r.f() < g.hii;
                let c = if pink { [1.0, 0.35, 0.5] } else { mix(g.disk, old, 0.5 + 0.4 * r.gauss()) };
                put(p, 0.006 + 0.014 * r.f(), c, if pink { 0.4 } else { 0.28 });
            }
        }
        Shape::Ring => {
            for i in 0..g.count {
                if (i as f32) < n * 0.4 {
                    let d = 0.3 * r.f().powf(1.8);
                    put(r.dir() * d * vec3(1.0, 0.8, 1.0), 0.008 + 0.01 * r.f(), old, 0.35);
                } else {
                    let w = r.f() * TAU;
                    let d = 0.82 + 0.075 * r.gauss() + 0.03 * (3.0 * w).sin();
                    let pink = r.f() < g.hii;
                    let c = if pink { [1.0, 0.4, 0.55] } else { mix(g.disk, [0.8, 0.9, 1.0], r.f()) };
                    put(polar(d, w) + Vec3::Y * r.gauss() * g.thick, 0.007 + 0.014 * r.f(), c, 0.42);
                }
            }
        }
        Shape::Spiral | Shape::Lenticular => {
            let bulge_n = n * (0.12 + g.bulge * 0.9).min(0.6);
            let bar_n = if g.bar > 0.0 { n * 0.14 } else { 0.0 };
            let smooth_n = if g.shape == Shape::Lenticular { n } else { n * 0.24 };
            for i in 0..g.count {
                let i = i as f32;
                if i < bulge_n {
                    let d = g.bulge * 1.5 * r.f().powf(1.9);
                    put(r.dir() * d * vec3(1.0, 0.72, 1.0), 0.007 + 0.01 * r.f(), old, 0.34);
                } else if i < bulge_n + bar_n {
                    let x = (r.f() * 2.0 - 1.0) * g.bar;
                    let p = vec3(x, r.gauss() * g.thick, r.gauss() * g.bar * 0.13);
                    put(p, 0.007 + 0.011 * r.f(), mix(old, [1.0, 0.7, 0.45], r.f() * 0.5), 0.34);
                } else if i < bulge_n + bar_n + smooth_n {
                    let d = (-(1.0 - r.f() * 0.97).ln() * 0.29).min(1.15);
                    let c = mix(old, g.disk, d * 0.9);
                    put(polar(d, r.f() * TAU) + Vec3::Y * r.gauss() * g.thick, 0.006 + 0.01 * r.f(), c, 0.2);
                } else {
                    let start = if g.bar > 0.0 { g.bar * 0.95 } else { 0.07 + g.bulge * 0.4 };
                    let d = start + (1.08 - start) * r.f().powf(1.15);
                    let arm = (r.f() * g.arms as f32).floor();
                    // แขนก้นหอยแบบลอการิทึม
                    let w = (d / start).ln() / g.pitch.to_radians().tan() + arm / g.arms as f32 * TAU;
                    let off = r.gauss() * (0.018 + 0.05 * d);
                    let p = polar(d + off, -w + r.gauss() * 0.05) + Vec3::Y * r.gauss() * g.thick * 0.7;
                    let young = r.f();
                    if young < g.hii {
                        put(p, 0.012 + 0.018 * r.f(), [1.0, 0.33, 0.48], 0.5);
                    } else if young > 0.985 {
                        put(p, 0.022 + 0.014 * r.f(), [0.8, 0.9, 1.0], 0.75);
                    } else {
                        put(p, 0.006 + 0.012 * r.f(), mix(old, g.disk, 0.35 + d * 0.8), 0.34 * (1.25 - d * 0.7));
                    }
                }
            }
        }
    }
    out
}

/// ใยเอกภพ: จุดเชื่อมกันด้วยเส้นใย มีช่องว่างระหว่างกลาง ในทรงกลมรัศมี 1
pub fn web_nodes() -> Vec<Vec3> {
    let mut r = Rng::new(77);
    let mut nodes: Vec<Vec3> = vec![Vec3::ZERO];
    while nodes.len() < 90 {
        let p = r.dir() * r.f().cbrt();
        if nodes.iter().all(|q| q.distance(p) > 0.21) {
            nodes.push(p);
        }
    }
    nodes
}

fn web() -> Vec<CloudPoint> {
    let nodes = web_nodes();
    let mut r = Rng::new(5);
    let mut out = Vec::new();
    for (i, &p) in nodes.iter().enumerate() {
        let mut near: Vec<(f32, usize)> =
            nodes.iter().enumerate().filter(|(j, _)| *j != i).map(|(j, q)| (p.distance(*q), j)).collect();
        near.sort_by(|x, y| x.0.total_cmp(&y.0));
        for &(d, j) in near.iter().take(3) {
            let bend = r.dir() * d * 0.16;
            for _ in 0..170 {
                let t = r.f();
                let q = p.lerp(nodes[j], t) + bend * (PI * t).sin() + r.dir() * r.gauss() * 0.012;
                let c = mix([1.0, 0.72, 0.42], [0.42, 0.45, 1.0], (PI * t).sin());
                out.push(CloudPoint {
                    pos: q,
                    size: 0.008 + 0.012 * r.f(),
                    color: [c[0], c[1], c[2], 0.35],
                    spin: 0.0,
                });
            }
        }
        for _ in 0..90 {
            let q = p + r.dir() * r.gauss().abs() * 0.028;
            out.push(CloudPoint { pos: q, size: 0.012, color: [1.0, 0.85, 0.62, 0.5], spin: 0.0 });
        }
    }
    out
}

/// ตัวสุ่มที่ให้ผลเดิมทุกครั้งเมื่อ seed เท่ากัน
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(u64::from(seed).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    /// 0 ถึงน้อยกว่า 1
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
    pub fn gauss(&mut self) -> f32 {
        (-2.0 * (1.0 - self.f()).ln()).sqrt() * (TAU * self.f()).cos()
    }
    pub fn dir(&mut self) -> Vec3 {
        let y = self.f() * 2.0 - 1.0;
        polar((1.0 - y * y).max(0.0).sqrt(), self.f() * TAU) + Vec3::Y * y
    }
}
