//! ห้องนักบินและยานจริงที่ไปเยี่ยมได้ สร้างจากรูปทรงง่ายๆ ด้วยโค้ด

use crate::frame::*;
use crate::ship::Look;
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const HULL: Rgba = [0.78, 0.8, 0.83, 1.0];
const DARK: Rgba = [0.13, 0.14, 0.16, 1.0];
const FOIL: Rgba = [0.86, 0.62, 0.25, 1.0];

/// ผิวหมุนรอบแกน z จากโพรไฟล์ (z, รัศมี)
fn lathe(f: &mut Frame, rot: Quat, at: Vec3, profile: &[(f32, f32)], sides: usize, c: Rgba) {
    for w in profile.windows(2) {
        let ((z0, r0), (z1, r1)) = (w[0], w[1]);
        for i in 0..sides {
            let ring = |k: usize, z: f32, r: f32| {
                let a = k as f32 / sides as f32 * TAU;
                at + rot * vec3(a.cos() * r, a.sin() * r, z)
            };
            f.quad([ring(i, z0, r0), ring(i + 1, z0, r0), ring(i + 1, z1, r1), ring(i, z1, r1)], c, true);
        }
    }
}

fn beam(f: &mut Frame, p: Vec3, q: Vec3, w: f32, c: Rgba) {
    let d = q - p;
    let rot = Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z));
    f.cuboid((p + q) * 0.5, vec3(w, w, d.length() * 0.5), rot, c);
}

/// โครงห้องนักบินรอบกล้องที่จุดกำเนิด มองไปทาง -z `tan` คือครึ่งมุมมองของจอ สีขอบและไฟตามสกินยาน
pub fn cockpit(tan: Vec2, look: &Look) -> Frame {
    let mut f = Frame { ambient: 0.05, ..Frame::default() };
    let metal: Rgba = [0.17, 0.18, 0.2, 1.0];
    let edge = a(mix([0.27, 0.28, 0.31], look.paint, 0.22), 1.0);
    let z = -1.0;
    let (w, h) = (tan.x, tan.y);
    let at = |x: f32, y: f32, d: f32| vec3(x * w * d, y * h * d, z * d);
    // เสาเอียงซ้ายขวา สันด้านในรับแสงต่างจากด้านหน้า
    for s in [-1.0, 1.0] {
        let col = [(0.90, -0.62), (0.985, 0.25), (0.80, 1.06)];
        for p in col.windows(2) {
            let ((x0, y0), (x1, y1)) = (p[0], p[1]);
            let t = 0.055;
            f.quad(
                [at(s * x0, y0, 1.0), at(s * x1, y1, 1.0), at(s * (x1 + t), y1, 1.0), at(s * (x0 + t), y0, 1.0)],
                metal,
                true,
            );
            f.quad([at(s * x0, y0, 1.0), at(s * x1, y1, 1.0), at(s * x1, y1, 1.16), at(s * x0, y0, 1.16)], edge, true);
        }
        // แผงข้างใต้เสา
        f.quad(
            [at(s * 0.90, -0.62, 1.0), at(s * 1.2, -0.5, 0.9), at(s * 1.2, -1.2, 0.9), at(s * 0.86, -1.2, 1.0)],
            metal,
            true,
        );
    }
    // คานบน
    f.quad([at(-0.84, 0.955, 1.0), at(0.84, 0.955, 1.0), at(0.84, 1.1, 0.98), at(-0.84, 1.1, 0.98)], metal, true);
    f.quad([at(-0.84, 0.955, 1.0), at(0.84, 0.955, 1.0), at(0.84, 0.955, 1.15), at(-0.84, 0.955, 1.15)], edge, true);
    // แผงหน้าปัดโค้ง
    const N: usize = 24;
    let top = |x: f32| -0.70 - 0.09 * (x * 1.05).powi(2);
    for i in 0..N {
        let x = |k: usize| -1.1 + 2.2 * k as f32 / N as f32;
        let (x0, x1) = (x(i), x(i + 1));
        f.quad(
            [at(x0, top(x0), 1.0), at(x1, top(x1), 1.0), at(x1, top(x1) - 0.035, 0.96), at(x0, top(x0) - 0.035, 0.96)],
            edge,
            true,
        );
        f.quad(
            [at(x0, top(x0) - 0.035, 0.96), at(x1, top(x1) - 0.035, 0.96), at(x1, -1.3, 0.8), at(x0, -1.3, 0.8)],
            [0.075, 0.08, 0.092, 1.0],
            true,
        );
        // ไฟเส้นใต้ขอบแผง
        let strip = a(mix([0.0; 3], look.light, 0.75), 1.0);
        f.quad(
            [
                at(x0, top(x0) - 0.036, 0.955),
                at(x1, top(x1) - 0.036, 0.955),
                at(x1, top(x1) - 0.043, 0.955),
                at(x0, top(x0) - 0.043, 0.955),
            ],
            strip,
            false,
        );
    }
    f
}

/// ยานวอยเอเจอร์ จานรับส่งกว้าง 3.7 เมตร หันแกน x เข้าหาโลก หนึ่งหน่วยเท่ากับ 6.5 เมตร
pub fn voyager(rot: Quat, sun: Vec3) -> Frame {
    let mut f = Frame { light: sun, ambient: 0.06, ..Frame::default() };
    let to_x = Quat::from_rotation_arc(Vec3::Z, Vec3::X);
    let m = 1.0 / 6.5;
    lathe(
        &mut f,
        to_x,
        Vec3::ZERO,
        &[(0.0, 0.1 * m), (0.12 * m, 0.7 * m), (0.4 * m, 1.35 * m), (0.72 * m, 1.85 * m)],
        40,
        HULL,
    );
    lathe(&mut f, to_x, Vec3::ZERO, &[(-0.75 * m, 0.9 * m), (-0.2 * m, 0.9 * m)], 10, DARK);
    lathe(&mut f, to_x, Vec3::ZERO, &[(-0.76 * m, 0.0), (-0.75 * m, 0.9 * m)], 10, FOIL);
    lathe(&mut f, to_x, Vec3::X * 1.35 * m, &[(0.0, 0.28 * m), (0.1 * m, 0.0)], 16, HULL);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        let rim = vec3(0.3, a.cos() * 1.1, a.sin() * 1.1) * m;
        beam(&mut f, rim, Vec3::X * 1.4 * m, 0.02 * m, HULL);
    }
    let grey = [0.55, 0.56, 0.6, 1.0];
    // เครื่องกำเนิดไฟฟ้านิวเคลียร์ แขนกล้อง และแขนวัดสนามแม่เหล็ก 13 เมตร
    beam(&mut f, vec3(-0.5, 0.0, 0.8) * m, vec3(-0.9, 0.0, 3.6) * m, 0.05 * m, grey);
    for k in 0..3 {
        f.cuboid(vec3(-0.8, 0.0, 2.2 + 0.6 * k as f32) * m, Vec3::splat(0.2 * m), Quat::from_rotation_z(0.3), DARK);
    }
    beam(&mut f, vec3(-0.5, 0.0, -0.8) * m, vec3(-0.8, 0.0, -3.0) * m, 0.05 * m, grey);
    f.cuboid(vec3(-0.8, 0.2, -3.1) * m, vec3(0.25, 0.4, 0.3) * m, Quat::IDENTITY, HULL);
    beam(&mut f, vec3(-0.5, 0.8, 0.0) * m, vec3(-2.5, 12.6, 0.0) * m, 0.035 * m, grey);
    for s in [-1.0, 1.0] {
        beam(&mut f, vec3(-0.6, -0.6, s * 0.4) * m, vec3(-2.6, -7.5, s * 6.4) * m, 0.015 * m, HULL);
    }
    // แผ่นทองคำบันทึกเสียงจากโลก
    f.cuboid(vec3(-0.48, 0.45, 0.8) * m, vec3(0.16, 0.16, 0.02) * m, Quat::IDENTITY, [1.0, 0.76, 0.25, 1.0]);
    turn(&mut f, rot);
    f
}

/// กล้องเจมส์ เวบบ์ ด้านแผ่นบังแดดหันแกน x เข้าหาดวงอาทิตย์ หนึ่งหน่วยเท่ากับ 10.5 เมตร
pub fn webb(rot: Quat, sun: Vec3) -> Frame {
    let mut f = Frame { light: sun, ambient: 0.16, ..Frame::default() };
    let m = 1.0 / 10.5;
    // แผ่นบังแดดห้าชั้นรูปว่าว 21 × 14 เมตร
    for k in 0..5 {
        let x = 0.3 * k as f32;
        let s = 1.0 - 0.03 * k as f32;
        let rim = [(10.5, 0.0), (4.0, 6.6), (-5.0, 7.1), (-10.5, 0.0), (-5.0, -7.1), (4.0, -6.6)];
        let c = if k == 4 { [0.75, 0.62, 0.72, 1.0] } else { [0.72, 0.7, 0.76, 1.0] };
        for i in 0..6 {
            let p = |j: usize| vec3(x, rim[j % 6].0 * s, rim[j % 6].1 * s) * m;
            f.tri([vec3(x - 0.12, 0.0, 0.0) * m, p(i), p(i + 1)], c, true);
        }
    }
    // กระจกหกเหลี่ยม 18 บานหันไปทาง +y ขนานกับแผ่นบังแดด
    let center = vec3(-3.9, 0.6, 0.0);
    for q in -2i32..=2 {
        for r in -2i32..=2 {
            if (q + r).abs() > 2 || (q == 0 && r == 0) {
                continue;
            }
            let (a, b) = (1.34 * (q as f32 * 0.866), 1.34 * (r as f32 + q as f32 * 0.5));
            let bowl = 0.028 * (a * a + b * b);
            let mid = center + vec3(a, bowl, b);
            for k in 0..6 {
                let v = |k: usize| {
                    let w = k as f32 * PI / 3.0;
                    mid + vec3(w.cos() * 0.74, 0.0, w.sin() * 0.74)
                };
                f.tri([mid * m, v(k) * m, v(k + 1) * m], [1.0, 0.74, 0.22, 1.0], true);
            }
        }
    }
    let grey = [0.3, 0.31, 0.34, 1.0];
    f.cuboid((center - Vec3::Y * 0.9) * m, vec3(1.6, 0.7, 1.6) * m, Quat::IDENTITY, DARK);
    f.cuboid(vec3(1.9, 0.0, 0.0) * m, vec3(0.7, 1.3, 1.3) * m, Quat::IDENTITY, HULL);
    beam(&mut f, vec3(-2.3, -0.3, 0.0) * m, vec3(1.2, -0.3, 0.0) * m, 0.35 * m, grey);
    // กระจกรองบนขาสามขา
    let tip = center + Vec3::Y * 7.2;
    f.cuboid(tip * m, vec3(0.4, 0.08, 0.4) * m, Quat::IDENTITY, [1.0, 0.76, 0.28, 1.0]);
    for k in 0..3 {
        let w = k as f32 / 3.0 * TAU + 0.5;
        beam(&mut f, (center + vec3(w.cos() * 3.2, 0.3, w.sin() * 3.2)) * m, tip * m, 0.05 * m, grey);
    }
    turn(&mut f, rot);
    f
}

fn turn(f: &mut Frame, q: Quat) {
    for v in &mut f.tris {
        v.pos = q * v.pos;
        v.normal = q * v.normal;
    }
}
