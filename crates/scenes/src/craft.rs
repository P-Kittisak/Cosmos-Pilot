//! ยานของผู้เล่น ห้องนักบิน และยานจริงที่ไปเยี่ยมได้ สร้างจากรูปทรงง่ายๆ ด้วยโค้ด

use crate::frame::*;
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const HULL: Rgba = [0.78, 0.8, 0.83, 1.0];
const DARK: Rgba = [0.13, 0.14, 0.16, 1.0];
const FOIL: Rgba = [0.86, 0.62, 0.25, 1.0];
const RADIATOR: Rgba = [0.88, 0.9, 0.92, 1.0];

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

/// ยานสำรวจ ยาวราว 46 เมตร หัวยานชี้ -z หน่วยเป็นเมตร
pub fn ship() -> Frame {
    let mut f = Frame::default();
    let id = Quat::IDENTITY;
    // ห้องนักบินหัวมน
    let nose = [(-21.0, 0.0), (-20.8, 0.8), (-20.0, 1.6), (-18.6, 2.3), (-16.5, 2.7), (-11.5, 2.8), (-10.8, 2.3)];
    lathe(&mut f, id, Vec3::ZERO, &nose, 28, HULL);
    // กระจกหน้า
    for i in 0..7 {
        let w = (i as f32 - 3.0) * 0.27 + PI / 2.0;
        let (a0, a1) = (w - 0.115, w + 0.115);
        let p = |a: f32, z: f32, r: f32| vec3(a.cos() * r, a.sin() * r, z);
        f.quad(
            [p(a0, -19.7, 1.83), p(a1, -19.7, 1.83), p(a1, -18.0, 2.5), p(a0, -18.0, 2.5)],
            [0.05, 0.12, 0.17, 1.0],
            true,
        );
    }
    lathe(
        &mut f,
        id,
        Vec3::ZERO,
        &[(-14.6, 2.79), (-14.5, 2.9), (-14.1, 2.9), (-14.0, 2.79)],
        28,
        [0.92, 0.55, 0.16, 1.0],
    );
    // โครงกลางแบบคานถัก
    for k in 0..4 {
        let a = k as f32 * PI / 2.0 + PI / 4.0;
        let c = vec3(a.cos() * 1.25, a.sin() * 1.25, 0.0);
        let d = vec3((a + PI / 2.0).cos() * 1.25, (a + PI / 2.0).sin() * 1.25, 0.0);
        beam(&mut f, c + Vec3::Z * -11.0, c + Vec3::Z * 12.0, 0.11, [0.42, 0.44, 0.48, 1.0]);
        for s in 0..10 {
            let z = -11.0 + s as f32 * 2.3;
            beam(&mut f, c + Vec3::Z * z, d + Vec3::Z * (z + 2.3), 0.06, [0.36, 0.38, 0.42, 1.0]);
        }
    }
    // ถังเชื้อเพลิงหุ้มฟอยล์
    for k in 0..4 {
        let a = k as f32 * PI / 2.0;
        for z in [-3.4, 3.2] {
            let at = vec3(a.cos() * 2.75, a.sin() * 2.75, z);
            let tank =
                [(-2.6, 0.0), (-2.45, 0.7), (-1.9, 1.2), (-1.2, 1.4), (1.2, 1.4), (1.9, 1.2), (2.45, 0.7), (2.6, 0.0)];
            lathe(&mut f, id, at, &tank, 16, if k % 2 == 0 { FOIL } else { HULL });
        }
    }
    // แผงระบายความร้อนและแผงรับแสง
    for s in [-1.0, 1.0] {
        for k in 0..4 {
            let z = 4.0 + k as f32 * 2.1;
            let (x0, x1) = (s * 4.8, s * 15.5);
            f.quad(
                [vec3(x0, 0.0, z), vec3(x1, 0.0, z), vec3(x1, 0.0, z + 1.9), vec3(x0, 0.0, z + 1.9)],
                RADIATOR,
                true,
            );
        }
        beam(&mut f, vec3(s * 1.2, 0.0, 8.0), vec3(s * 15.5, 0.0, 8.0), 0.12, [0.4, 0.42, 0.46, 1.0]);
        for k in 0..5 {
            let y0 = 3.2 + k as f32 * 2.0;
            let q = |y: f32, z: f32| vec3(0.0, s * y, z);
            f.quad([q(y0, -9.6), q(y0 + 1.85, -9.6), q(y0 + 1.85, -5.6), q(y0, -5.6)], [0.09, 0.13, 0.3, 1.0], true);
        }
        beam(&mut f, vec3(0.0, s * 2.0, -7.6), vec3(0.0, s * 13.2, -7.6), 0.09, [0.4, 0.42, 0.46, 1.0]);
    }
    // แผงกันรังสีและเครื่องยนต์
    lathe(&mut f, id, Vec3::ZERO, &[(12.0, 1.5), (12.4, 3.4), (13.0, 3.5), (13.1, 1.2)], 28, DARK);
    for k in 0..4 {
        let a = k as f32 * PI / 2.0 + PI / 4.0;
        let at = vec3(a.cos() * 1.9, a.sin() * 1.9, 13.0);
        lathe(
            &mut f,
            id,
            at,
            &[(0.0, 0.55), (1.2, 0.5), (1.8, 0.75), (3.2, 1.2), (5.0, 1.55)],
            20,
            [0.3, 0.29, 0.3, 1.0],
        );
    }
    // จานสื่อสาร
    let q = Quat::from_rotation_x(-0.9);
    lathe(&mut f, q, vec3(0.0, 4.6, -12.4), &[(0.0, 0.05), (0.12, 0.7), (0.45, 1.4), (0.8, 1.8)], 24, HULL);
    beam(&mut f, vec3(0.0, 2.6, -12.8), vec3(0.0, 4.5, -12.5), 0.1, [0.4, 0.42, 0.46, 1.0]);
    f
}

/// ไอเครื่องยนต์และไฟเดินอากาศ เปลี่ยนตามคันเร่ง
pub fn exhaust(f: &mut Frame, power: f32, cruise: bool, t: f32) {
    let c = if cruise { [0.62, 0.55, 1.0] } else { [0.45, 0.72, 1.0] };
    if power > 0.01 {
        let flick = 0.92 + 0.08 * (t * 47.0).sin();
        for k in 0..4 {
            let a4 = k as f32 * PI / 2.0 + PI / 4.0;
            let at = vec3(a4.cos() * 1.9, a4.sin() * 1.9, 17.8);
            let len = (3.0 + 16.0 * power) * flick;
            f.cone_fade(at, at + Vec3::Z * len, 1.25, 0.25, a(c, 0.5 * power), a(c, 0.0));
            f.cone_fade(at, at + Vec3::Z * len * 0.55, 0.7, 0.1, a(WHITE, 0.7 * power), a(c, 0.0));
            f.glow(at, 4.6 * power + 1.0, c, 0.7 * power);
        }
    }
    let blink = if (t * 0.8).fract() < 0.12 { 1.0 } else { 0.08 };
    f.glow(vec3(-15.6, 0.0, 8.0), 1.3, RED, blink);
    f.glow(vec3(15.6, 0.0, 8.0), 1.3, GREEN, blink);
}

/// โครงห้องนักบินรอบกล้องที่จุดกำเนิด มองไปทาง -z `tan` คือครึ่งมุมมองของจอ
pub fn cockpit(tan: Vec2) -> Frame {
    let mut f = Frame { ambient: 0.05, ..Frame::default() };
    let metal: Rgba = [0.17, 0.18, 0.2, 1.0];
    let edge: Rgba = [0.27, 0.28, 0.31, 1.0];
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
