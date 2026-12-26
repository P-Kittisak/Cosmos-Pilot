//! ยานของผู้เล่น: ทรงเรือ ชนิดผิว และไอเครื่องยนต์ สีทั้งหมดมาจากสกิน จึงเปลี่ยนสกินได้โดยไม่ต้องสร้างรูปทรงใหม่
//!
//! หัวยานชี้ -z หน่วยเป็นเมตร ยาวราว 45 เมตร

use crate::cloud::Rng;
use crate::frame::{Frame, Rgb, WHITE, mix};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// ชนิดผิว ลำดับตรงกับ shader
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skinned {
    Paint,
    Dark,
    Accent,
    Metal,
    Glass,
    /// ไฟเส้นและหน้าต่าง
    Light,
    /// ปากเครื่องยนต์
    Core,
}
use Skinned::*;

/// ลายบนสีหลัก ลำดับตรงกับ shader
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    Plain,
    /// แถบเมฆปั่นป่วน
    Storm,
    /// ริ้ววงแหวน
    Rings,
    /// ไล่สีเป็นกลุ่มก๊าซ
    Nebula,
    /// แสงวิ่งตามรอยต่อแผ่นเกราะ
    Seams,
    /// จุดดาวกับแถบทางช้างเผือก
    Stars,
    /// สีเหลือบตามมุมมอง
    Film,
    /// หัวยานไหม้เกรียมจากความร้อน
    Scorched,
}

/// สีและผิวของสกินหนึ่งแบบ
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub paint: Rgb,
    pub dark: Rgb,
    pub accent: Rgb,
    /// สีที่สองของลาย
    pub alt: Rgb,
    /// ไฟเส้น
    pub light: Rgb,
    pub engine: Rgb,
    /// ความเป็นโลหะของสีหลัก 0–1
    pub metal: f32,
    pub pattern: Pattern,
}

/// รูปทรงที่ไม่เปลี่ยนระหว่างเล่น ส่งเข้าการ์ดจอครั้งเดียว
#[derive(Clone, Debug, Default)]
pub struct Hull {
    /// ตำแหน่ง 3 แนวตั้งฉาก 3 ความสว่าง 1 ชนิดผิว 1
    pub data: Vec<f32>,
}

/// ปากเครื่องยนต์ (ตำแหน่ง, รัศมี)
pub const NOZZLES: [(Vec3, f32); 4] = [
    (vec3(-6.6, 0.1, 17.6), 1.35),
    (vec3(6.6, 0.1, 17.6), 1.35),
    (vec3(-1.45, 0.25, 17.0), 0.95),
    (vec3(1.45, 0.25, 17.0), 0.95),
];

impl Hull {
    pub(crate) fn put(&mut self, p: Vec3, n: Vec3, tone: f32, m: Skinned) {
        self.data.extend([p.x, p.y, p.z, n.x, n.y, n.z, tone, m as u8 as f32]);
    }

    pub(crate) fn quad_with(&mut self, p: [Vec3; 4], n: [Vec3; 4], tone: f32, m: Skinned) {
        for k in [0, 1, 2, 0, 2, 3] {
            self.put(p[k], n[k], tone, m);
        }
    }

    pub(crate) fn quad(&mut self, p: [Vec3; 4], tone: f32, m: Skinned) {
        self.quad_with(p, [(p[2] - p[0]).cross(p[3] - p[1]).normalize_or(Vec3::Y); 4], tone, m);
    }

    /// กล่องที่ปลายบนสอบเข้า
    pub(crate) fn block(&mut self, c: Vec3, half: Vec3, taper: f32, tone: f32, m: Skinned) {
        let at = |x: f32, y: f32, z: f32| {
            let k = if y > 0.0 { taper } else { 1.0 };
            c + vec3(x * half.x * k, y * half.y, z * half.z * k)
        };
        self.quad([at(-1., 1., -1.), at(1., 1., -1.), at(1., 1., 1.), at(-1., 1., 1.)], tone, m);
        let rim = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
        for i in 0..4 {
            let ((a, b), (c, d)) = (rim[i], rim[(i + 1) % 4]);
            self.quad([at(a, -1., b), at(c, -1., d), at(c, 1., d), at(a, 1., b)], tone * 0.9, m);
        }
    }

    /// ผิวหมุนรอบแกน z ที่เงาเรียบ จากโพรไฟล์ (z, รัศมี)
    pub(crate) fn turned(&mut self, at: Vec3, profile: &[(f32, f32)], sides: usize, tone: f32, m: Skinned) {
        for w in profile.windows(2) {
            let ((z0, r0), (z1, r1)) = (w[0], w[1]);
            let lean = vec3(z1 - z0, r0 - r1, 0.0).normalize_or(Vec3::X);
            let dir = |k: usize| {
                let a = k as f32 / sides as f32 * TAU;
                vec3(a.cos(), a.sin(), 0.0)
            };
            for i in 0..sides {
                let (d, e) = (dir(i), dir(i + 1));
                let out = |d: Vec3| d * lean.x + Vec3::Z * lean.y;
                let z = |z: f32| Vec3::Z * z;
                self.quad_with(
                    [at + d * r0 + z(z0), at + e * r0 + z(z0), at + e * r1 + z(z1), at + d * r1 + z(z1)],
                    [out(d), out(e), out(e), out(d)],
                    tone,
                    m,
                );
            }
        }
    }

    /// ปีกหรือครีบ จากโคนไปปลาย (ชายหน้า, ชายหลัง) หนาที่โคน `thick`
    fn wing(&mut self, root: [Vec3; 2], tip: [Vec3; 2], thick: [f32; 2], m: [Skinned; 3]) {
        const SPAN: [f32; 5] = [0.0, 0.34, 0.68, 0.86, 1.0];
        let at = |u: f32, k: usize, s: f32| foil(root, tip, thick, u, CUT[k].0, s);
        for (j, u) in SPAN.windows(2).enumerate() {
            for k in 0..4 {
                for s in [1.0, -1.0] {
                    let kind = if j == 3 {
                        m[2]
                    } else if k == 0 {
                        m[1]
                    } else {
                        m[0]
                    };
                    let tone = if s > 0.0 { 1.0 } else { 0.8 };
                    self.quad([at(u[0], k, s), at(u[1], k, s), at(u[1], k + 1, s), at(u[0], k + 1, s)], tone, kind);
                }
            }
            self.quad([at(u[0], 4, 1.0), at(u[1], 4, 1.0), at(u[1], 4, -1.0), at(u[0], 4, -1.0)], 0.7, Dark);
        }
        self.quad([at(1.0, 1, 1.0), at(1.0, 3, 1.0), at(1.0, 3, -1.0), at(1.0, 1, -1.0)], 0.8, m[2]);
    }
}

/// หน้าตัดปีก (ตำแหน่งตามคอร์ด, ความหนา)
const CUT: [(f32, f32); 5] = [(0.0, 0.0), (0.14, 0.62), (0.42, 1.0), (0.8, 0.6), (1.0, 0.16)];

/// จุดบนผิวปีกที่ `u` จากโคนไปปลาย และ `c` จากชายหน้าไปชายหลัง `side` เลือกผิวบนหรือล่าง
pub(crate) fn foil(root: [Vec3; 2], tip: [Vec3; 2], thick: [f32; 2], u: f32, c: f32, side: f32) -> Vec3 {
    let span = (tip[0] + tip[1] - root[0] - root[1]).normalize_or(Vec3::X);
    let up = span.cross(root[1] - root[0]).normalize_or(Vec3::Y);
    let k = CUT.iter().rposition(|p| p.0 <= c).unwrap_or(0).min(CUT.len() - 2);
    let ((c0, h0), (c1, h1)) = (CUT[k], CUT[k + 1]);
    let h = h0 + (h1 - h0) * ((c - c0) / (c1 - c0)).clamp(0.0, 1.0);
    let (a, b) = (root[0].lerp(tip[0], u), root[1].lerp(tip[1], u));
    a.lerp(b, c) + up * (side * h * 0.5 * (thick[0] + (thick[1] - thick[0]) * u))
}

/// ค่าระหว่างจุดของเส้นโค้งที่ผ่านทุกจุด
pub(crate) fn spline(rows: &[[f32; 4]], z: f32) -> [f32; 3] {
    let i = rows.iter().rposition(|r| r[0] <= z).unwrap_or(0).min(rows.len() - 2);
    let row = |k: isize| rows[(i as isize + k).clamp(0, rows.len() as isize - 1) as usize];
    let (p, a, b, q) = (row(-1), row(0), row(1), row(2));
    let t = ((z - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    [1, 2, 3].map(|c| {
        let slope = |x: [f32; 4], y: [f32; 4]| if y[0] > x[0] { (y[c] - x[c]) / (y[0] - x[0]) } else { 0.0 };
        let (m0, m1, h) = (slope(p, b), slope(a, q), b[0] - a[0]);
        let (t2, t3) = (t * t, t * t * t);
        (2. * t3 - 3. * t2 + 1.) * a[c] + (t3 - 2. * t2 + t) * h * m0 + (3. * t2 - 2. * t3) * b[c] + (t3 - t2) * h * m1
    })
}

/// z, ครึ่งกว้าง, สูงบน, ลึกล่าง
pub(crate) const BODY: [[f32; 4]; 9] = [
    [-27.0, 0.12, 0.10, 0.08],
    [-24.0, 0.85, 0.48, 0.34],
    [-19.0, 1.75, 1.02, 0.72],
    [-13.0, 2.45, 1.62, 1.05],
    [-6.0, 2.95, 2.10, 1.40],
    [2.0, 3.35, 2.30, 1.70],
    [9.0, 3.45, 2.20, 1.80],
    [13.5, 3.10, 1.90, 1.65],
    [15.6, 2.60, 1.50, 1.35],
];

/// รอบหน้าตัดลำตัว สิบจุด สันคมด้านข้าง
pub(crate) fn section(z: f32, grow: f32) -> [Vec3; 10] {
    let [w, t, b] = spline(&BODY, z);
    let (w, t, b) = (w + grow, t + grow, b + grow);
    let half = [(0.26 * w, t), (0.70 * w, 0.60 * t), (w, 0.02), (0.76 * w, -0.62 * b), (0.30 * w, -b)];
    std::array::from_fn(|i| {
        let (x, y) = if i < 5 { half[i] } else { half[9 - i] };
        vec3(if i < 5 { x } else { -x }, y, z)
    })
}

fn body(h: &mut Hull) {
    const N: usize = 72;
    let z = |i: usize| -27.0 + 42.6 * i as f32 / N as f32;
    let rows: Vec<[Vec3; 10]> = (0..=N).map(|i| section(z(i), 0.0)).collect();
    // แนวตั้งฉากเรียบไปตามความยาว แต่คมตรงสันข้าง
    let face = |i: usize, j: usize| {
        let (a, b) = (&rows[i], &rows[i + 1]);
        let k = (j + 1) % 10;
        (b[k] - a[j]).cross(b[j] - a[k]).normalize_or(Vec3::Y)
    };
    let soft = |i: usize, j: usize| (face(i.max(1) - 1, j) + face(i.min(N - 1), j)).normalize_or(Vec3::Y);
    for i in 0..N {
        let mid = (z(i) + z(i + 1)) * 0.5;
        for j in 0..10 {
            let k = (j + 1) % 10;
            let (a, b) = (&rows[i], &rows[i + 1]);
            let belly = (3..=5).contains(&j) || j == 2 || j == 6;
            let kind = match j {
                // แถบสีบนหลังและคาดรอบตัว
                9 if (-23.5..-17.6).contains(&mid) => Accent,
                0 | 8 if (-5.2..-3.4).contains(&mid) || (-2.7..-2.1).contains(&mid) => Accent,
                _ if (12.4..13.0).contains(&mid) => Dark,
                _ if belly => Dark,
                _ => Paint,
            };
            let tone = if belly { 1.15 } else { 1.0 };
            let (n, m) = (soft(i, j), soft(i + 1, j));
            h.quad_with([a[j], a[k], b[k], b[j]], [n, n, m, m], tone, kind);
        }
    }
    let back = rows[N];
    for j in 1..9 {
        h.quad([back[0], back[j], back[j + 1], back[0]], 0.7, Dark);
    }
    // ไฟเส้นตามสันข้าง เว้นช่วงให้เป็นขีด
    for s in [0, 1] {
        for i in 10..62 {
            if i % 13 > 9 {
                continue;
            }
            let p = |i: usize| {
                let r = section(z(i), 0.035);
                if s == 0 { r[2] } else { r[7] }
            };
            let y = Vec3::Y * 0.055;
            h.quad([p(i) - y, p(i + 1) - y, p(i + 1) + y, p(i) + y], 1.0, Light);
        }
    }
}

/// ฝาครอบห้องนักบินกับกรอบ
fn canopy(h: &mut Hull) {
    const N: usize = 22;
    const M: usize = 14;
    let at = |i: usize, j: usize, lift: f32| {
        let t = i as f32 / N as f32;
        let z = -20.6 + 10.8 * t;
        let [w, top, _] = spline(&BODY, z);
        // หน้าลาดยาว ท้ายตัดสั้น
        let rise = (t * 1.35).min(1.0).powf(0.75) * (1.0 - ((t - 0.62).max(0.0) / 0.38).powi(2)).max(0.0);
        let a = (j as f32 / M as f32) * PI;
        let half = w * 0.50 * (0.30 + 0.70 * rise.sqrt()) + lift;
        vec3(a.cos() * half, top * 0.72 + a.sin() * (rise * 1.05 + 0.26 * top + lift), z)
    };
    for i in 0..N {
        for j in 0..M {
            let frame = matches!(i, 7 | 14) || matches!(j, 0 | 13);
            let p = |a: usize, b: usize| at(i + a, j + b, if frame { 0.03 } else { 0.0 });
            let n = |a: usize, b: usize| {
                let (i, j) = (i + a, j + b);
                let u = at((i + 1).min(N), j, 0.0) - at(i.max(1) - 1, j, 0.0);
                let v = at(i, (j + 1).min(M), 0.0) - at(i, j.max(1) - 1, 0.0);
                v.cross(u).normalize_or(Vec3::Y)
            };
            let kind = if frame { Dark } else { Glass };
            h.quad_with([p(0, 0), p(0, 1), p(1, 1), p(1, 0)], [n(0, 0), n(0, 1), n(1, 1), n(1, 0)], 1.0, kind);
        }
    }
}

/// สันหลังกับครีบระบายความร้อน
fn spine(h: &mut Hull) {
    let row = |z: f32, w: f32, up: f32| {
        let top = spline(&BODY, z)[1];
        [vec3(w * 1.5, top * 0.86, z), vec3(w, top + up, z), vec3(-w, top + up, z), vec3(-w * 1.5, top * 0.86, z)]
    };
    let rows = [
        (row(-10.2, 0.55, 0.02), Paint),
        (row(-7.6, 0.85, 0.75), Paint),
        (row(-1.0, 1.0, 1.05), Dark),
        (row(5.6, 1.0, 1.05), Paint),
        (row(11.0, 0.8, 0.7), Dark),
        (row(14.2, 0.55, 0.2), Dark),
    ];
    for w in rows.windows(2) {
        let ((a, kind), (b, _)) = (w[0], w[1]);
        for j in 0..3 {
            h.quad([a[j], a[j + 1], b[j + 1], b[j]], if j == 1 { 1.05 } else { 0.92 }, kind);
        }
    }
    let end = rows[5].0;
    h.quad([end[0], end[1], end[2], end[3]], 0.7, Dark);
    for k in 0..9 {
        let z = -0.5 + k as f32 * 0.66;
        let top = spline(&BODY, z)[1] + 1.05;
        h.block(vec3(0.0, top + 0.08, z), vec3(0.82, 0.10, 0.16), 0.9, 1.0, Metal);
        if k % 4 == 1 {
            h.block(vec3(0.0, top + 0.02, z + 0.33), vec3(0.7, 0.05, 0.10), 1.0, 1.0, Light);
        }
    }
}

/// ห้องเครื่องข้างปีก `s` คือซ้ายหรือขวา
fn nacelle(h: &mut Hull, s: f32) {
    let at = vec3(s * 6.6, 0.1, 0.0);
    // ช่องรับด้านหน้า
    h.turned(at, &[(-3.4, 0.35), (-1.9, 0.95), (-1.6, 1.0)], 28, 0.8, Dark);
    h.turned(at, &[(-4.6, 0.0), (-3.4, 0.35)], 20, 1.0, Metal);
    h.turned(at, &[(-1.75, 1.02), (-1.65, 1.12), (-1.55, 1.02)], 28, 1.0, Light);
    h.turned(at, &[(-1.2, 1.0), (-2.6, 1.42), (-2.35, 1.66), (0.2, 1.88), (3.4, 1.96)], 36, 1.0, Paint);
    h.turned(at, &[(3.4, 1.96), (3.45, 1.78), (4.2, 1.78), (4.25, 1.96)], 36, 0.8, Metal);
    h.turned(at, &[(4.25, 1.96), (8.8, 1.98)], 36, 1.0, Paint);
    h.turned(at, &[(8.8, 1.98), (9.7, 1.98)], 36, 1.0, Accent);
    h.turned(at, &[(9.7, 1.98), (9.75, 1.8), (10.1, 1.8), (10.15, 1.97), (13.4, 1.82)], 36, 1.0, Dark);
    h.turned(at, &[(13.4, 1.82), (13.45, 1.62), (14.6, 1.58)], 36, 0.9, Metal);
    // เกราะครอบบนเป็นเหลี่ยม
    let plate = |z: f32, w: f32, y: f32| {
        [
            at + vec3(-w * 1.35, y * 0.72, z),
            at + vec3(-w * 0.7, y, z),
            at + vec3(w * 0.7, y, z),
            at + vec3(w * 1.35, y * 0.72, z),
        ]
    };
    let rows = [plate(-2.9, 0.75, 1.35), plate(-0.8, 1.2, 2.15), plate(7.6, 1.25, 2.3), plate(12.6, 0.8, 1.9)];
    for w in rows.windows(2) {
        for j in 0..3 {
            h.quad([w[0][j], w[0][j + 1], w[1][j + 1], w[1][j]], if j == 1 { 1.04 } else { 0.94 }, Paint);
        }
    }
    for z in [1.0, 2.0, 3.0] {
        h.block(at + vec3(0.0, 2.24, z), vec3(0.55, 0.07, 0.16), 0.9, 1.0, Dark);
    }
    // ไฟเส้นข้างเรือนเครื่อง
    let y = at + vec3(s * 1.99, 0.0, 0.0);
    h.quad(
        [y + vec3(0.0, -0.07, 4.6), y + vec3(0.0, -0.07, 8.4), y + vec3(0.0, 0.07, 8.4), y + vec3(0.0, 0.07, 4.6)],
        1.0,
        Light,
    );
}

/// ปากเครื่องยนต์: กลีบโลหะซ้อนกับแกนเรืองแสง
fn nozzle(h: &mut Hull, at: Vec3, r: f32) {
    let p = |z: f32, k: f32| (z * r, k * r);
    h.turned(at, &[p(-2.9, 1.08), p(-2.0, 1.22)], 28, 0.8, Dark);
    const N: usize = 18;
    for i in 0..N {
        let dir = |u: f32| {
            let a = (i as f32 + u) / N as f32 * TAU;
            vec3(a.cos(), a.sin(), 0.0) * r
        };
        let (a, b) = (dir(0.06), dir(0.94));
        let z = |v: f32| at + Vec3::Z * v * r;
        let tone = if i % 2 == 0 { 1.0 } else { 0.82 };
        h.quad([z(-2.2) + a * 1.26, z(-2.2) + b * 1.26, z(-0.9) + b * 1.2, z(-0.9) + a * 1.2], tone, Metal);
        h.quad([z(-0.9) + a * 1.2, z(-0.9) + b * 1.2, z(0.25) + b * 1.0, z(0.25) + a * 1.0], tone * 0.85, Dark);
    }
    h.turned(at, &[p(0.2, 0.98), p(-1.1, 0.84)], 28, 0.6, Dark);
    h.turned(at, &[p(-0.25, 0.90), p(-0.35, 0.93), p(-0.45, 0.88)], 28, 0.35, Core);
    // แกนกลางสว่างกว่าขอบ
    let c = at - Vec3::Z * 1.05 * r;
    for ring in [(0.0, 0.42, 1.0, 0.9), (0.42, 0.86, 0.9, 0.3)] {
        for i in 0..28 {
            let d = |i: usize| {
                let a = i as f32 / 28.0 * TAU;
                vec3(a.cos(), a.sin(), 0.0) * r
            };
            let v = [
                (d(i) * ring.0, ring.2),
                (d(i + 1) * ring.0, ring.2),
                (d(i + 1) * ring.1, ring.3),
                (d(i) * ring.1, ring.3),
            ];
            for k in [0, 1, 2, 0, 2, 3] {
                h.put(c + v[k].0, Vec3::Z, v[k].1, Core);
            }
        }
    }
}

pub fn hull() -> Hull {
    let mut h = Hull::default();
    body(&mut h);
    canopy(&mut h);
    spine(&mut h);
    for s in [-1.0, 1.0] {
        let v = |x: f32, y: f32, z: f32| vec3(s * x, y, z);
        nacelle(&mut h, s);
        // ปีกในยึดห้องเครื่อง ปีกนอกลู่ลงและกวาดหลัง
        h.wing(
            [v(2.6, 0.1, -7.6), v(2.9, 0.1, 12.2)],
            [v(6.6, 0.2, -0.2), v(6.6, 0.2, 12.0)],
            [1.0, 0.8],
            [Paint, Dark, Paint],
        );
        h.wing(
            [v(8.1, 0.1, 1.2), v(8.1, 0.1, 12.4)],
            [v(18.6, -2.5, 13.2), v(18.6, -2.5, 16.8)],
            [0.75, 0.2],
            [Paint, Accent, Dark],
        );
        // แผ่นปลายปีก
        h.wing(
            [v(18.5, -2.6, 11.4), v(18.5, -2.6, 17.4)],
            [v(19.4, 0.2, 16.4), v(19.4, 0.2, 18.6)],
            [0.3, 0.1],
            [Dark, Dark, Accent],
        );
        h.wing(
            [v(18.5, -2.4, 11.4), v(18.5, -2.4, 17.4)],
            [v(18.9, -4.2, 15.6), v(18.9, -4.2, 17.6)],
            [0.3, 0.1],
            [Dark, Dark, Dark],
        );
        // หางคู่เอียงออก
        h.wing(
            [v(2.2, 1.6, 6.2), v(2.2, 1.6, 14.4)],
            [v(5.0, 6.9, 13.8), v(5.0, 6.9, 17.0)],
            [0.55, 0.14],
            [Paint, Dark, Accent],
        );
        // ปีกเล็กหน้า
        h.wing(
            [v(2.0, 0.1, -15.6), v(2.4, 0.1, -11.2)],
            [v(6.3, 0.7, -10.0), v(6.3, 0.7, -8.4)],
            [0.36, 0.1],
            [Paint, Dark, Accent],
        );
        // ครีบท้อง
        h.wing(
            [v(1.6, -1.4, 5.0), v(1.6, -1.4, 13.0)],
            [v(2.7, -4.1, 11.6), v(2.7, -4.1, 14.0)],
            [0.4, 0.12],
            [Dark, Dark, Dark],
        );
        // หน้าต่างข้างลำตัว
        for k in 0..7 {
            let z = -7.6 + k as f32 * 0.75;
            let [w, t, _] = spline(&BODY, z);
            let (a, b) = (v(w * 0.85, t * 0.31, z), v(w * 0.82, t * 0.38, z));
            let out = vec3(s * 0.04, 0.04, 0.0);
            let l = Vec3::Z * 0.42;
            h.quad([a + out, a + out + l, b + out + l, b + out], 0.8, Light);
        }
    }
    for (at, r) in NOZZLES {
        nozzle(&mut h, at, r);
    }
    // อุปกรณ์ชิ้นเล็กบนหลังส่วนท้าย ช่วยให้รู้ขนาดของยาน
    let mut rng = Rng::new(411);
    for _ in 0..46 {
        let z = -1.0 + rng.f() * 12.6;
        let [w, t, _] = spline(&BODY, z);
        let u = 0.38 + rng.f() * 0.28;
        let y = t * (1.0 - (u - 0.26) / 0.44 * 0.4);
        let half = vec3(0.08 + rng.f() * 0.18, 0.05 + rng.f() * 0.10, 0.12 + rng.f() * 0.42);
        let kind = if rng.f() < 0.35 { Metal } else { Dark };
        for s in [-1.0, 1.0] {
            h.block(vec3(s * u * w, y, z), half, 0.8, 0.9 + rng.f() * 0.3, kind);
        }
    }
    crate::fit::out(&mut h);
    h
}

/// ไอเครื่องยนต์และไฟเดินอากาศ `power` 0–1
pub fn exhaust(f: &mut Frame, look: &Look, power: f32, cruise: bool, t: f32) {
    let c = look.engine;
    let hot = mix(c, WHITE, 0.6);
    if power > 0.01 {
        for (n, (at, r)) in NOZZLES.into_iter().enumerate() {
            let flick = 1.0 + 0.05 * (t * 53.0 + n as f32 * 2.1).sin();
            let len = r * (3.0 + if cruise { 13.0 } else { 7.5 } * power) * flick;
            const DOTS: usize = 22;
            for k in 0..DOTS {
                let u = k as f32 / DOTS as f32;
                let fade = (1.0 - u).powf(1.6);
                // ลำไอพ่นเหนือเสียงมีปมสว่างเป็นช่วงๆ
                let knot = 0.55 + 0.45 * (u * 19.0 - t * 1.5).cos().powi(4);
                let p = at + Vec3::Z * (u * len - 0.4 * r);
                f.glow(p, r * (2.7 - 1.3 * u), c, 0.20 * power * fade);
                f.glow(p, r * (1.25 - 0.8 * u), hot, 0.34 * power * fade * knot);
            }
            f.glow(at, r * (4.0 + 3.0 * power), c, 0.36 * power);
        }
    }
    let blink = if (t * 0.8).fract() < 0.12 { 1.0 } else { 0.12 };
    f.glow(vec3(-19.4, 0.3, 17.5), 1.6, [1.0, 0.25, 0.2], blink);
    f.glow(vec3(19.4, 0.3, 17.5), 1.6, [0.3, 1.0, 0.5], blink);
    let strobe = if (t * 0.8 + 0.5).fract() < 0.06 { 1.0 } else { 0.0 };
    f.glow(vec3(0.0, 3.6, 5.6), 2.0, WHITE, strobe);
}
