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
    furnish(&mut f, tan, look);
    f
}

/// จอสองข้างแผงหน้าปัด (กลางจอ x, y และครึ่งกว้าง ครึ่งสูง) ในพิกัดจอ -1..1
const SCREENS: [(f32, f32, f32, f32); 2] = [(-0.90, -0.86, 0.075, 0.095), (0.90, -0.86, 0.075, 0.095)];

fn upright(tan: Vec2) -> bool {
    tan.x < tan.y
}

/// ของชิ้นเล็กในห้องนักบิน: สลัก ราวจับ สวิตช์ จอ มาตรวัด ท่อ และเงาสะท้อนบนกระจก
fn furnish(f: &mut Frame, tan: Vec2, look: &Look) {
    let (w, h) = (tan.x, tan.y);
    let at = |x: f32, y: f32, d: f32| vec3(x * w * d, y * h * d, -d);
    // จอตั้งแคบกว่าจอนอน ของกลมจึงต้องชดเชยสัดส่วน
    let squash = (h / w).min(1.6);
    let steel: Rgba = [0.34, 0.35, 0.38, 1.0];
    let dark: Rgba = [0.055, 0.06, 0.07, 1.0];
    let mid: Rgba = [0.13, 0.14, 0.155, 1.0];
    let trim = a(mix([0.22, 0.23, 0.26], look.accent, 0.55), 1.0);
    let lamp = |c: Rgb, k: f32| a(mix([0.02; 3], c, k), 1.0);
    // กล่องหน้าตัดตามจอ หน้าใกล้ที่ระยะ d ลึกไปถึง e
    let slab = |f: &mut Frame, x: f32, y: f32, hw: f32, hh: f32, d: f32, e: f32, c: Rgba| {
        let p = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|q| (x + q.0, y + q.1));
        f.quad(p.map(|q| at(q.0, q.1, d)), c, true);
        for k in 0..4 {
            let (q, r) = (p[k], p[(k + 1) % 4]);
            f.quad([at(q.0, q.1, d), at(r.0, r.1, d), at(r.0, r.1, e), at(q.0, q.1, e)], c, true);
        }
    };
    let disc = |f: &mut Frame, x: f32, y: f32, r: f32, d: f32, c: Rgba, lit: bool| {
        const N: usize = 14;
        let p = |k: usize| {
            let v = k as f32 / N as f32 * TAU;
            at(x + v.cos() * r * squash, y + v.sin() * r, d)
        };
        for k in 0..N {
            f.tri([at(x, y, d - 0.002), p(k), p(k + 1)], c, lit);
        }
    };
    let ring = |f: &mut Frame, x: f32, y: f32, r: [f32; 2], d: f32, c: Rgba| {
        const N: usize = 26;
        let p = |k: usize, r: f32| {
            let v = k as f32 / N as f32 * TAU;
            at(x + v.cos() * r * squash, y + v.sin() * r, d)
        };
        for k in 0..N {
            f.quad([p(k, r[0]), p(k + 1, r[0]), p(k + 1, r[1]), p(k, r[1])], c, true);
        }
    };

    for s in [-1.0, 1.0] {
        // แนวเสา: สันใน แถบสี สลัก และท่อเดินสาย
        let col = |t: f32, k: f32| {
            let (y0, y1, y2) = (-0.62, 0.25, 1.06);
            let (x, y) = if t < 0.5 {
                (0.90 + 0.085 * t * 2.0, y0 + (y1 - y0) * t * 2.0)
            } else {
                (0.985 - 0.185 * (t - 0.5) * 2.0, y1 + (y2 - y1) * (t - 0.5) * 2.0)
            };
            (s * (x + k), y)
        };
        const N: usize = 44;
        for i in 0..N {
            let (t, u) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            let bar = |k0: f32, k1: f32, d: f32| {
                let q = [col(t, k0), col(u, k0), col(u, k1), col(t, k1)];
                q.map(|q| at(q.0, q.1, d))
            };
            f.quad(bar(0.004, 0.0075, 0.992), trim, true);
            f.quad(bar(0.020, 0.0235, 0.985), dark, true);
            f.quad(bar(0.0245, 0.029, 0.975), steel, true);
            f.quad(bar(0.0295, 0.0325, 0.985), dark, true);
            if i % 4 == 2 {
                let q = col(t, 0.0135);
                disc(f, q.0, q.1, 0.0062, 0.985, steel, true);
                disc(f, q.0, q.1, 0.0028, 0.982, dark, true);
            }
            if i % 11 == 5 {
                let q = col(t, 0.027);
                slab(f, q.0, q.1, 0.0085, 0.013, 0.965, 0.99, mid);
            }
        }
        // ราวจับบนเสา
        let (lo, hi) = (col(0.2, 0.012), col(0.36, 0.012));
        beam(f, at(lo.0, lo.1, 0.94), at(hi.0, hi.1, 0.94), 0.0055, trim);
        for q in [lo, hi] {
            beam(f, at(q.0, q.1, 0.94), at(q.0, q.1, 1.0), 0.0055, steel);
        }

        // จอตั้งของมือถือมีปุ่มบังส่วนล่างทั้งแถบ ไม่ต้องมีแท่นข้างกับมาตรวัด
        if upright(tan) {
            continue;
        }
        // แท่นข้าง: กรอบจอ จอ ปุ่ม และลูกบิด
        let (sx, sy, hw, hh) = SCREENS[usize::from(s > 0.0)];
        slab(f, sx, sy, hw + 0.016, hh + 0.022, 0.86, 1.0, mid);
        slab(f, sx, sy, hw + 0.006, hh + 0.009, 0.852, 0.86, dark);
        let glass = a(mix([0.012, 0.02, 0.028], look.light, 0.055), 1.0);
        f.quad([(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|q| at(sx + q.0, sy + q.1, 0.85)), glass, false);
        for q in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            disc(f, sx + q.0 * (hw + 0.011), sy + q.1 * (hh + 0.0155), 0.0048, 0.856, steel, true);
        }
        for k in 0..6 {
            let x = sx - s * (hw + 0.034);
            let y = sy + hh - 0.012 - k as f32 * 0.034;
            slab(f, x, y, 0.0085, 0.011, 0.872, 0.9, mid);
            let c = [look.light, look.accent, [0.3, 0.9, 0.5], look.light, [1.0, 0.75, 0.25], look.light][k];
            f.quad(
                [(-0.0055, -0.0065), (0.0055, -0.0065), (0.0055, 0.0065), (-0.0055, 0.0065)]
                    .map(|q| at(x + q.0, y + q.1, 0.87)),
                lamp(c, if k % 3 == 1 { 0.25 } else { 0.6 }),
                false,
            );
        }

        // มาตรวัดเข็มบนขอบแผง
        for (k, r, down) in [(0.742, 0.036, 0.0), (0.742, 0.036, 0.098)] {
            let (x, y) = (s * k, -0.70 - 0.09 * (k * 1.05).powi(2) - 0.066 - down);
            ring(f, x, y, [r, r * 1.2], 0.925, steel);
            disc(f, x, y, r, 0.93, [0.02, 0.022, 0.026, 1.0], true);
            for j in 0..11 {
                let v = -0.7 + j as f32 / 10.0 * 4.54;
                let q = |r: f32, t: f32| at(x + (v + t).cos() * r * squash, y + (v + t).sin() * r, 0.924);
                let c = if j < 2 { a([0.9, 0.3, 0.2], 1.0) } else { [0.62, 0.64, 0.66, 1.0] };
                f.quad([q(r * 0.74, -0.03), q(r * 0.92, -0.03), q(r * 0.92, 0.03), q(r * 0.74, 0.03)], c, false);
            }
        }
        // ช่องลมบนขอบแผง
        for k in 0..9 {
            let x = s * (0.20 + k as f32 * 0.021);
            let y = -0.70 - 0.09 * (x * 1.05).powi(2) - 0.017;
            slab(f, x, y, 0.0072, 0.0085, 0.972, 1.0, dark);
        }
        // เงาสะท้อนจางๆ บนกระจก
        for (x, k, c) in [(0.30, 0.055, 0.016), (0.40, 0.018, 0.024)] {
            let c = [0.6, 0.72, 0.9, c];
            let z = [0.0; 3];
            let clear = a(z, 0.0);
            let q = [(x, 0.95, c), (x + k, 0.95, c), (x + k + 0.34, 0.1, clear), (x + 0.34, 0.1, clear)];
            let p = q.map(|q| (at(s * q.0, q.1, 0.98), q.2));
            for i in [0, 1, 2, 0, 2, 3] {
                f.tris.push(Vertex { pos: p[i].0, normal: Vec3::ZERO, color: p[i].1 });
            }
        }
    }

    // แผงเหนือศีรษะ: สวิตช์โยกกับไฟสถานะ
    for k in 0..46 {
        let x = -0.78 + 1.56 * (k as f32 + 0.5) / 46.0;
        if k % 8 == 7 {
            slab(f, x, 0.982, 0.0025, 0.017, 0.975, 1.0, trim);
            continue;
        }
        slab(f, x, 0.985, 0.0065, 0.0105, 0.985, 1.0, dark);
        let up = if k * 7 % 5 < 3 { 0.0045 } else { -0.0045 };
        beam(f, at(x, 0.985, 0.985), at(x, 0.985 + up, 0.955), 0.0022, steel);
        if k % 2 == 0 {
            let c = [look.light, [0.35, 0.95, 0.5], [1.0, 0.72, 0.25]][k / 2 % 3];
            f.quad(
                [(-0.0035, -0.002), (0.0035, -0.002), (0.0035, 0.002), (-0.0035, 0.002)]
                    .map(|q| at(x + q.0, 0.966 + q.1, 0.98)),
                lamp(c, 0.7),
                false,
            );
        }
    }
    // เครื่องฉายภาพบนกระจกกับเข็มทิศตั้งกลางแผง
    let y = -0.70;
    slab(f, 0.0, y - 0.004, 0.062, 0.014, 0.962, 1.03, mid);
    slab(f, 0.0, y + 0.0125, 0.05, 0.0035, 0.97, 1.02, dark);
    f.quad(
        [
            at(-0.04, y + 0.016, 0.975),
            at(0.04, y + 0.016, 0.975),
            at(0.04, y + 0.016, 1.01),
            at(-0.04, y + 0.016, 1.01),
        ],
        lamp(look.light, 0.45),
        false,
    );
    for x in [-0.055, 0.055] {
        disc(f, x, y - 0.004, 0.005, 0.958, steel, true);
    }
}

/// ภาพเคลื่อนไหวบนจอสองข้าง: เรดาร์กับกราฟเครื่องยนต์ `power` คือคันเร่ง 0–1 จอตั้งไม่มีแท่นข้างจึงว่าง
pub fn screens(tan: Vec2, look: &Look, t: f32, power: f32) -> Frame {
    let mut f = Frame::default();
    if upright(tan) {
        return f;
    }
    let (w, h) = (tan.x, tan.y);
    let d = 0.845;
    let c = |k: f32| a(mix(look.light, WHITE, 0.15), k);
    let warm = |k: f32| a(look.accent, k);
    let (sx, sy, hw, hh) = SCREENS[0];
    let at = |x: f32, y: f32| vec3(x * w * d, y * h * d, -d);
    let squash = (h / w).min(1.6);
    // เรดาร์
    let r = (hh * 0.86).min(hw * 0.9 / squash);
    let polar = |v: f32, k: f32| at(sx + v.cos() * r * k * squash, sy + v.sin() * r * k);
    for k in [0.34, 0.67, 1.0] {
        for i in 0..36 {
            let v = |i: usize| i as f32 / 36.0 * TAU;
            f.line(polar(v(i), k), polar(v(i + 1), k), c(0.4), 1.0);
        }
    }
    for i in 0..4 {
        let v = i as f32 * PI * 0.5;
        f.line(polar(v, 0.08), polar(v, 1.0), c(0.22), 1.0);
    }
    let sweep = -t * 1.3;
    for k in 0..16 {
        f.line(polar(0.0, 0.0), polar(sweep + k as f32 * 0.035, 1.0), c(0.5 * (1.0 - k as f32 / 16.0)), 1.4);
    }
    for (v, k) in [(0.7f32, 0.55), (2.3, 0.82), (4.0, 0.38), (5.2, 0.74)] {
        let age = (sweep - v).rem_euclid(TAU) / TAU;
        let q = |x: f32, y: f32| polar(v, k) + vec3(x * h, y * h, 0.0);
        let fade = 0.25 + 0.75 * age;
        f.line(q(-0.004, 0.0), q(0.004, 0.0), warm(fade), 2.4);
        f.line(q(0.0, -0.004), q(0.0, 0.004), warm(fade), 2.4);
    }
    // กราฟแรงขับกับแท่งอุณหภูมิ
    let (sx, sy, hw, hh) = SCREENS[1];
    let p = |u: f32, v: f32| at(sx - hw * 0.9 + 1.8 * hw * u, sy - hh * 0.88 + 1.76 * hh * v);
    for i in 0..=4 {
        let v = 0.44 + 0.14 * i as f32;
        f.line(p(0.0, v), p(1.0, v), c(0.14), 1.0);
    }
    let wave = |u: f32| {
        let q = u * 13.0 - t * (1.6 + 3.0 * power);
        0.72 + (0.04 + 0.13 * power) * (q.sin() + 0.45 * (q * 2.7 + 1.0).sin())
    };
    for i in 0..40 {
        let (u, v) = (i as f32 / 40.0, (i + 1) as f32 / 40.0);
        f.line(p(u, wave(u)), p(v, wave(v)), c(0.9), 1.6);
    }
    for i in 0..12 {
        let u = (i as f32 + 0.5) / 12.0;
        let tall = 0.06 + 0.26 * (0.25 + 0.75 * power) * (0.6 + 0.4 * (t * 1.7 + i as f32 * 1.9).sin());
        f.line(p(u, 0.03), p(u, 0.03 + tall), if tall > 0.24 { warm(0.9) } else { c(0.65) }, 4.0);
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
    // ตัวถังสิบเหลี่ยม: บานเกล็ดระบายความร้อนกับช่องอุปกรณ์รอบตัว
    for k in 0..10 {
        let w = (k as f32 + 0.5) / 10.0 * TAU;
        let out = vec3(0.0, w.cos(), w.sin());
        let face = Quat::from_rotation_arc(Vec3::Y, out);
        for j in 0..4 {
            let x = -0.66 + 0.13 * j as f32;
            f.cuboid(
                (Vec3::X * x + out * 0.87) * m,
                vec3(0.045, 0.02, 0.2) * m,
                face,
                if k % 3 == 0 { FOIL } else { HULL },
            );
        }
        beam(&mut f, (Vec3::X * -0.76 + out * 0.88) * m, (Vec3::X * -0.2 + out * 0.88) * m, 0.018 * m, grey);
    }
    // ซี่เสริมหลังจานกับขอบจาน
    for k in 0..24 {
        let w = k as f32 / 24.0 * TAU;
        let rib = |x: f32, r: f32| vec3(x, w.cos() * r, w.sin() * r) * m;
        beam(&mut f, rib(0.08, 0.7), rib(0.36, 1.36), 0.014 * m, grey);
        beam(&mut f, rib(0.36, 1.36), rib(0.69, 1.86), 0.012 * m, grey);
        let v = (k + 1) as f32 / 24.0 * TAU;
        beam(&mut f, rib(0.72, 1.86), vec3(0.72, v.cos() * 1.86, v.sin() * 1.86) * m, 0.016 * m, HULL);
    }
    // แขนวัดสนามแม่เหล็กเป็นโครงถัก
    let mast = |t: f32, s: f32| vec3(-0.5 - 2.0 * t, 0.8 + 11.8 * t, s * 0.13 * (1.0 - 0.6 * t)) * m;
    for k in 0..26 {
        let (t, u) = (k as f32 / 26.0, (k + 1) as f32 / 26.0);
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        beam(&mut f, mast(t, s), mast(u, -s), 0.009 * m, HULL);
        for s in [-1.0, 1.0] {
            beam(&mut f, mast(t, s), mast(u, s), 0.008 * m, grey);
        }
    }
    // กล้องสองตัวบนแท่นหมุน กับครีบของเครื่องกำเนิดไฟฟ้า
    for (y, r) in [(0.42, 0.13), (0.72, 0.09)] {
        lathe(
            &mut f,
            to_x,
            vec3(-0.62, y, -3.1) * m,
            &[(0.0, r * m), (0.34 * m, r * m), (0.36 * m, r * 0.8 * m)],
            16,
            DARK,
        );
        lathe(
            &mut f,
            to_x,
            vec3(-0.62, y, -3.1) * m,
            &[(0.3 * m, 0.0), (0.3 * m, r * 0.8 * m)],
            16,
            [0.2, 0.3, 0.42, 1.0],
        );
    }
    for k in 0..3 {
        for j in 0..6 {
            let w = j as f32 / 6.0 * TAU;
            let c = vec3(-0.8, 0.0, 2.2 + 0.6 * k as f32) + vec3(w.cos(), w.sin(), 0.0) * 0.25;
            f.cuboid(c * m, vec3(0.1, 0.012, 0.19) * m, Quat::from_rotation_z(w), grey);
        }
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
    // ขอบกระจกทุกบาน โครงหลังกระจก และรอยพับของแผ่นบังแดด
    for q in -2i32..=2 {
        for r in -2i32..=2 {
            if (q + r).abs() > 2 || (q == 0 && r == 0) {
                continue;
            }
            let (a, b) = (1.34 * (q as f32 * 0.866), 1.34 * (r as f32 + q as f32 * 0.5));
            let mid = center + vec3(a, 0.028 * (a * a + b * b), b);
            for k in 0..6 {
                let v = |k: usize| {
                    let w = k as f32 * PI / 3.0;
                    mid + vec3(w.cos() * 0.75, 0.012, w.sin() * 0.75)
                };
                beam(&mut f, v(k) * m, v(k + 1) * m, 0.022 * m, [0.42, 0.33, 0.14, 1.0]);
            }
            beam(&mut f, (mid - Vec3::Y * 0.02) * m, (center + vec3(a * 0.5, -0.8, b * 0.5)) * m, 0.05 * m, DARK);
        }
    }
    for k in 0..6 {
        let rim = [(10.5, 0.0), (4.0, 6.6), (-5.0, 7.1), (-10.5, 0.0), (-5.0, -7.1), (4.0, -6.6)][k];
        let end = vec3(0.0, rim.0, rim.1);
        beam(&mut f, vec3(-0.16, 0.0, 0.0) * m, (end - Vec3::X * 0.04) * m, 0.05 * m, grey);
        beam(&mut f, (end - Vec3::X * 0.1) * m, (end + Vec3::X * 1.32) * m, 0.07 * m, grey);
        for j in 1..5 {
            let next = [(4.0, 6.6), (-5.0, 7.1), (-10.5, 0.0), (-5.0, -7.1), (4.0, -6.6), (10.5, 0.0)][k];
            let (t, side) = (j as f32 / 5.0, vec3(0.0, next.0, next.1));
            beam(
                &mut f,
                (end * t - Vec3::X * 0.09) * m,
                (side * t - Vec3::X * 0.09) * m,
                0.018 * m,
                [0.55, 0.52, 0.6, 1.0],
            );
        }
    }
    // รอยตะเข็บและรอยพับบนด้านโดนแดด
    let rim = [(10.5, 0.0), (4.0, 6.6), (-5.0, 7.1), (-10.5, 0.0), (-5.0, -7.1), (4.0, -6.6)];
    let sunny = |y: f32, z: f32| vec3(1.215, y * 0.88, z * 0.88) * m;
    for k in 0..6 {
        let (p, q) = (rim[k], rim[(k + 1) % 6]);
        beam(&mut f, vec3(1.1, 0.0, 0.0) * m, sunny(p.0, p.1), 0.03 * m, [0.5, 0.4, 0.48, 1.0]);
        for j in 1..12 {
            let t = j as f32 / 12.0;
            let c = if j % 3 == 0 { [0.56, 0.45, 0.54, 1.0] } else { [0.88, 0.76, 0.86, 1.0] };
            beam(
                &mut f,
                sunny(p.0 * t, p.1 * t),
                sunny(q.0 * t, q.1 * t),
                if j % 3 == 0 { 0.035 } else { 0.012 } * m,
                c,
            );
        }
        for j in 1..5 {
            let t = j as f32 / 5.0;
            let (y, z) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
            beam(&mut f, sunny(y * 0.18, z * 0.18), sunny(y, z), 0.01 * m, [0.62, 0.5, 0.6, 1.0]);
        }
    }
    // แผงเซลล์แสงอาทิตย์ จานส่งสัญญาณ และแผ่นกันโมเมนตัมที่ด้านโดนแดด
    for k in 0..5 {
        f.cuboid(
            vec3(1.9 + 0.1 * k as f32, -1.9 - 1.15 * k as f32, 0.0) * m,
            vec3(0.03, 0.55, 1.1) * m,
            Quat::IDENTITY,
            [0.1, 0.13, 0.32, 1.0],
        );
        for j in 0..5 {
            let z = -1.0 + 0.5 * j as f32;
            f.cuboid(
                vec3(1.94 + 0.1 * k as f32, -1.9 - 1.15 * k as f32, z) * m,
                vec3(0.03, 0.55, 0.012) * m,
                Quat::IDENTITY,
                grey,
            );
        }
    }
    let to_x = Quat::from_rotation_arc(Vec3::Z, Vec3::X);
    lathe(
        &mut f,
        to_x,
        vec3(2.7, 0.9, 0.0) * m,
        &[(0.0, 0.05 * m), (0.1 * m, 0.4 * m), (0.26 * m, 0.62 * m)],
        24,
        HULL,
    );
    beam(&mut f, vec3(2.5, 0.9, 0.0) * m, vec3(3.1, 0.9, 0.0) * m, 0.03 * m, grey);
    // ส่วนยื่นหน้ากระจกที่เก็บแสงเข้าเครื่องมือวัด
    f.cone(center * m, (center + Vec3::Y * 1.9) * m, 0.42 * m, 0.2 * m, DARK);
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
