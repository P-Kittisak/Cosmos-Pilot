//! ชิ้นส่วนเล็กๆ บนยานของผู้เล่น: ท่อ เสาอากาศ หัวพ่นปรับทิศ ครีบระบายความร้อน ฝาช่อง และไฟ
//!
//! ทุกชิ้นเกาะกับทรงหลักใน [`crate::ship`] ช่วยให้รู้ขนาดของยานเมื่อเข้าใกล้

use crate::cloud::Rng;
use crate::ship::Skinned::{self, *};
use crate::ship::{BODY, Hull, NOZZLES, foil, section, spline};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

impl Hull {
    /// ท่อกลมเงาเรียบจาก `a` ไป `b`
    fn tube(&mut self, a: Vec3, b: Vec3, r: [f32; 2], sides: usize, tone: f32, m: Skinned) {
        let d = (b - a).normalize_or(Vec3::Z);
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let dir = |k: usize| {
            let w = k as f32 / sides as f32 * TAU;
            u * w.cos() + v * w.sin()
        };
        for i in 0..sides {
            let (p, q) = (dir(i), dir(i + 1));
            self.quad_with([a + p * r[0], a + q * r[0], b + q * r[1], b + p * r[1]], [p, q, q, p], tone, m);
            // ฝาปิดปลาย
            self.quad([b, b + p * r[1], b + q * r[1], b], tone, m);
            self.quad([a, a + q * r[0], a + p * r[0], a], tone, m);
        }
    }

    /// ท่อที่หักตามจุด มีข้อต่อหนากว่าเล็กน้อย
    fn pipe(&mut self, points: &[Vec3], r: f32, m: Skinned) {
        for w in points.windows(2) {
            self.tube(w[0], w[1], [r; 2], 8, 1.0, m);
            let d = (w[1] - w[0]).normalize_or(Vec3::Z) * r;
            self.tube(w[0], w[0] + d * 1.6, [r * 1.5; 2], 8, 0.85, Metal);
        }
    }

    fn dome(&mut self, at: Vec3, r: f32, up: Vec3, tone: f32, m: Skinned) {
        const N: usize = 5;
        const S: usize = 14;
        let u = up.any_orthonormal_vector();
        let v = up.cross(u);
        let dir = |i: usize, k: usize| {
            let (a, w) = (i as f32 / N as f32 * PI * 0.5, k as f32 / S as f32 * TAU);
            (u * w.cos() + v * w.sin()) * a.cos() + up * a.sin()
        };
        for i in 0..N {
            for k in 0..S {
                let n = [dir(i, k), dir(i, k + 1), dir(i + 1, k + 1), dir(i + 1, k)];
                self.quad_with(n.map(|d| at + d * r), n, tone, m);
            }
        }
    }

    /// หัวพ่นปรับทิศ: ฐานกับปากพ่นสี่ทิศรอบ `out`
    fn thrusters(&mut self, at: Vec3, out: Vec3, s: f32) {
        self.block(at, vec3(0.34, 0.2, 0.42) * s, 0.8, 1.0, Dark);
        let side = out.cross(Vec3::Z).normalize_or(Vec3::Y);
        for d in [Vec3::Z, -Vec3::Z, side, -side] {
            let p = at + out * 0.1 * s + d * 0.3 * s;
            self.tube(p, p + (d + out * 0.45).normalize() * 0.3 * s, [0.07 * s, 0.14 * s], 12, 0.9, Metal);
        }
    }
}

/// จุดบนผิวตัวยานที่ `u` ส่วนของครึ่งกว้าง ด้านบนหรือด้านล่าง
fn skin(u: f32, z: f32, under: bool) -> Vec3 {
    let r = section(z, 0.0);
    let half: [Vec3; 3] = if under { [r[4], r[3], r[2]] } else { [r[0], r[1], r[2]] };
    let w = r[2].x;
    let x = u * w;
    let (a, b) = if x < half[1].x { (half[0], half[1]) } else { (half[1], half[2]) };
    if x < half[0].x {
        return vec3(x, half[0].y, z);
    }
    let t = ((x - a.x) / (b.x - a.x).max(1e-4)).clamp(0.0, 1.0);
    a.lerp(b, t)
}

/// ทุกชิ้นส่วน เรียกครั้งเดียวตอนสร้างยาน
pub fn out(h: &mut Hull) {
    nose(h);
    back(h);
    belly(h);
    for s in [-1.0, 1.0] {
        wings(h, s);
        engine(h, s);
    }
    vanes(h);
    greebles(h);
}

fn nose(h: &mut Hull) {
    // ท่อวัดความดันกับหนวดรับสัญญาณ
    h.tube(vec3(0.0, 0.0, -26.6), vec3(0.0, 0.0, -27.4), [0.09, 0.05], 10, 1.0, Metal);
    h.tube(vec3(0.0, 0.0, -27.4), vec3(0.0, 0.0, -27.95), [0.028, 0.012], 8, 1.1, Metal);
    for s in [-1.0, 1.0] {
        let p = skin(0.55, -22.6, false);
        h.tube(vec3(s * p.x, p.y, p.z), vec3(s * (p.x + 0.75), p.y + 0.22, p.z - 1.1), [0.035, 0.012], 6, 1.0, Metal);
        // ช่องรับอากาศสำรองข้างจมูกเป็นบานเกล็ด
        for k in 0..6 {
            let z = -17.2 + k as f32 * 0.34;
            let p = skin(0.84, z, false);
            h.block(vec3(s * p.x, p.y + 0.02, z), vec3(0.16, 0.06, 0.07), 0.8, 0.8, Dark);
        }
        let p = skin(0.72, -20.4, false);
        h.thrusters(vec3(s * p.x, p.y, p.z), vec3(s * 0.8, 0.6, 0.0), 0.85);
        let p = skin(0.72, -20.4, true);
        h.thrusters(vec3(s * p.x, p.y, p.z), vec3(s * 0.8, -0.6, 0.0), 0.85);
        // ไฟหน้าในเบ้า
        let p = skin(0.62, -23.4, true);
        h.tube(vec3(s * p.x, p.y, p.z + 0.4), vec3(s * p.x, p.y, p.z - 0.35), [0.16, 0.2], 14, 0.9, Metal);
        h.tube(vec3(s * p.x, p.y, p.z - 0.3), vec3(s * p.x, p.y, p.z - 0.4), [0.15, 0.13], 14, 1.0, Light);
        // ราวจับข้างห้องนักบิน
        let rail = |z: f32, up: f32| {
            let p = skin(0.62, z, false);
            vec3(s * (p.x + up), p.y + up, z)
        };
        for z in [-18.6f32, -15.4, -12.2] {
            h.tube(rail(z, -0.02), rail(z, 0.16), [0.03; 2], 6, 1.0, Metal);
        }
        h.tube(rail(-18.6, 0.16), rail(-15.4, 0.16), [0.032; 2], 8, 1.05, Metal);
        h.tube(rail(-15.4, 0.16), rail(-12.2, 0.16), [0.032; 2], 8, 1.05, Metal);
    }
    // เรดาร์ใต้จมูก
    let y = -spline(&BODY, -17.0)[2];
    h.dome(vec3(0.0, y + 0.08, -17.0), 0.5, -Vec3::Y, 1.0, Glass);
    h.turned_y(vec3(0.0, y + 0.06, -17.0), 0.56, 0.12, 20, Metal);
}

impl Hull {
    /// วงแหวนรอบแกน y
    fn turned_y(&mut self, at: Vec3, r: f32, w: f32, sides: usize, m: Skinned) {
        let p = |i: usize, r: f32, y: f32| {
            let a = i as f32 / sides as f32 * TAU;
            at + vec3(a.cos() * r, y, a.sin() * r)
        };
        for i in 0..sides {
            let flat = w * 0.5;
            self.quad([p(i, r, -flat), p(i + 1, r, -flat), p(i + 1, r, flat), p(i, r, flat)], 0.9, m);
            for y in [-flat, flat] {
                self.quad([p(i, r, y), p(i + 1, r, y), p(i + 1, r - w, y), p(i, r - w, y)], 1.0, m);
            }
        }
    }
}

fn back(h: &mut Hull) {
    let top = |z: f32| spline(&BODY, z)[1];
    // เสาอากาศบนสันหลังกับจานเล็ก
    for (z, tall, lean) in [(-8.9, 1.5, 0.5), (12.3, 1.9, 0.8), (13.2, 1.2, 0.5)] {
        let y = top(z) + 0.5;
        h.tube(vec3(0.0, y, z), vec3(0.0, y + tall, z + lean), [0.05, 0.014], 8, 1.0, Metal);
        h.block(vec3(0.0, y, z), vec3(0.16, 0.1, 0.26), 0.7, 1.0, Dark);
    }
    let (y, z) = (top(9.0) + 1.0, 9.6);
    h.tube(vec3(0.0, y - 0.2, z), vec3(0.0, y + 0.45, z), [0.09, 0.06], 10, 1.0, Metal);
    h.turned(vec3(0.0, y + 0.62, z), &[(0.12, 0.05), (0.0, 0.3), (-0.22, 0.52)], 24, 1.1, Paint);
    h.tube(vec3(0.0, y + 0.62, z), vec3(0.0, y + 0.62, z - 0.46), [0.025, 0.02], 6, 1.0, Metal);
    // ท่อน้ำหล่อเย็นเลียบสันหลัง
    for s in [-1.0, 1.0] {
        for (k, r) in [(0.0, 0.085), (0.24, 0.06), (0.42, 0.045)] {
            let p = |z: f32, x: f32| vec3(s * (x + k), top(z) * 0.93 + 0.08 - k * 0.42, z);
            let m = if k == 0.24 { Accent } else { Metal };
            h.pipe(&[p(-6.4, 1.42), p(-4.6, 1.62), p(4.2, 1.72), p(5.6, 1.56), p(11.6, 1.38)], r, m);
        }
        for z in [-3.0f32, 0.4, 3.2, 7.4, 10.0] {
            h.block(vec3(s * 1.8, top(z) * 0.9 + 0.02, z), vec3(0.4, 0.12, 0.09), 0.85, 0.9, Dark);
        }
        // ฝาช่องบริการ มีมือจับ
        for (z, w) in [(-10.6f32, 0.42), (-8.9, 0.42), (6.6, 0.5)] {
            let p = skin(0.52, z, false);
            h.block(vec3(s * p.x, p.y + 0.015, z), vec3(w, 0.045, 0.6), 0.94, 1.06, Paint);
            let g = vec3(s * p.x, p.y + 0.09, z + 0.35);
            h.tube(g - Vec3::X * 0.14, g + Vec3::X * 0.14, [0.022; 2], 6, 1.0, Metal);
        }
    }
}

fn belly(h: &mut Hull) {
    let low = |z: f32| -spline(&BODY, z)[2];
    // ช่องเทียบยาน
    let c = vec3(0.0, low(-8.0) - 0.05, -8.0);
    h.turned_y(c, 0.95, 0.2, 32, Metal);
    h.turned_y(c - Vec3::Y * 0.08, 0.7, 0.12, 32, Accent);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        h.block(c + vec3(a.cos() * 0.84, -0.12, a.sin() * 0.84), Vec3::splat(0.07), 0.8, 1.0, Dark);
    }
    // ฝาฐานล้อสามจุดกับบานพับ
    for (x, z, w, l) in [(0.0, -13.0, 0.42, 1.5), (-1.25, 3.4, 0.55, 1.9), (1.25, 3.4, 0.55, 1.9)] {
        for s in [-1.0, 1.0] {
            h.block(vec3(x + s * w * 0.52, low(z) + 0.12, z), vec3(w * 0.48, 0.17, l), 0.96, 1.15, Dark);
        }
        for k in 0..4 {
            let z = z - l + (k as f32 + 0.5) * l * 0.5;
            h.block(vec3(x, low(z) - 0.06, z), vec3(0.07, 0.05, 0.14), 0.9, 1.0, Metal);
        }
    }
    // ถังแรงดันแถวคู่ใต้ท้องส่วนท้าย
    for s in [-1.0, 1.0] {
        for k in 0..3 {
            let at = vec3(s * (0.42 + 0.02 * k as f32), low(8.0) + 0.02, 6.9 + k as f32 * 1.75);
            h.turned(
                at,
                &[(-0.78, 0.05), (-0.62, 0.24), (-0.4, 0.31), (0.4, 0.31), (0.62, 0.24), (0.78, 0.05)],
                16,
                1.0,
                Metal,
            );
            for z in [-0.3, 0.3] {
                h.turned(at, &[(z - 0.04, 0.33), (z + 0.04, 0.33)], 16, 1.0, Dark);
            }
        }
    }
}

fn wings(h: &mut Hull, s: f32) {
    let v = |x: f32, y: f32, z: f32| vec3(s * x, y, z);
    let inner = [[v(2.6, 0.1, -7.6), v(2.9, 0.1, 12.2)], [v(6.6, 0.2, -0.2), v(6.6, 0.2, 12.0)]];
    let outer = [[v(8.1, 0.1, 1.2), v(8.1, 0.1, 12.4)], [v(18.6, -2.5, 13.2), v(18.6, -2.5, 16.8)]];
    let thick = [0.75, 0.2];
    let up = |p: Vec3, y: f32| p + Vec3::Y * y;
    // ปีกซ้ายกับขวากางไปคนละทาง ด้านบนจึงกลับข้างกัน
    let top = -s;
    // แผงครีบระบายความร้อนบนปีกใน
    for k in 0..15 {
        let c = 0.42 + k as f32 * 0.026;
        let (a, b) =
            (foil(inner[0], inner[1], [1.0, 0.8], 0.42, c, top), foil(inner[0], inner[1], [1.0, 0.8], 0.86, c, top));
        h.quad([a, b, up(b, 0.13), up(a, 0.13)], 1.0, Metal);
        h.quad([up(a, 0.13), up(b, 0.13), up(b, 0.13) + Vec3::Z * 0.1, up(a, 0.13) + Vec3::Z * 0.1], 1.1, Metal);
        h.quad(
            [a + Vec3::Z * 0.1, b + Vec3::Z * 0.1, up(b, 0.13) + Vec3::Z * 0.1, up(a, 0.13) + Vec3::Z * 0.1],
            0.8,
            Metal,
        );
    }
    // ก้านดันแฟลปใต้ปีก และรอยแยกของแฟลปด้านบน
    for u in [0.2, 0.46, 0.72] {
        let p = foil(outer[0], outer[1], thick, u, 0.74, -top);
        let r = 0.2 - 0.1 * u;
        h.turned(p - Vec3::Y * r * 0.5, &[(-1.5, 0.02), (-0.7, r), (0.6, r * 0.9), (1.9, 0.03)], 12, 0.95, Dark);
    }
    let seam = |u: f32, c: f32| up(foil(outer[0], outer[1], thick, u, c, top), 0.012);
    for (a, b) in [(0.06, 0.42), (0.45, 0.8)] {
        h.quad([seam(a, 0.77), seam(b, 0.77), seam(b, 0.785), seam(a, 0.785)], 0.4, Dark);
        for u in [a, b] {
            h.quad([seam(u, 0.77), seam(u + 0.004, 0.77), seam(u + 0.004, 0.99), seam(u, 0.99)], 0.4, Dark);
        }
    }
    // แผ่นกั้นลมกับหมุดคายประจุไฟฟ้าที่ชายหลัง
    for u in [0.36, 0.7] {
        let p = |c: f32, y: f32| up(foil(outer[0], outer[1], thick, u, c, top), y);
        h.quad([p(0.05, 0.0), p(0.62, 0.0), p(0.56, 0.24), p(0.12, 0.2)], 0.95, Paint);
    }
    for k in 0..7 {
        let p = foil(outer[0], outer[1], thick, 0.3 + k as f32 * 0.1, 0.99, top);
        h.tube(p, p + vec3(0.0, -0.04, 0.5), [0.018, 0.006], 5, 1.0, Metal);
    }
    // กระเปาะปลายปีกกับไฟ
    let tip = v(18.7, -2.55, 14.4);
    h.turned(tip, &[(-3.4, 0.02), (-2.9, 0.12), (-2.0, 0.21), (1.6, 0.23), (2.6, 0.16), (3.0, 0.06)], 18, 1.0, Dark);
    h.turned(tip, &[(-1.7, 0.225), (-1.4, 0.23)], 18, 1.0, Accent);
    h.tube(tip - Vec3::Z * 3.3, tip - Vec3::Z * 4.7, [0.022, 0.008], 6, 1.0, Metal);
    // บานพับกับแอกทูเอเตอร์ของหาง
    for y in [2.6, 4.2] {
        let t = (y - 1.6) / 5.3;
        let p = v(2.2 + 2.8 * t, y, 14.0 + 2.2 * t);
        h.tube(p - Vec3::Z * 0.9, p, [0.09, 0.07], 8, 1.0, Metal);
    }
    let rear = v(3.0, 0.9, 13.4);
    h.thrusters(rear, vec3(s * 0.75, 0.65, 0.0), 0.8);
}

fn engine(h: &mut Hull, s: f32) {
    let at = vec3(s * 6.6, 0.1, 0.0);
    // ใบพัดกรวยรับด้านหน้า
    for k in 0..22 {
        let a = k as f32 / 22.0 * TAU;
        let (d, t) = (vec3(a.cos(), a.sin(), 0.0), vec3(-a.sin(), a.cos(), 0.0));
        let z = Vec3::Z * -2.05;
        h.quad(
            [
                at + d * 0.55 + z,
                at + d * 1.05 + z,
                at + d * 1.05 + t * 0.2 + z + Vec3::Z * 0.22,
                at + d * 0.55 + t * 0.12 + z + Vec3::Z * 0.22,
            ],
            1.0,
            Metal,
        );
    }
    // ปลอกรัดเป็นช่วงกับสลัก
    for (z, r) in [(0.6, 1.9), (5.4, 1.985), (7.6, 1.99), (11.4, 1.93)] {
        h.turned(
            at,
            &[(z - 0.1, r - 0.02), (z - 0.1, r + 0.05), (z + 0.1, r + 0.05), (z + 0.1, r - 0.02)],
            36,
            0.95,
            Dark,
        );
        for k in 0..12 {
            let a = (k as f32 + 0.5) / 12.0 * TAU;
            h.block(at + vec3(a.cos() * (r + 0.05), a.sin() * (r + 0.05), z), Vec3::splat(0.05), 0.8, 1.1, Metal);
        }
    }
    // ท่อส่งเชื้อเพลิงเลียบเรือนเครื่องด้านล่าง
    for k in 0..4 {
        let a = -PI * 0.5 + (k as f32 - 1.5) * 0.2;
        let p = |z: f32, r: f32| at + vec3(a.cos() * r, a.sin() * r, z);
        let r = if k % 2 == 0 { 0.075 } else { 0.05 };
        h.pipe(
            &[p(1.2, 1.9), p(1.8, 2.07), p(9.4, 2.09), p(10.4, 2.02), p(13.2, 1.92)],
            r,
            if k == 2 { Accent } else { Metal },
        );
    }
    for z in [3.0, 6.2, 8.6] {
        h.block(at + vec3(0.0, -2.12, z), vec3(0.62, 0.1, 0.12), 0.9, 0.9, Dark);
    }
    // แผงควบคุมกับฝาตรวจข้างเรือนเครื่อง
    for (z, y) in [(5.0, 0.95), (7.2, 0.95), (6.1, -0.9)] {
        let x = (1.99f32 * 1.99 - y * y).sqrt();
        h.block(at + vec3(s * x, y, z), vec3(0.09, 0.26, 0.5), 0.92, 1.05, Dark);
        h.block(at + vec3(s * (x + 0.07), y + 0.08, z - 0.2), vec3(0.03, 0.05, 0.05), 0.9, 1.0, Light);
    }
    for z in [9.0, 10.2, 11.4] {
        h.block(at + vec3(0.0, 2.02, z), vec3(0.5, 0.12, 0.34), 0.86, 1.0, Dark);
        h.block(at + vec3(0.0, 2.13, z), vec3(0.34, 0.04, 0.22), 0.9, 1.0, Metal);
    }
    // ค้ำยันเฉียงกับสายระหว่างลำตัวและเรือนเครื่อง
    let v = |x: f32, y: f32, z: f32| vec3(s * x, y, z);
    for (a, b) in
        [((3.0, 0.95, 1.4), (5.0, 1.1, 3.4)), ((3.0, 0.95, 5.6), (5.0, 1.1, 3.8)), ((2.9, -0.9, 2.0), (5.0, -0.9, 4.6))]
    {
        h.tube(v(a.0, a.1, a.2), v(b.0, b.1, b.2), [0.1; 2], 10, 1.0, Metal);
        h.tube(v(b.0, b.1, b.2), v(b.0 + 0.1, b.1, b.2), [0.2, 0.16], 10, 0.9, Dark);
    }
}

/// ใบนำไอพ่นกับแกนกลางในปากเครื่องยนต์ และก้านปรับกลีบด้านนอก
fn vanes(h: &mut Hull) {
    for (at, r) in NOZZLES {
        let n = if r > 1.0 { 16 } else { 12 };
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            let (d, t) = (vec3(a.cos(), a.sin(), 0.0) * r, vec3(-a.sin(), a.cos(), 0.0) * r);
            let z = |v: f32| at + Vec3::Z * v * r;
            h.quad(
                [
                    z(-0.98) + d * 0.24,
                    z(-0.98) + d * 0.84,
                    z(-0.72) + d * 0.84 + t * 0.07,
                    z(-0.72) + d * 0.24 + t * 0.03,
                ],
                0.7,
                Metal,
            );
            // ก้านไฮดรอลิก
            let e = (k as f32 + 0.5) / n as f32 * TAU;
            let d = vec3(e.cos(), e.sin(), 0.0) * r;
            h.tube(z(-2.1) + d * 1.33, z(-0.95) + d * 1.27, [0.045 * r, 0.03 * r], 7, 1.05, Metal);
            h.block(z(-2.15) + d * 1.31, Vec3::splat(0.075 * r), 0.85, 0.9, Dark);
        }
        h.turned(at, &[(-1.02 * r, 0.27 * r), (-0.75 * r, 0.24 * r), (-0.35 * r, 0.02 * r)], 20, 0.9, Metal);
        h.turned(at, &[(-r, 0.56 * r), (-0.86 * r, 0.56 * r), (-0.86 * r, 0.52 * r)], 28, 0.8, Metal);
    }
    // แผงท้ายยานระหว่างเครื่องคู่กลาง
    let mut rng = Rng::new(97);
    for k in 0..26 {
        let (x, y) = (-2.0 + 4.0 * rng.f(), -0.95 + 2.0 * rng.f());
        let near = NOZZLES[2..].iter().any(|(c, r)| (c.x - x).hypot(c.y - y) < r * 1.35);
        if near || x.abs() > 2.3 - y.abs() * 0.8 {
            continue;
        }
        let half = vec3(0.07 + rng.f() * 0.16, 0.05 + rng.f() * 0.13, 0.08 + rng.f() * 0.16);
        h.block(vec3(x, y, 15.65), half, 0.9, 0.9, if k % 3 == 0 { Metal } else { Dark });
    }
}

/// กล่องอุปกรณ์กระจายตามจุดที่ช่างต้องเข้าถึง
fn greebles(h: &mut Hull) {
    let mut rng = Rng::new(2027);
    for _ in 0..90 {
        let z = -5.5 + rng.f() * 19.0;
        let u = 0.2 + rng.f() * 0.62;
        let p = skin(u, z, true);
        let half = vec3(0.07 + rng.f() * 0.2, 0.05 + rng.f() * 0.09, 0.1 + rng.f() * 0.45);
        let kind = if rng.f() < 0.3 { Metal } else { Dark };
        for s in [-1.0, 1.0] {
            h.block(vec3(s * p.x, p.y, z), half, 0.85, 0.95 + rng.f() * 0.35, kind);
        }
    }
    for _ in 0..34 {
        let z = 1.5 + rng.f() * 10.5;
        let p = skin(0.74 + rng.f() * 0.14, z, false);
        let half = vec3(0.05 + rng.f() * 0.12, 0.04 + rng.f() * 0.08, 0.08 + rng.f() * 0.3);
        for s in [-1.0, 1.0] {
            h.block(vec3(s * p.x, p.y, z), half, 0.85, 1.0, if rng.f() < 0.4 { Metal } else { Dark });
        }
    }
}
