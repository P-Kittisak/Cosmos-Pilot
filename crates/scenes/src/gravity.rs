//! วงโคจร แรงโน้มถ่วง หลุมดำ และสัมพัทธภาพ

use crate::cloud::{CloudKind, Rng};
use crate::frame::*;
use crate::kepler::eccentric_anomaly;
use crate::{Scene, cam, choice, num, sci, slider, toggle};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "kepler" => kepler(),
        "resonance" => resonance(),
        "lagrange" => lagrange(),
        "roche" => roche(),
        "tidal-lock" => tidal_lock(),
        "black-hole" => black_hole(),
        "agn" => agn(),
        "spaghetti" => spaghetti(),
        "hawking" => hawking(),
        "gw" => merger(false),
        "kilonova" => merger(true),
        "lensing" => lensing(),
        "wormhole" => wormhole(),
        "time-dilation" => time_dilation(),
        "spacetime" => spacetime(),
        _ => return None,
    })
}

fn kepler() -> Scene {
    let params = vec![slider("ความรี", 0.0, 0.9, 0.5, 0.01, ""), slider("กึ่งแกนเอก", 0.4, 5.2, 1.0, 0.1, "au")];
    Scene::new(cam(0.0, 58.0, 9.5), params, |f, c| {
        let (e, au) = (c.p[0], c.p[1]);
        let s = 2.6;
        f.light = Vec3::ZERO;
        let period = au.powf(1.5);
        let at = |ea: f32| vec3(s * (ea.cos() - e), 0.0, -s * (1.0 - e * e).sqrt() * ea.sin());
        let pos = |m: f32| at(eccentric_anomaly(f64::from(m), f64::from(e)) as f32);
        f.star(Vec3::ZERO, 0.25, [1.0, 0.78, 0.4]);
        let orbit: Vec<Vec3> = (0..=140).map(|i| at(i as f32 / 140.0 * TAU)).collect();
        f.path(&orbit, a(CYAN, 0.55), 1.6);
        // กฎข้อ 2: เวลาเท่ากันกวาดพื้นที่เท่ากัน
        for k in 0..12 {
            let m0 = k as f32 / 12.0 * TAU;
            let col = if k % 2 == 0 { AMBER } else { BLUE };
            for i in 0..10 {
                let m = m0 + i as f32 / 120.0 * TAU;
                f.tri([Vec3::ZERO, pos(m), pos(m + TAU / 120.0)], a(col, 0.17), false);
            }
        }
        let m = c.t * 0.55 / period.max(0.3);
        let p = pos(m);
        f.sphere(p, 0.13, Mat::Earth);
        let v = (pos(m + 0.01) - p).normalize();
        let r = p.length() / s;
        let speed = 29.78 * ((2.0 / r - 1.0) / au).sqrt();
        f.arrow(p, p + v * 0.045 * speed * au.sqrt(), GREEN, 2.2);
        f.line(Vec3::ZERO, p, a(WHITE, 0.4), 1.2);
        f.dot(vec3(-2.0 * s * e, 0.0, 0.0), 0.12, a(GREY, 0.8));
        f.anchor("sun", Vec3::Y * 0.25);
        f.anchor("peri", at(0.0));
        f.anchor("apo", at(PI));
        f.anchor("focus", vec3(-2.0 * s * e, 0.0, 0.0));
        f.anchor("planet", p + Vec3::Y * 0.13);
        f.read("คาบ (กฎข้อ 3)", format!("{} ปี", num(period, 2)));
        f.read("ระยะขณะนี้", format!("{} au", num(r * au, 2)));
        f.read("ความเร็วขณะนี้", format!("{} กม./วินาที", num(speed, 1)));
    })
}

fn resonance() -> Scene {
    Scene::new(
        cam(0.0, 52.0, 9.5),
        vec![slider("ความเร็ว", 0.2, 3.0, 1.0, 0.1, "เท่า")],
        |f, c| {
            f.light = vec3(60.0, 20.0, 40.0);
            f.sphere(Vec3::ZERO, 0.7, Mat::Tex { name: "jupiter", tint: [1.0; 3], lon0: -180.0 })
                .rot(Quat::from_rotation_y(c.t * 0.4));
            let t = c.t * c.p[0] * 0.9;
            // ความสัมพันธ์ลาปลาส λ1 - 3λ2 + 2λ3 = 180°
            let l3 = t * 0.25;
            let l2 = t * 0.5;
            let l1 = 3.0 * l2 - 2.0 * l3 + PI;
            for (key, name, slug, r, w, tex, size) in [
                ("io", "ไอโอ", "io", 1.5, l1, "io", 0.13),
                ("europa", "ยูโรปา", "europa", 2.39, l2, "europa", 0.115),
                ("ganymede", "แกนีมีด", "ganymede", 3.8, l3, "ganymede", 0.19),
            ] {
                f.circle(Vec3::ZERO, Quat::IDENTITY, r, a(GREY, 0.4), 1.2);
                let p = polar(r, w);
                let trail: Vec<Vec3> = (0..=30).map(|i| polar(r, w - (30 - i) as f32 * 0.03)).collect();
                f.trail(&trail, AMBER, 2.2);
                f.sphere(p, size, Mat::Tex { name: tex, tint: [1.0; 3], lon0: -180.0 });
                f.link(p + Vec3::Y * size, name, slug);
                f.anchor(key, p);
                f.line(polar(0.75, w), p, a(CYAN, 0.18), 1.0);
            }
            let angle = (l1 - 3.0 * l2 + 2.0 * l3).rem_euclid(TAU).to_degrees();
            f.read("λ₁ − 3λ₂ + 2λ₃", format!("{}°", num(angle, 0)));
            f.read("รอบที่โคจรแล้ว", format!("{} : {} : {}", num(l1 / TAU, 0), num(l2 / TAU, 0), num(l3 / TAU, 0)));
        },
    )
}

/// ตำแหน่งจุด L1 ถึง L5 ในกรอบหมุน ระยะระหว่างมวลเท่ากับ 1 และ `mu` คือสัดส่วนมวลก้อนเล็ก
pub fn lagrange_points(mu: f64) -> [(f64, f64); 5] {
    let force = |x: f64| {
        let (d1, d2) = (x + mu, x - 1.0 + mu);
        x - (1.0 - mu) * d1 / d1.abs().powi(3) - mu * d2 / d2.abs().powi(3)
    };
    let root = |mut lo: f64, mut hi: f64| {
        let up = force(hi) > force(lo);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if (force(mid) > 0.0) == up { hi = mid } else { lo = mid }
        }
        0.5 * (lo + hi)
    };
    let h = 3f64.sqrt() / 2.0;
    [
        (root(-mu + 1e-3, 1.0 - mu - 1e-6), 0.0),
        (root(1.0 - mu + 1e-6, 2.0), 0.0),
        (root(-2.0, -mu - 1e-3), 0.0),
        (0.5 - mu, h),
        (0.5 - mu, -h),
    ]
}

fn lagrange() -> Scene {
    let params = vec![slider("สัดส่วนมวลก้อนเล็ก", 0.002, 0.12, 0.03, 0.001, ""), toggle("ผิวศักย์", true)];
    Scene::new(cam(0.0, 46.0, 10.0), params, |f, c| {
        let mu = c.p[0];
        let s = 2.7;
        let pot = move |x: f32, y: f32| {
            let r1 = ((x + mu).powi(2) + y * y).sqrt().max(0.02);
            let r2 = ((x - 1.0 + mu).powi(2) + y * y).sqrt().max(0.02);
            -(1.0 - mu) / r1 - mu / r2 - 0.5 * (x * x + y * y)
        };
        let height = move |x: f32, y: f32| ((pot(x, y) + 1.5) * 1.5).clamp(-1.7, 0.4);
        let at = move |x: f32, y: f32, lift: f32| vec3(x * s, height(x, y) + lift, -y * s);
        if c.on(1) {
            f.surface(
                52,
                move |u, v| {
                    let r = 0.05 + 1.5 * u;
                    let (x, y) = (r * (v * TAU).cos(), r * (v * TAU).sin());
                    let h = height(x, y);
                    (at(x, y, 0.0), a(mix(BLUE, AMBER, (h + 1.2) / 1.3), 0.11))
                },
                0.13,
            );
        }
        let turn = c.t * 0.3;
        f.star(at(-mu, 0.0, 0.0) + Vec3::Y * 1.4, 0.3, [1.0, 0.78, 0.4]);
        f.light = vec3(-mu * s, 0.0, 0.0);
        f.ambient = 0.2;
        f.sphere(at(1.0 - mu, 0.0, 0.0) + Vec3::Y * 1.1, 0.14, Mat::Earth).rot(Quat::from_rotation_y(turn));
        f.anchor("small", at(1.0 - mu, 0.0, 0.0) + Vec3::Y * 1.25);
        for (i, (x, y)) in lagrange_points(f64::from(mu)).into_iter().enumerate() {
            let p = at(x as f32, y as f32, 0.12);
            let col = if i < 3 { RED } else { GREEN };
            f.dot(p, 0.26, a(col, 1.0));
            f.label(p + Vec3::Y * 0.1, format!("L{}", i + 1));
            f.anchor(format!("L{}", i + 1), p);
            if i >= 3 {
                let mut r = Rng::new(i as u32);
                for _ in 0..60 {
                    let w = r.f() * TAU + turn;
                    let d = 0.16 * r.f().sqrt();
                    let q = (x as f32 + d * w.cos(), y as f32 + 1.6 * d * w.sin());
                    f.dot(at(q.0, q.1, 0.06), 0.05, a([0.85, 0.75, 0.6], 0.8));
                }
            }
        }
        f.read(
            "L4 และ L5",
            if mu < 0.03852 {
                "เสถียร"
            } else {
                "ไม่เสถียร (มวลก้อนเล็กเกิน 3.85%)"
            },
        );
    })
}

fn roche() -> Scene {
    let params = vec![
        slider("ระยะจากศูนย์กลางดาว", 1.3, 4.5, 2.2, 0.05, "รัศมีดาว"),
        slider("ความหนาแน่นดวงจันทร์", 0.5, 3.5, 1.0, 0.1, "กรัม/ซม.³"),
    ];
    let mut held: Option<(f32, f32, f32)> = None;
    Scene::new(cam(20.0, 34.0, 10.0), params, move |f, c| {
        let (d, rho) = (c.p[0], c.p[1]);
        // ขีดจำกัดของวัตถุเหลวรอบดาวเสาร์ (0.687 กรัม/ซม.³)
        let limit = 2.44 * (0.687 / rho).powf(1.0 / 3.0);
        // ขีดจำกัดเริ่มนับใหม่เมื่อผู้ใช้เปลี่ยนค่า
        let since = match held {
            Some((hd, hr, t)) if hd == d && hr == rho => t,
            _ => {
                held = Some((d, rho, c.t));
                c.t
            }
        };
        let broken = d < limit;
        let age = if broken { ((c.t - since) / 14.0).clamp(0.0, 1.0) } else { 0.0 };
        f.light = vec3(60.0, 25.0, 45.0);
        f.sphere(Vec3::ZERO, 1.0, Mat::Tex { name: "saturn", tint: [1.0; 3], lon0: -180.0 })
            .scale(vec3(1.0, 0.9, 1.0))
            .rot(Quat::from_rotation_y(c.t * 0.2));
        f.circle(Vec3::ZERO, Quat::IDENTITY, limit, a(RED, 0.9), 2.0);
        f.ring(Vec3::ZERO, Quat::IDENTITY, 1.0, limit, RingKind::Zone(RED), 0.13);
        let w = c.t * 0.9 * d.powf(-1.5);
        let mut r = Rng::new(6);
        for _ in 0..1500 {
            let off = r.dir() * r.f().cbrt() * 0.26;
            let rr = d + off.x * (1.0 + 0.9 * age);
            // ชิ้นที่ใกล้กว่าโคจรเร็วกว่า ก้อนจึงยืดเป็นวง
            let shear = off.z / d + age * age * (r.f() * 2.0 - 1.0) * PI * 1.05;
            let p = polar(rr, w - shear) + Vec3::Y * off.y * (1.0 - 0.9 * age);
            f.dot(p, 0.055, a(mix([0.85, 0.8, 0.72], [0.95, 0.85, 0.65], age), 0.8));
        }
        if !broken {
            let stretch = 1.0 + 0.5 * (limit / d).powi(3);
            f.sphere(polar(d, w), 0.26, Mat::Rock([0.8, 0.76, 0.7], [0.55, 0.5, 0.46]))
                .scale(vec3(stretch, 1.0, 1.0))
                .rot(Quat::from_rotation_y(w));
        }
        f.anchor("moon", polar(d, w) + Vec3::Y * 0.28);
        f.anchor("limit", polar(limit, 0.9));
        f.anchor("planet", vec3(0.0, 0.9, 0.0));
        f.read("ขีดจำกัดโรช", format!("{} รัศมีดาว", num(limit, 2)));
        f.read("ผล", if broken { "แตกเป็นวงแหวน" } else { "ยังเกาะกันได้" });
    })
}

fn tidal_lock() -> Scene {
    Scene::new(
        cam(0.0, 58.0, 9.0),
        vec![choice("หมุนต่อโคจร", &["1 : 1 (ดวงจันทร์)", "3 : 2 (ดาวพุธ)", "ยังไม่ล็อก"])],
        |f, c| {
            let ratio = [1.0, 1.5, 3.7][c.pick(0).min(2)];
            let mercury = c.pick(0) == 1;
            f.light = if mercury { Vec3::ZERO } else { vec3(70.0, 20.0, 10.0) };
            if mercury {
                f.star(Vec3::ZERO, 0.5, [1.0, 0.78, 0.4]);
            } else {
                f.sphere(Vec3::ZERO, 0.75, Mat::Earth).rot(Quat::from_rotation_y(c.t * 0.8));
            }
            let w = c.t * 0.28;
            let r = 3.0;
            f.circle(Vec3::ZERO, Quat::IDENTITY, r, a(GREY, 0.45), 1.2);
            let name = if mercury { "mercury" } else { "moon" };
            let mat = Mat::Tex { name, tint: [1.0; 3], lon0: -180.0 };
            for i in 0..8 {
                // ภาพซ้อนตามรอยโคจร ให้เห็นว่าหน้าเดิมหันไปทางไหน
                let q = i as f32 / 8.0 * TAU;
                let p = polar(r, q);
                let d = polar(0.3, q * ratio + PI);
                f.arrow(p, p + d, a(AMBER, 0.4)[..3].try_into().unwrap_or(AMBER), 1.2);
            }
            let p = polar(r, w);
            f.sphere(p, 0.42, mat).rot(Quat::from_rotation_y(w * ratio + PI));
            let face = polar(1.0, w * ratio + PI);
            f.line(p + face * 0.42, p + face * 0.85, a(RED, 1.0), 3.0);
            f.dot(p + face * 0.85, 0.16, a(RED, 1.0));
            f.anchor("moon", p + Vec3::Y * 0.42);
            f.anchor("face", p + face * 0.85);
            f.anchor("planet", Vec3::Y * 0.75);
            let toward = face.dot(-p.normalize());
            f.read(
                "ด้านที่ปักธง",
                if toward > 0.5 {
                    "หันเข้าหาดาวหลัก"
                } else if toward < -0.5 {
                    "หันออก"
                } else {
                    "หันด้านข้าง"
                },
            );
        },
    )
}

fn black_hole() -> Scene {
    let params = vec![
        slider("ความสว่างจานพอกพูน", 0.0, 1.5, 1.0, 0.05, ""),
        toggle("ลำแสงดอปเปลอร์", true),
        slider("มวล", 1.0, 10.0, 6.6, 0.1, "log M☉"),
    ];
    let mut camera = cam(20.0, 9.0, 15.0).fit(1.3);
    camera.near = 3.2;
    camera.far = 45.0;
    Scene::new(camera, params, |f, c| {
        f.backdrop = Backdrop::Hole { disk: c.p[0], beaming: c.on(1), source: None, mass: 1.0 };
        f.anchor("horizon", Vec3::ZERO);
        f.anchor("photon", vec3(0.0, 2.6, 0.0));
        f.anchor("isco", polar(3.0, 5.2));
        f.anchor("disk", polar(7.5, 4.3));
        f.anchor("over", vec3(0.0, 4.6, 0.0));
        let m = 10f32.powf(c.p[2]);
        let km = 2.953 * m;
        f.read(
            "รัศมีขอบฟ้าเหตุการณ์",
            if km > 1.0e7 { format!("{} au", sci(km / 1.496e8)) } else { format!("{} กม.", sci(km)) },
        );
        // คาบโคจรที่ ISCO = 2π·6^1.5·GM/c³
        let sec = TAU * 6f32.powf(1.5) * 4.925e-6 * m;
        f.read(
            "คาบโคจรวงในสุด",
            if sec > 7200.0 {
                format!("{} ชม.", sci(sec / 3600.0))
            } else if sec > 1.0 {
                format!("{} วินาที", sci(sec))
            } else {
                format!("{} มิลลิวินาที", sci(sec * 1000.0))
            },
        );
    })
}

fn agn() -> Scene {
    let params = vec![toggle("วงแหวนฝุ่น", true), slider("กำลังลำพุ่ง", 0.0, 1.0, 0.8, 0.05, "")];
    Scene::new(cam(30.0, 22.0, 9.5), params, |f, c| {
        f.sphere(Vec3::ZERO, 0.17, Mat::Glow([0.0, 0.0, 0.0]));
        f.circle(Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, (c.eye).normalize()), 0.2, a([1.0, 0.85, 0.6], 1.0), 2.5);
        f.ring(Vec3::ZERO, Quat::from_rotation_y(c.t * 0.3), 0.24, 1.7, RingKind::Hot([1.0, 0.72, 0.42]), 1.0);
        f.glow(Vec3::ZERO, 2.6, [1.0, 0.8, 0.55], 0.6);
        let mut r = Rng::new(12);
        // กลุ่มเมฆโคจรเร็วที่ให้เส้นสเปกตรัมกว้าง
        for _ in 0..180 {
            let d = 0.9 + 0.9 * r.f();
            let q = Quat::from_rotation_z(0.8 * r.gauss()) * Quat::from_rotation_x(0.8 * r.gauss());
            f.dot(q * polar(d, r.f() * TAU + c.t * 0.8 * d.powf(-1.5)), 0.08, [0.75, 0.85, 1.0, 0.6]);
        }
        if c.on(0) {
            for _ in 0..2600 {
                let w = r.f() * TAU + c.t * 0.04;
                let (q, k) = (r.f() * TAU, 0.72 * r.f().sqrt());
                let p = polar(3.0 + k * q.cos(), w) + Vec3::Y * k * q.sin();
                f.dot(p, 0.16, [0.72, 0.36, 0.2, 0.14]);
            }
        }
        for i in 0..(1300.0 * c.p[1]) as usize {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let age = (r.f() + c.t * 0.14).fract();
            let lobe = smooth(0.68, 1.0, age);
            let w = 0.03 + 0.1 * age + 0.7 * lobe;
            let swirl = age * 16.0 - c.t * 2.0;
            let p = vec3(
                r.gauss() * w + 0.06 * swirl.cos() * age,
                s * (0.2 + 5.2 * age),
                r.gauss() * w + 0.06 * swirl.sin() * age,
            );
            f.dot(p, 0.06 + 0.2 * lobe, a([0.5, 0.68, 1.0], 0.42 - 0.3 * age));
        }
        f.anchor("bh", Vec3::Y * 0.2);
        f.anchor("disk", polar(1.1, 5.4));
        f.anchor("blr", vec3(-0.9, 0.9, 0.4));
        f.anchor("torus", polar(3.2, 5.0) + Vec3::Y * 0.6);
        f.anchor("jet", Vec3::Y * 2.6);
        f.anchor("lobe", Vec3::Y * 4.9);
        let look = (c.eye.y.abs() / c.eye.length()).asin().to_degrees();
        f.read(
            "มุมมองนี้จะเรียกว่า",
            if look > 75.0 {
                "เบลซาร์ (มองลงลำพุ่ง)"
            } else if look > 25.0 {
                "ควอซาร์ / เซย์เฟิร์ตชนิด 1"
            } else {
                "เซย์เฟิร์ตชนิด 2 (ฝุ่นบังแกน)"
            },
        );
    })
}

fn spaghetti() -> Scene {
    Scene::new(
        cam(0.0, 12.0, 10.0).fit(1.5),
        vec![slider("มวลหลุมดำ", 0.5, 10.0, 1.0, 0.1, "log M☉")],
        |f, c| {
            let hole = vec3(-3.0, 0.0, 0.0);
            f.sphere(hole, 0.8, Mat::Glow([0.0; 3]));
            f.circle(hole, Quat::from_rotation_arc(Vec3::Y, (c.eye - hole).normalize()), 0.83, a(AMBER, 0.9), 2.2);
            f.glow(hole, 3.4, AMBER, 0.25);
            f.surface(
                26,
                |u, v| {
                    let r = 0.8 + 6.0 * u;
                    let w = v * TAU;
                    (hole + polar(r, w) - Vec3::Y * (0.9 + 1.7 / r), a(VIOLET, 0.05 * (1.0 - u)))
                },
                0.09,
            );
            let k = c.cycle(11.0);
            let d = 6.4 * (1.0 - k).powf(0.67).max(0.0) + 0.6;
            // แรงไทดัลแปรผกผันกำลังสามของระยะ ค่าคงที่เลือกตามมวลหลุมดำ
            let m = 10f32.powf(c.p[0]);
            let mild = smooth(7.0, 2.0, c.p[0]);
            let g = (1.6 * mild / d.powi(3) * 6.0).min(5.0);
            let n = 15;
            for i in 0..n {
                let u = i as f32 / (n - 1) as f32 - 0.5;
                let len = 0.8 * (1.0 + g);
                let p = hole + Vec3::X * (d + 0.2 + u * len + len * 0.5);
                let thin = 1.0 / (1.0 + g).sqrt();
                let r = 0.17 * thin * (1.0 - (u * 1.7).powi(2) * 0.6);
                f.sphere(p, r.max(0.02), Mat::Flat(mix(CYAN, RED, (g / 4.0).min(1.0))));
                if i == 0 {
                    f.anchor("feet", p);
                }
                if i == n - 1 {
                    f.anchor("head", p);
                }
            }
            f.arrow(
                hole + Vec3::X * (d + 0.2) + Vec3::Y * 0.5,
                hole + Vec3::X * (d - 0.7).max(0.9) + Vec3::Y * 0.5,
                RED,
                2.4,
            );
            f.anchor("horizon", hole + Vec3::Y * 0.8);
            // ผลต่างความเร่งหัวถึงเท้า 2 ม. ที่ขอบฟ้า = c⁶·L / (4G²M²)
            let tide = 1.03e10 * 2.0 / (m * m) / 9.81;
            f.read("แรงดึงหัว-เท้าที่ขอบฟ้า", format!("~{} g", sci(tide)));
            f.read(
                "ผล",
                if tide > 10.0 {
                    "ถูกยืดก่อนถึงขอบฟ้า"
                } else {
                    "ข้ามขอบฟ้าได้โดยไม่รู้สึก"
                },
            );
        },
    )
}

fn hawking() -> Scene {
    Scene::new(
        cam(10.0, 14.0, 7.0),
        vec![slider("มวลหลุมดำ", 9.0, 36.0, 11.0, 0.5, "log กก.")],
        |f, c| {
            f.sphere(Vec3::ZERO, 1.2, Mat::Glow([0.0; 3]));
            f.circle(Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, c.eye.normalize()), 1.23, a(WHITE, 0.8), 1.8);
            f.glow(Vec3::ZERO, 4.4, VIOLET, 0.25);
            let mut r = Rng::new(3);
            for i in 0..70 {
                let born = r.f();
                let k = (c.t * 0.22 + born).fract();
                let d = r.dir();
                let side = d.any_orthonormal_vector() * 0.08;
                let base = d * 1.28;
                if k < 0.25 {
                    let q = k / 0.25;
                    f.dot(base + side * q, 0.08, a(CYAN, q));
                    f.dot(base - side * q, 0.08, a(RED, q));
                } else {
                    let q = (k - 0.25) / 0.75;
                    f.dot(base + side + d * q * 2.6, 0.09, a(CYAN, 1.0 - q));
                    let back = (1.0 - q * 3.0).max(0.0);
                    f.dot(base - side - d * 0.35 * (1.0 - back), 0.08, a(RED, back));
                }
                if i == 0 {
                    f.anchor("pair", base * 1.05);
                }
            }
            f.anchor("horizon", Vec3::Y * 1.2);
            f.anchor("out", vec3(2.0, 1.2, 0.6));
            let lg = c.p[0];
            // T = 1.227e23 / M เคลวิน, อายุ = 8.41e-17 M³ วินาที
            let t = 10f32.powf(23.089 - lg);
            let years = -16.075 + 3.0 * lg - 7.499;
            f.read("อุณหภูมิฮอว์คิง", format!("{} K", sci(t)));
            f.read(
                "เวลาระเหยหมด",
                if years < 0.0 {
                    format!("{} วินาที", sci(10f32.powf(-16.075 + 3.0 * lg)))
                } else {
                    format!("~{} ปี", crate::pow10(10f32.powf(years.fract()), years.floor() as i32))
                },
            );
            f.read(
                "เทียบได้กับ",
                match lg {
                    x if x < 14.0 => "ภูเขาลูกเล็กลงไป",
                    x if x < 21.0 => "ดาวเคราะห์น้อย",
                    x if x < 26.0 => "ดวงจันทร์ถึงดาวเคราะห์",
                    x if x < 33.0 => "ดาวฤกษ์",
                    _ => "หลุมดำมวลยวดยิ่ง",
                },
            );
        },
    )
}

/// คู่วัตถุหมุนเข้าหากันจนรวม: หลุมดำ (คลื่นความโน้มถ่วง) หรือดาวนิวตรอน (กิโลโนวา)
fn merger(neutron: bool) -> Scene {
    let params = if neutron {
        vec![slider("มุมมองจากแกนลำพุ่ง", 0.0, 90.0, 30.0, 1.0, "°")]
    } else {
        vec![slider("มวลก้อนที่ 1", 5.0, 100.0, 36.0, 1.0, "M☉"), slider("มวลก้อนที่ 2", 5.0, 100.0, 29.0, 1.0, "M☉")]
    };
    Scene::new(cam(15.0, 32.0, 11.0).fit(1.2), params, move |f, c| {
        let k = c.cycle(18.0);
        let (m1, m2) = if neutron { (1.4, 1.3) } else { (c.p[0], c.p[1]) };
        let end = 0.62;
        // ระยะห่างลดตาม (เวลาที่เหลือ)^(1/4) มุมสะสมตาม (เวลาที่เหลือ)^(5/8)
        let left = (1.0 - k / end).max(0.0);
        let sep = 2.6 * left.powf(0.25);
        let w = -46.0 * left.powf(0.625);
        let size = |m: f32| if neutron { 0.2 } else { 0.2 + 0.4 * m / (m1 + m2) };
        let total = m1 + m2;
        let sheet = -1.5;
        // ผิวกาลอวกาศ: คลื่นก้นหอยสองแขนวิ่งออกด้วยความเร็วคงที่
        let amp = if k < end { 0.09 + 0.22 * (1.0 - left).powi(3) } else { 0.36 * (-(k - end) * 9.0).exp() };
        f.surface(
            54,
            |u, v| {
                let r = 0.15 + 6.8 * u;
                let q = v * TAU;
                let past = (k - r * 0.012).max(0.0);
                let l = (1.0 - past / end).max(0.0);
                let phase = 2.0 * (q - (-46.0 * l.powf(0.625)));
                let well = -0.75 / (r + 0.55);
                let h = amp * phase.cos() / (1.0 + 0.35 * r) * smooth(0.3, 1.4, r);
                (polar(r, q) + Vec3::Y * (sheet + well + h), a(mix(BLUE, CYAN, 0.5 + h * 3.0), 0.09 * (1.2 - u)))
            },
            0.2,
        );
        if k < end {
            for (m, s, key) in [(m1, 1.0, "a"), (m2, -1.0, "b")] {
                let p = polar(sep * (total - m) / total * s, w);
                if neutron {
                    f.star(p, size(m), [0.72, 0.86, 1.0]);
                } else {
                    f.sphere(p, size(m), Mat::Glow([0.0; 3]));
                    f.circle(
                        p,
                        Quat::from_rotation_arc(Vec3::Y, (c.eye - p).normalize()),
                        size(m) * 1.06,
                        a(AMBER, 0.9),
                        2.0,
                    );
                    f.glow(p, size(m) * 5.0, AMBER, 0.22);
                }
                f.anchor(key, p + Vec3::Y * size(m));
            }
        } else {
            let q = (k - end) / (1.0 - end);
            f.anchor("a", Vec3::Y * 0.4);
            f.anchor("b", Vec3::Y * 0.4);
            if neutron {
                let mut r = Rng::new(170);
                for _ in 0..1700 {
                    // ส่วนขั้วน้ำเงินนิวตรอนน้อยกว่า ส่วนศูนย์สูตรแดงอุดมธาตุหนัก
                    let d = r.dir();
                    let pole = d.y.abs();
                    let col = mix([1.0, 0.32, 0.18], [0.45, 0.65, 1.0], smooth(0.35, 0.8, pole) * (1.0 - q * 0.7));
                    f.dot(d * (0.35 + 3.4 * q) * (0.65 + 0.35 * r.f()), 0.09 + 0.16 * q, a(col, 0.5 * (1.0 - q * 0.8)));
                }
                for s in [1.0, -1.0] {
                    f.cone_fade(
                        Vec3::Y * s * 0.2,
                        Vec3::Y * s * (1.0 + 5.0 * q.min(0.7)),
                        0.03,
                        0.45,
                        a(VIOLET, 0.7 * (1.0 - q)),
                        a(VIOLET, 0.0),
                    );
                }
                f.glow(Vec3::ZERO, 5.0, WHITE, (1.0 - q * 5.0).max(0.0));
            } else {
                f.sphere(Vec3::ZERO, 0.62, Mat::Glow([0.0; 3]));
                f.circle(Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, c.eye.normalize()), 0.66, a(AMBER, 0.9), 2.4);
                f.glow(Vec3::ZERO, 3.4, AMBER, 0.3);
            }
        }
        f.anchor("wave", polar(4.6, 0.8) + Vec3::Y * sheet);
        f.anchor("jet", Vec3::Y * 2.6);
        f.anchor("ejecta", vec3(1.4, 0.15, 0.7));
        if neutron {
            f.read(
                "จะเห็นแฟลชรังสีแกมมาไหม",
                if c.p[0] < 15.0 {
                    "เห็น อยู่ในแนวลำพุ่ง"
                } else if c.p[0] < 40.0 {
                    "จาง เห็นจากด้านข้าง (แบบ GW170817)"
                } else {
                    "ไม่เห็น เหลือแสงกิโลโนวา"
                },
            );
        } else {
            // พลังงานที่แผ่ออก ~ 5% ของมวลรวมเมื่อมวลใกล้กัน
            let eta = m1 * m2 / (total * total);
            let lost = 0.2 * eta * total;
            let chirp = (m1 * m2).powf(0.6) / total.powf(0.2);
            f.read("มวลเชิร์ป", format!("{} M☉", num(chirp, 1)));
            f.read("หลุมดำหลังรวม", format!("~{} M☉", num(total - lost, 0)));
            f.read("มวลที่กลายเป็นคลื่น", format!("~{} M☉", num(lost, 1)));
            // ความถี่ที่ ISCO ของมวลรวม
            f.read("ความถี่ช่วงท้าย", format!("~{} Hz", num(4400.0 / total, 0)));
        }
    })
}

fn lensing() -> Scene {
    let params = vec![slider("เยื้องแนว", -6.0, 6.0, 0.6, 0.1, ""), slider("มวลเลนส์", 0.2, 1.6, 1.0, 0.05, "เท่า")];
    let mut camera = cam(0.0, 0.0, 34.0);
    camera.near = 14.0;
    camera.far = 70.0;
    Scene::new(camera, params, |f, c| {
        let m = c.p[1];
        let dir = vec3(c.p[0] * 0.035, 0.012, -1.0).normalize();
        f.backdrop = Backdrop::Hole { disk: 0.0, beaming: false, source: Some(dir), mass: m };
        // รัศมีวงแหวนไอน์สไตน์เมื่อแหล่งอยู่ไกลมาก: b² ≈ 2 r_s D
        let ring = (2.0 * m * c.eye.length()).sqrt();
        f.anchor("lens", Vec3::ZERO);
        f.anchor("ring", vec3(ring * 0.707, ring * 0.707, 0.0));
        f.anchor("source", vec3(c.p[0] * 0.6, -ring - 1.2, 0.0));
        f.read("รัศมีวงแหวนไอน์สไตน์", format!("{} เท่าของรัศมีชวาร์ซชิลด์", num(ring / m, 1)));
        f.read(
            "ภาพที่เห็น",
            if c.p[0].abs() < 0.5 {
                "วงแหวนไอน์สไตน์"
            } else if c.p[0].abs() < 3.5 {
                "ส่วนโค้งและภาพซ้อน"
            } else {
                "บิดเบี้ยวเล็กน้อย"
            },
        );
    })
}

fn wormhole() -> Scene {
    Scene::new(cam(25.0, 16.0, 9.0), vec![slider("รัศมีคอ", 0.3, 1.4, 0.7, 0.05, "")], |f, c| {
        let b = c.p[0];
        // ผิวฝังของรูหนอน Morris-Thorne: r² = b² + l²
        let at = move |l: f32, w: f32| {
            let r = (b * b + l * l).sqrt();
            let z = b * (l / b).asinh();
            polar(r, w) + Vec3::Y * z * 1.1
        };
        f.surface(
            48,
            |u, v| {
                let l = (u * 2.0 - 1.0) * 3.6;
                (at(l, v * TAU), a(mix(VIOLET, CYAN, u), 0.10))
            },
            0.24,
        );
        let l = 3.5 * (c.t * 0.35).sin();
        let w = c.t * 0.5;
        let pts: Vec<Vec3> = (0..=40)
            .map(|i| {
                let t = c.t - (40 - i) as f32 * 0.045;
                at(3.5 * (t * 0.35).sin(), t * 0.5)
            })
            .collect();
        f.trail(&pts, AMBER, 3.0);
        f.dot(at(l, w), 0.3, a(WHITE, 1.0));
        f.circle(Vec3::ZERO, Quat::IDENTITY, b, a(RED, 0.9), 2.4);
        f.cloud(
            CloudKind::Field { r: 1.0, count: 500, seed: 3 },
            Mat4::from_scale_rotation_translation(vec3(5.0, 0.7, 5.0), Quat::IDENTITY, Vec3::Y * 3.0),
            0.7,
            0.0,
        );
        f.cloud(
            CloudKind::Field { r: 1.0, count: 500, seed: 4 },
            Mat4::from_scale_rotation_translation(vec3(5.0, 0.7, 5.0), Quat::IDENTITY, Vec3::Y * -3.0),
            0.7,
            0.0,
        );
        f.anchor("throat", polar(b, 0.4));
        f.anchor("mouth-a", at(3.2, 0.9));
        f.anchor("mouth-b", at(-3.2, 0.9));
        f.anchor("traveler", at(l, w));
        f.read(
            "ผู้เดินทางอยู่",
            if l > 0.4 {
                "ฝั่ง A"
            } else if l < -0.4 {
                "ฝั่ง B"
            } else {
                "ในคอรูหนอน"
            },
        );
    })
}

fn time_dilation() -> Scene {
    let params = vec![
        slider("ความเร็ว", 0.0, 0.995, 0.8, 0.005, "c"),
        choice("ชนิด", &["ความเร็ว (สัมพัทธภาพพิเศษ)", "แรงโน้มถ่วง (สัมพัทธภาพทั่วไป)"]),
    ];
    let mut own = 0.0f32;
    let mut last = 0.0f32;
    Scene::new(cam(0.0, 14.0, 9.0), params, move |f, c| {
        let v = c.p[0];
        let g = 1.0 / (1.0 - v * v).sqrt();
        own += (c.t - last).max(0.0) / g;
        last = c.t;
        f.light = vec3(20.0, 40.0, 60.0);
        f.ambient = 0.3;
        let gravity = c.pick(1) == 1;
        let bounce = |t: f32| {
            let k = (t * 0.55).fract();
            1.0 - (k * 2.0 - 1.0).abs()
        };
        let clock = |x: f32, t: f32, col: Rgb, trail: Option<f32>, f: &mut Frame| {
            for y in [-1.05, 1.05] {
                f.cuboid(vec3(x, y, 0.0), vec3(0.6, 0.05, 0.6), Quat::IDENTITY, a([0.7, 0.75, 0.85], 1.0));
            }
            let p = vec3(x, -1.0 + 2.0 * bounce(t), 0.0);
            f.dot(p, 0.36, a(col, 1.0));
            if let Some(slope) = trail {
                let pts: Vec<Vec3> = (0..=60)
                    .map(|i| {
                        let back = (60 - i) as f32 * 0.03;
                        vec3(x - back * slope, -1.0 + 2.0 * bounce(t - back / g), 0.0)
                    })
                    .collect();
                f.trail(&pts, col, 2.4);
            }
            let hand = Quat::from_rotation_z(-t * 1.2) * Vec3::Y * 0.42;
            let dial = vec3(x, 1.95, 0.0);
            f.circle(dial, Quat::from_rotation_x(PI / 2.0), 0.5, a(col, 0.9), 2.0);
            f.line(dial, dial + hand, a(WHITE, 1.0), 2.4);
        };
        clock(-2.2, c.t, CYAN, None, f);
        clock(2.0, own, AMBER, (!gravity).then_some(1.6 * v), f);
        if gravity {
            f.sphere(vec3(2.0, -2.9, 0.0), 1.35, Mat::Glow([0.0; 3]));
            f.circle(
                vec3(2.0, -2.9, 0.0),
                Quat::from_rotation_arc(Vec3::Y, (c.eye - vec3(2.0, -2.9, 0.0)).normalize()),
                1.38,
                a(AMBER, 0.8),
                2.0,
            );
        }
        f.anchor("rest", vec3(-2.2, 1.15, 0.0));
        f.anchor("moving", vec3(2.0, 1.15, 0.0));
        f.anchor("photon", vec3(2.0, -1.0 + 2.0 * bounce(own), 0.0));
        f.read("ตัวคูณเวลา γ", num(g, 3));
        f.read("นาฬิกาซ้าย : ขวา", format!("{} : {} วินาที", num(c.t, 1), num(own, 1)));
        if gravity {
            // 1/γ² = 1 - rs/r เมื่อความเร็วหลุดพ้นที่ระยะ r เท่ากับ v
            f.read(
                "เทียบเท่าอยู่ที่ระยะ",
                if v < 0.01 {
                    "ไกลจากหลุมดำมาก".into()
                } else {
                    format!("{} rₛ จากศูนย์กลาง", num(1.0 / (v * v), 2))
                },
            );
        } else {
            f.read("1 ปีบนยาน", format!("{} ปีบนโลก", num(g, 2)));
        }
    })
}

fn spacetime() -> Scene {
    let params = vec![slider("มวลศูนย์กลาง", 0.1, 2.0, 1.0, 0.05, "เท่า"), toggle("ลำแสง", true)];
    Scene::new(cam(20.0, 30.0, 10.5), params, |f, c| {
        let m = c.p[0];
        let depth = move |r: f32| -1.9 * m / (r + 0.75);
        f.surface(
            44,
            |u, v| {
                let (x, z) = ((u - 0.5) * 10.0, (v - 0.5) * 10.0);
                let r = (x * x + z * z).sqrt();
                let y = depth(r);
                (vec3(x, y, z), a(mix(CYAN, VIOLET, -y / 2.4), 0.05))
            },
            0.24,
        );
        f.light = vec3(20.0, 60.0, 40.0);
        f.star(Vec3::Y * (depth(0.0) + 0.55 + 0.35 * m), 0.4 + 0.12 * m, [1.0, 0.78, 0.4]);
        // วงโคจรวงรีที่จุดใกล้สุดเลื่อนไปทุกรอบ ตามผลของสัมพัทธภาพทั่วไป (ขยายให้เห็น)
        let orbit = |t: f32| {
            let w = t * 1.1 * m.sqrt();
            let r = 2.7 / (1.0 + 0.35 * (w * (1.0 - 0.06 * m)).cos());
            polar(r, w) + Vec3::Y * (depth(r) + 0.13)
        };
        let pts: Vec<Vec3> = (0..=420).map(|i| orbit(c.t - (420 - i) as f32 * 0.05)).collect();
        f.trail(&pts, GREEN, 2.0);
        f.sphere(orbit(c.t), 0.15, Mat::Earth);
        f.anchor("orbit", orbit(c.t));
        f.anchor("mass", Vec3::Y * (depth(0.0) + 1.0 + 0.5 * m));
        if c.on(1) {
            for z0 in [-1.5f32, -2.4, -3.4] {
                let mut p = vec3(-5.0, 0.0, z0);
                let mut v = Vec3::X;
                let mut pts = vec![];
                for _ in 0..110 {
                    pts.push(vec3(p.x, depth(p.length()) + 0.06, p.z));
                    let r = p.length().max(0.5);
                    v = (v - p / r.powi(3) * 0.22 * m * 0.1).normalize();
                    p += v * 0.1;
                    if p.x.abs() > 5.05 || p.z.abs() > 5.0 {
                        break;
                    }
                }
                f.path(&pts, a(AMBER, 0.55), 1.8);
                let i = ((c.t * 26.0 + z0 * 20.0).rem_euclid(110.0) as usize).min(pts.len() - 1);
                f.dot(pts[i], 0.2, a(WHITE, 1.0));
                if z0 == -1.5 {
                    f.anchor("light", pts[pts.len() / 2]);
                }
            }
        } else {
            f.anchor("light", vec3(0.0, depth(1.5), -1.5));
        }
        // มุมเบนแสงเฉียดผิวดวงอาทิตย์ 1.75 พิลิปดา แปรตามมวล
        f.read("แสงเฉียดผิวเบน", format!("{} พิลิปดา", num(1.75 * m, 2)));
    })
}
