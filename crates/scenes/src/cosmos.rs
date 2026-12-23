//! เอกภพทั้งก้อน และการกำเนิดระบบดาวเคราะห์

use crate::cloud::{CloudKind, Galaxy, Rng, web_nodes};
use crate::frame::*;
use crate::{Scene, cam, choice, num, slider, toggle};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "big-bang" => big_bang(),
        "inflation" => inflation(),
        "cmb" => cmb(),
        "expansion" => expansion(),
        "dark-matter" => dark_matter(),
        "fate" => fate(),
        "web" => web(),
        "planet-formation" => planet_formation(),
        "giant-impact" => giant_impact(),
        _ => return None,
    })
}

fn big_bang() -> Scene {
    Scene::new(
        cam(-22.0, 16.0, 11.5).fit(1.6),
        vec![slider("เลื่อนเวลา", 0.0, 1.0, 1.0, 0.01, "")],
        |f, c| {
            // แกน x คือเวลา (สเกลไม่สม่ำเสมอ) ความกว้างคือขนาดเอกภพ
            let r = |u: f32| {
                if u < 0.08 {
                    0.02 + 0.75 * smooth(0.0, 0.08, u)
                } else {
                    0.77 + 0.95 * (u - 0.08).powf(0.66) + 0.55 * smooth(0.72, 1.0, u)
                }
            };
            let x = |u: f32| -4.8 + 9.6 * u;
            let now = c.p[0].max(0.02);
            f.surface(
                56,
                |u, v| {
                    let u = u * now;
                    let w = v * TAU;
                    let glow = if u < 0.1 {
                        [1.0, 0.9, 0.75]
                    } else {
                        mix([1.0, 0.55, 0.3], [0.3, 0.45, 0.95], (u - 0.1) * 3.0)
                    };
                    (vec3(x(u), r(u) * w.cos(), r(u) * w.sin()), a(glow, if u < 0.12 { 0.2 } else { 0.045 }))
                },
                0.12,
            );
            f.glow(vec3(x(0.0), 0.0, 0.0), 1.6, WHITE, 0.9);
            let mut rng = Rng::new(138);
            for i in 0..1500 {
                let u = rng.f();
                let d = rng.f().sqrt() * 0.93;
                let w = rng.f() * TAU + c.t * 0.02;
                if u > now || (0.22..0.34).contains(&u) && i % 9 != 0 {
                    continue; // ยุคมืดแทบไม่มีแสง
                }
                let p = vec3(x(u), r(u) * d * w.cos(), r(u) * d * w.sin());
                let (size, col) = if u < 0.22 {
                    (0.07, [1.0, 0.75, 0.5])
                } else if u < 0.45 {
                    (0.05, [0.65, 0.8, 1.0])
                } else {
                    (0.09, mix([0.8, 0.85, 1.0], [1.0, 0.85, 0.6], rng.f()))
                };
                f.dot(p, size, a(col, 0.7));
            }
            for (key, u, name) in [
                ("inflation", 0.05, "การพองตัว"),
                ("nucleo", 0.12, "3 นาที"),
                ("cmb", 0.21, "380,000 ปี"),
                ("dark", 0.28, "ยุคมืด"),
                ("first", 0.37, "ดาวดวงแรก"),
                ("galaxies", 0.58, "กาแล็กซีเติบโต"),
                ("accel", 0.8, "ขยายตัวเร่ง"),
                ("now", 1.0, "ปัจจุบัน"),
            ] {
                f.circle(
                    vec3(x(u), 0.0, 0.0),
                    Quat::from_rotation_z(PI / 2.0),
                    r(u),
                    a(if u <= now { AMBER } else { GREY }, if u <= now { 0.7 } else { 0.15 }),
                    1.5,
                );
                f.label(vec3(x(u), -r(u) - 0.2, 0.0), name);
                f.anchor(key, vec3(x(u), r(u), 0.0));
            }
            const AGES: [(f32, &str); 9] = [
                (0.04, "น้อยกว่า 10⁻³² วินาที"),
                (0.1, "1 วินาทีแรก"),
                (0.17, "3 ถึง 20 นาที"),
                (0.25, "~380,000 ปี"),
                (0.34, "~100 ล้านปี"),
                (0.45, "~400 ล้านปี"),
                (0.7, "~3 พันล้านปี"),
                (0.97, "~9 พันล้านปี"),
                (2.0, "13.8 พันล้านปี"),
            ];
            f.read("เวลาหลังบิกแบง", AGES.iter().find(|g| now < g.0).map_or("", |g| g.1));
        },
    )
}

fn inflation() -> Scene {
    Scene::new(cam(25.0, 24.0, 9.0), vec![slider("จำนวน e-fold", 0.0, 60.0, 20.0, 1.0, "")], |f, c| {
        let n = c.p[0];
        let k = n / 60.0;
        // ผิวที่ขยายดูแบนลงเรื่อยๆ พร้อมริ้วความผันผวนควอนตัมที่ถูกยืด
        let curve = 1.1 * (1.0 - k).powi(2);
        let wave = 5.5 / (1.0 + 7.0 * k);
        f.surface(
            60,
            |u, v| {
                let (x, z) = ((u - 0.5) * 8.0, (v - 0.5) * 8.0);
                let r2 = x * x + z * z;
                let mut h = 0.0;
                for i in 0..5 {
                    let q = i as f32 * 1.9 + 0.7;
                    let g = wave * (0.6 + 0.35 * i as f32);
                    h += ((x * q.cos() + z * q.sin()) * g + q * 5.0 + c.t * 0.5 * (1.0 - k)).sin() * 0.05;
                }
                let y = -curve * r2 * 0.12 + h * (0.5 + 1.1 * k);
                (vec3(x, y, z), a(mix(BLUE, AMBER, 0.5 + h * 4.0), 0.2 * smooth(17.0, 6.0, r2)))
            },
            0.13,
        );
        // ขอบเขตที่สังเกตได้ (ขนาดฮับเบิล) แทบคงที่ระหว่างการพองตัว
        f.circle(Vec3::Y * 0.25, Quat::IDENTITY, 1.0, a(CYAN, 0.95), 2.4);
        f.anchor("horizon", vec3(1.0, 0.25, 0.0));
        f.anchor("ripple", vec3(-1.8, 0.15, 1.2));
        f.anchor("flat", vec3(0.0, 0.1, 0.0));
        f.read(
            "ขยายไปแล้ว",
            if n < 1.0 {
                "1 เท่า".into()
            } else {
                format!(
                    "{} เท่า",
                    crate::pow10(
                        10f32.powf((n * std::f32::consts::LOG10_E).fract()),
                        (n * std::f32::consts::LOG10_E) as i32
                    )
                )
            },
        );
        f.read("พอแก้ปัญหาขอบฟ้าไหม", if n >= 50.0 { "พอ (ต้องการราว 50–60)" } else { "ยังไม่พอ" });
    })
}

fn cmb() -> Scene {
    let mut camera = cam(30.0, 12.0, 7.0);
    camera.near = 0.2;
    Scene::new(camera, vec![], |f, c| {
        f.sphere(Vec3::ZERO, 2.0, Mat::Cmb).rot(Quat::from_rotation_y(c.t * 0.04));
        f.anchor("spots", vec3(0.75, 0.7, 1.72));
        f.anchor("surface", vec3(-1.35, 0.5, 1.4));
        f.anchor("scale", vec3(1.6, -0.6, 1.05));
        f.read("อุณหภูมิเฉลี่ย", "2.7255 K");
        f.read("ความต่างของสี", "ราว ±0.0002 K");
    })
}

fn expansion() -> Scene {
    let params = vec![slider("ค่าคงที่ฮับเบิล", 50.0, 90.0, 70.0, 0.5, "กม./วินาที/Mpc"), toggle("ลูกศรความเร็ว", true)];
    Scene::new(cam(25.0, 22.0, 10.0), params, |f, c| {
        let k = c.cycle(14.0);
        let grow = 0.55 + 0.75 * k * c.p[0] / 70.0;
        let mut r = Rng::new(29);
        for i in 0..150 {
            let base = r.dir() * r.f().cbrt() * 3.6;
            let p = base * grow;
            let v = base.length() / 3.6;
            f.glow(p, 0.3, mix([0.7, 0.85, 1.0], [1.0, 0.32, 0.2], v), 0.95);
            if c.on(1) && i % 4 == 0 {
                f.arrow(p, p + base * 0.24 * c.p[0] / 70.0, mix(CYAN, RED, v), 1.4);
            }
            if i == 7 {
                f.anchor("far", p);
            }
        }
        f.dot(Vec3::ZERO, 0.4, a(AMBER, 1.0));
        f.label(Vec3::Y * 0.2, "เรา");
        f.anchor("us", Vec3::ZERO);
        for (d, name) in [(1.2, "1"), (2.4, "2"), (3.6, "3")] {
            f.circle(Vec3::ZERO, Quat::IDENTITY, d * grow, a(GREY, 0.3), 1.0);
            f.label(polar(d * grow, 0.6), format!("ระยะ {name}"));
        }
        f.anchor("grid", polar(2.4 * grow, 2.2));
        // เวลาฮับเบิล 1/H0 = 977.8 / H0 พันล้านปี
        f.read("เวลาฮับเบิล 1/H₀", format!("{} พันล้านปี", num(977.8 / c.p[0], 1)));
        f.read("กาแล็กซีห่าง 100 Mpc ถอยห่าง", format!("{} กม./วินาที", num(c.p[0] * 100.0, 0)));
        f.read(
            "ค่านี้ตรงกับ",
            match c.p[0] {
                h if (66.5..69.0).contains(&h) => "เอกภพยุคแรก (CMB, BAO)",
                h if (72.0..74.6).contains(&h) => "บันไดระยะทาง (เซเฟอิด)",
                h if (69.0..72.0).contains(&h) => "อยู่ระหว่างสองกลุ่ม",
                _ => "นอกช่วงที่วัดได้",
            },
        );
    })
}

fn dark_matter() -> Scene {
    Scene::new(cam(15.0, 30.0, 10.8).fit(1.15), vec![toggle("สสารมืด", true)], |f, c| {
        let dark = c.on(0);
        // ความเร็วจากมวลที่เห็น: จานเอ็กซ์โพเนนเชียลอย่างง่าย กับฮาโลที่ทำให้เส้นโค้งแบน
        let seen = |r: f32| (r / (r * r + 0.16).powf(0.75) * 0.9).min(1.4);
        let speed =
            move |r: f32| if dark { (seen(r).powi(2) + 0.62 * (r * r / (r * r + 0.5))).sqrt() } else { seen(r) };
        let s = 2.0;
        f.cloud(
            CloudKind::Galaxy(Galaxy { count: 20000, ..Galaxy::SPIRAL }),
            Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(c.t * 0.05), Vec3::ZERO),
            0.55,
            0.0,
        );
        f.glow(Vec3::ZERO, 1.6, [1.0, 0.82, 0.55], 0.5);
        if dark {
            f.sphere(Vec3::ZERO, 3.4, Mat::Ghost([0.45, 0.35, 1.0], 0.5));
            f.cloud(
                CloudKind::Shell { inner: 0.1, outer: 1.0, color: [0.45, 0.35, 1.0], count: 2600, size: 0.09, seed: 7 },
                Mat4::from_scale(Vec3::splat(3.4)),
                0.35,
                0.0,
            );
        }
        let mut r = Rng::new(70);
        for _ in 0..150 {
            let d = 0.25 + 2.0 * r.f();
            f.dot(polar(d, r.f() * TAU + c.t * 0.75 * speed(d) / d), 0.075, a(CYAN, 0.95));
        }
        let at = |r: f32, v: f32| vec3(-2.3 + r * 2.0, 1.4 + v * 1.0, -2.4);
        let curve = |f2: &dyn Fn(f32) -> f32| {
            (0..=60).map(|i| at(i as f32 / 60.0 * 2.3, f2(i as f32 / 60.0 * 2.3))).collect::<Vec<_>>()
        };
        f.path(&curve(&seen), a(AMBER, 0.9), 2.0);
        if dark {
            f.path(&curve(&speed), a(CYAN, 1.0), 2.6);
        }
        f.path(&[at(0.0, 1.35), at(0.0, 0.0), at(2.35, 0.0)], a(GREY, 0.7), 1.2);
        f.label(at(2.3, seen(2.3)), "จากมวลที่เห็น");
        if dark {
            f.label(at(2.3, speed(2.3)), "ที่วัดได้จริง");
        }
        f.label(at(0.0, 1.5), "ความเร็วโคจร");
        f.anchor("curve", at(1.6, 1.12));
        f.anchor("halo", vec3(2.3, 1.3, 1.2));
        f.anchor("stars", polar(2.1, 5.3));
        f.read(
            "แบบจำลอง",
            if dark {
                "ตรงกับที่วัดได้ เส้นโค้งแบน"
            } else {
                "ดาวขอบนอกช้าเกินไป ไม่ตรงของจริง"
            },
        );
    })
}

/// ขนาดเอกภพเทียบวันนี้ `t` เป็นเวลา หน่วย 1/H0 นับจากวันนี้ คืน None เมื่อฉีกขาดหรือยุบแล้ว
fn scale_factor(t: f32, model: usize) -> Option<f32> {
    match model {
        // Λ คงที่ (Ωm = 0.31)
        0 => {
            let (m, l) = (0.31f32, 0.69f32);
            let t0 = 2.0 / (3.0 * l.sqrt()) * (l / m).sqrt().asinh();
            let x = 1.5 * l.sqrt() * (t + t0);
            (x > 0.0).then(|| (m / l).powf(1.0 / 3.0) * x.sinh().powf(2.0 / 3.0))
        }
        // พลังงานแฟนทอม w = -1.5: ฉีกขาดเมื่อ t = 2 / (3|1+w|√ΩΛ)
        1 => {
            if t < 0.0 {
                return scale_factor(t, 0);
            }
            let rip = 2.0 / (3.0 * 0.5 * 0.69f32.sqrt());
            (t < rip * 0.985).then(|| (1.0 - t / rip).powf(-4.0 / 3.0))
        }
        // เอกภพปิดสมมติที่หยุดแล้วยุบกลับ
        _ => {
            let t0 = 0.95f32;
            let end = 4.2f32;
            let x = (t + t0) / end;
            (x > 0.0 && x < 1.0).then(|| (PI * x).sin().powf(0.72) / (PI * t0 / end).sin().powf(0.72))
        }
    }
}

fn fate() -> Scene {
    Scene::new(
        cam(10.0, 14.0, 10.5).fit(1.5),
        vec![choice("พลังงานมืด", &["คงที่: ขยายจนเย็นมืด", "แรงขึ้น: ฉีกขาดครั้งใหญ่", "อ่อนลงจนกลับทิศ: ยุบตัว"])],
        |f, c| {
            let model = c.pick(0).min(2);
            let k = c.cycle(16.0);
            let t = -0.95 + 4.2 * k;
            let size = scale_factor(t, model);
            let hub = vec3(-2.3, 0.3, 0.0);
            let mut r = Rng::new(99);
            let shown = size.unwrap_or(0.0).min(14.0);
            for _ in 0..190 {
                let d = r.dir() * r.f().cbrt();
                let p = d * 0.95 * shown.powf(0.62);
                let fade = 1.0 / (1.0 + 0.35 * (shown - 1.0).max(0.0));
                if size.is_some() && p.length() < 4.5 {
                    f.glow(hub + p, 0.2, mix([1.0, 0.7, 0.45], [0.65, 0.8, 1.0], fade), 0.2 + 0.75 * fade);
                }
            }
            if size.is_none() {
                f.glow(hub, 3.0, if model == 2 { AMBER } else { VIOLET }, 0.6);
            }
            let at = |t: f32, s: f32| vec3(1.2 + (t + 0.95) * 0.85, -1.9 + s * 0.62, 0.0);
            for (m, col) in [(0, CYAN), (1, VIOLET), (2, RED)] {
                let pts: Vec<Vec3> = (0..=150)
                    .filter_map(|i| {
                        let t = -0.95 + 4.2 * i as f32 / 150.0;
                        scale_factor(t, m).filter(|s| *s < 7.0).map(|s| at(t, s))
                    })
                    .collect();
                f.path(&pts, a(col, if m == model { 1.0 } else { 0.25 }), if m == model { 2.8 } else { 1.2 });
            }
            f.path(&[at(-0.95, 7.0), at(-0.95, 0.0), at(3.3, 0.0)], a(GREY, 0.7), 1.2);
            f.label(at(-0.95, 7.3), "ขนาดเอกภพ");
            f.label(at(3.3, -0.35), "เวลา");
            f.dot(at(0.0, 1.0), 0.2, a(AMBER, 1.0));
            f.label(at(0.0, 0.55), "วันนี้");
            if let Some(s) = size {
                f.dot(at(t, s.min(7.0)), 0.26, a(WHITE, 1.0));
            }
            f.anchor("ball", hub + Vec3::Y * 0.9);
            f.anchor("today", at(0.0, 1.0));
            f.anchor("future", at(2.3, 4.6));
            // 1/H0 ≈ 14 พันล้านปี
            f.read("เวลา", format!("{}{} พันล้านปีจากวันนี้", if t > 0.0 { "+" } else { "" }, num(t * 14.0, 1)));
            f.read(
                "ขนาดเทียบวันนี้",
                match (size, model) {
                    (Some(s), _) => format!("{} เท่า", num(s, 2)),
                    (None, 1) => "ฉีกขาดแล้ว".into(),
                    _ => "ยุบรวมเป็นจุด".into(),
                },
            );
        },
    )
}

fn web() -> Scene {
    let mut camera = cam(25.0, 15.0, 8.5);
    camera.near = 0.5;
    Scene::new(
        camera,
        vec![toggle("จุดเชื่อม (กระจุกกาแล็กซี)", true)],
        |f, c| {
            let turn = Quat::from_rotation_y(c.t * 0.03);
            let s = 3.1;
            f.cloud(CloudKind::Web, Mat4::from_scale_rotation_translation(Vec3::splat(s), turn, Vec3::ZERO), 1.0, 0.0);
            let nodes = web_nodes();
            if c.on(0) {
                for p in &nodes {
                    f.glow(turn * *p * s, 0.42, AMBER, 0.6);
                }
            }
            f.anchor("node", turn * nodes[3] * s);
            let near = nodes.iter().skip(1).min_by(|x, y| x.length().total_cmp(&y.length()));
            f.anchor("filament", turn * near.copied().unwrap_or(Vec3::X) * 0.5 * s);
            // ช่องว่าง: จุดที่ห่างจากทุกปมมากที่สุดเท่าที่สุ่มเจอ
            let mut r = Rng::new(2);
            let void = (0..60).map(|_| r.dir() * 0.75 * r.f()).max_by(|x, y| {
                let g = |v: &Vec3| nodes.iter().map(|n| n.distance(*v)).fold(9.0, f32::min);
                g(x).total_cmp(&g(y))
            });
            f.anchor("void", turn * void.unwrap_or(Vec3::Y) * s);
        },
    )
}

fn planet_formation() -> Scene {
    Scene::new(
        cam(20.0, 34.0, 10.0),
        vec![slider("อายุระบบ", 0.0, 100.0, 4.0, 0.5, "ล้านปี")],
        |f, c| {
            let age = c.p[0];
            let grow = smooth(0.2, 8.0, age);
            let gas = 1.0 - smooth(2.0, 9.0, age);
            f.light = Vec3::ZERO;
            f.ambient = 0.08;
            f.star(Vec3::ZERO, 0.24, [1.0, 0.75, 0.42]);
            let snow = 2.0;
            let worlds = [
                (0.75, 0.05, GREY),
                (1.05, 0.08, AMBER),
                (1.4, 0.08, BLUE),
                (1.75, 0.055, RED),
                (2.6, 0.24, [0.9, 0.72, 0.55]),
                (3.4, 0.2, [0.93, 0.82, 0.6]),
                (4.2, 0.13, [0.62, 0.9, 0.95]),
                (4.9, 0.13, [0.4, 0.55, 1.0]),
            ];
            let mut edge = 0.4;
            for (d, size, _) in worlds.into_iter().chain([(5.6, 0.0, GREY)]) {
                // ดาวเคราะห์กวาดช่องว่างในจาน
                let gap = (size * 0.9 + 0.02) * grow;
                let col = if d < snow { [0.95, 0.5, 0.28] } else { [0.55, 0.62, 0.85] };
                f.ring(
                    Vec3::ZERO,
                    Quat::IDENTITY,
                    edge,
                    (d - gap).max(edge + 0.01),
                    RingKind::Hot(col),
                    0.75 * gas + 0.02,
                );
                edge = d + gap;
            }
            let mut r = Rng::new(46);
            for _ in 0..(700.0 + 900.0 * gas) as usize {
                let d = 0.5 + 5.0 * r.f();
                let near = worlds.iter().any(|w| (w.0 - d).abs() < w.1 * 1.3 * grow);
                if near || r.f() > 1.05 - 0.75 * smooth(5.0, 100.0, age) {
                    continue;
                }
                f.dot(
                    polar(d, r.f() * TAU + c.t * 0.5 * d.powf(-1.5)) + Vec3::Y * r.gauss() * 0.04,
                    0.045,
                    [0.9, 0.78, 0.62, 0.7],
                );
            }
            for (i, (d, size, col)) in worlds.into_iter().enumerate() {
                // ดาวเคราะห์ก๊าซต้องโตให้ทันก่อนก๊าซหมด ดาวหินชนรวมกันช้ากว่า
                let k = if d > snow {
                    smooth(0.3, 5.0, age)
                } else {
                    smooth(1.0, 60.0, age).max(0.3 * smooth(0.3, 3.0, age))
                };
                let p = polar(d, c.t * 0.5 * d.powf(-1.5) + i as f32 * 2.3);
                f.sphere(p, (size * k).max(0.012), Mat::Rock(col, col.map(|v| v * 0.6)));
                if i == 4 {
                    f.anchor("giant", p + Vec3::Y * size * k);
                }
                if i == 2 {
                    f.anchor("rocky", p);
                }
            }
            f.circle(Vec3::ZERO, Quat::IDENTITY, snow, a(CYAN, 0.8), 1.8);
            f.anchor("snow", polar(snow, 0.8));
            f.anchor("disk", polar(3.9, 5.4));
            f.anchor("star", Vec3::Y * 0.25);
            f.read(
                "ระยะ",
                match age {
                    x if x < 0.5 => "จานก๊าซและฝุ่น",
                    x if x < 5.0 => "แกนดาวเคราะห์ยักษ์ดูดก๊าซ",
                    x if x < 10.0 => "ก๊าซถูกเป่าหมด",
                    _ => "ดาวเคราะห์หินชนรวมกัน",
                },
            );
        },
    )
}

fn giant_impact() -> Scene {
    Scene::new(
        cam(15.0, 24.0, 9.5),
        vec![slider("ความเร็ว", 0.3, 2.0, 1.0, 0.1, "เท่า")],
        |f, c| {
            let k = (c.t * c.p[0] / 22.0).fract();
            let hit = 0.22;
            f.light = vec3(50.0, 20.0, 50.0);
            f.ambient = 0.12;
            let after = ((k - hit) / (1.0 - hit)).max(0.0);
            let hot = if k < hit { 0.0 } else { 1.0 - 0.5 * after };
            let earth = if k < hit {
                Mat::Rock([0.45, 0.36, 0.3], [0.3, 0.22, 0.18])
            } else {
                Mat::Lava([1.0, 0.36 + 0.2 * hot, 0.12])
            };
            f.sphere(Vec3::ZERO, 1.0, earth).rot(Quat::from_rotation_y(c.t * 0.5));
            if hot > 0.0 {
                f.glow(Vec3::ZERO, 3.6, [1.0, 0.42, 0.15], 0.6 * hot);
            }
            let dir = vec3(1.0, 0.12, -0.35).normalize();
            let contact = vec3(0.98, 0.1, 0.62);
            if k < hit {
                let p = contact + dir * (1.0 - k / hit) * 5.5;
                f.sphere(p, 0.53, Mat::Rock([0.6, 0.35, 0.25], [0.4, 0.2, 0.15]));
                f.label(p + Vec3::Y * 0.55, "เธีย (Theia)");
                f.anchor("theia", p);
            } else {
                f.anchor("theia", contact * 1.1);
                f.glow(contact, 5.0, WHITE, (1.0 - after * 9.0).max(0.0));
                let settle = smooth(0.05, 0.4, after);
                let gather = smooth(0.45, 0.97, after);
                let moon_w = c.t * 0.5;
                let mut r = Rng::new(45);
                for _ in 0..1700 {
                    let d = 1.35 + 1.7 * r.f();
                    let w = r.f() * TAU + c.t * 1.4 * d.powf(-1.5);
                    let orbit = polar(d, w) + Vec3::Y * r.gauss() * 0.05;
                    let burst = contact + (r.dir() + dir * 0.6) * after * 9.0;
                    let mut p = burst.lerp(orbit, settle);
                    let own = r.f();
                    if own < 0.75 {
                        p = p.lerp(polar(2.9, moon_w), gather);
                    }
                    f.dot(p, 0.06, a(mix([1.0, 0.75, 0.4], [0.75, 0.65, 0.58], after), 0.75 * (1.0 - 0.6 * gather)));
                }
                if gather > 0.05 {
                    f.sphere(polar(2.9, moon_w), 0.27 * gather, Mat::Lava([0.9, 0.45, 0.25]));
                    f.label(polar(2.9, moon_w) + Vec3::Y * 0.3, "ดวงจันทร์");
                }
            }
            f.anchor("earth", vec3(-0.6, 0.8, 0.2));
            f.anchor("disk", polar(2.2, 4.6));
            f.read(
                "ช่วง",
                if k < hit {
                    "ก่อนชน"
                } else if after < 0.12 {
                    "ชน"
                } else if after < 0.5 {
                    "เศษหินก่อเป็นจาน"
                } else {
                    "ดวงจันทร์รวมตัว"
                },
            );
        },
    )
}
