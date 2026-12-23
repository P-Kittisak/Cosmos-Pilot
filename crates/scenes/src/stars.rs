//! กำเนิด ชีวิต และจุดจบของดาวฤกษ์

use crate::cloud::{CloudKind, Rng};
use crate::frame::*;
use crate::sky::dipole;
use crate::{Scene, cam, choice, num, sci, slider, toggle};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn build(kind: &str, arg: &str) -> Option<Scene> {
    Some(match kind {
        "star-formation" => formation(),
        "hr" => hr(),
        "red-giant" => red_giant(),
        "planetary-nebula" => nebula(),
        "white-dwarf" => white_dwarf(),
        "supernova-ia" => supernova_ia(),
        "supernova-cc" => supernova_cc(),
        "pulsar" => pulsar(arg == "magnetar"),
        "cepheid" => cepheid(),
        "transit" => transit(),
        "elements" => elements(),
        "fusion" => fusion(),
        _ => return None,
    })
}

fn formation() -> Scene {
    Scene::new(cam(25.0, 24.0, 8.5), vec![slider("ช่วงเวลา", 0.0, 1.0, 0.55, 0.01, "")], |f, c| {
        let k = c.p[0];
        let fall = smooth(0.0, 0.55, k);
        let m = Mat4::from_scale_rotation_translation(
            vec3(3.0 - 2.1 * fall, 2.6 - 2.3 * fall, 3.0 - 2.1 * fall),
            Quat::from_rotation_y(c.t * 0.05 + k * 5.0),
            Vec3::ZERO,
        );
        f.cloud(
            CloudKind::Nebula { a: [1.0, 0.55, 0.32], b: [0.4, 0.35, 0.9], count: 9000, seed: 3 },
            m,
            1.0 - 0.72 * fall,
            0.0,
        );
        let mut r = Rng::new(14);
        for _ in 0..800 {
            let age = (r.f() + c.t * 0.05).fract();
            let d = r.dir() * (3.2 * (1.0 - age) * (1.0 - 0.45 * fall) + 0.15);
            f.dot(
                vec3(d.x, d.y * (1.0 - 0.8 * fall * age), d.z),
                0.045,
                [1.0, 0.7, 0.5, 0.4 * age * (1.0 - smooth(0.75, 1.0, k))],
            );
        }
        let disk = smooth(0.3, 0.6, k);
        if disk > 0.01 {
            f.ring(Vec3::ZERO, Quat::IDENTITY, 0.25, 2.3 * disk, RingKind::Hot([1.0, 0.58, 0.3]), 0.85 * disk);
        }
        let heat = smooth(0.15, 1.0, k);
        f.star(Vec3::ZERO, 0.1 + 0.16 * smooth(0.1, 0.6, k), blackbody(1600.0 + 4200.0 * heat));
        let jet = smooth(0.42, 0.6, k) * (1.0 - smooth(0.85, 1.0, k));
        for i in 0..(700.0 * jet) as usize {
            let age = (r.f() + c.t * 0.25).fract();
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let w = 0.03 + 0.12 * age;
            f.dot(
                vec3(r.gauss() * w, s * (0.2 + 3.4 * age), r.gauss() * w),
                0.05 + 0.1 * age,
                a(CYAN, 0.45 * (1.0 - age)),
            );
        }
        f.anchor("cloud", vec3(1.6 - 0.6 * fall, 0.9 - 0.4 * fall, 0.6));
        f.anchor("disk", polar(1.4, 0.7));
        f.anchor("proto", Vec3::Y * 0.2);
        f.anchor("jet", Vec3::Y * 2.0);
        f.read(
            "ระยะ",
            match k {
                x if x < 0.2 => "เมฆโมเลกุลเย็น ~10 K",
                x if x < 0.45 => "แกนเมฆยุบตัว",
                x if x < 0.8 => "ดาวก่อนเกิดมีจานและลำพุ่ง",
                x if x < 0.95 => "ดาวก่อนลำดับหลัก",
                _ => "จุดฟิวชันไฮโดรเจนในแกน",
            },
        );
    })
}

/// ความสว่าง (เทียบดวงอาทิตย์) ของดาวลำดับหลักมวล m
pub fn luminosity(m: f32) -> f32 {
    match m {
        m if m < 0.43 => 0.23 * m.powf(2.3),
        m if m < 2.0 => m.powi(4),
        m if m < 55.0 => 1.4 * m.powf(3.5),
        _ => 32000.0 * m,
    }
}

pub fn surface_temp(m: f32) -> f32 {
    5772.0 * m.powf(if m < 1.0 { 0.62 } else { 0.54 })
}

fn hr() -> Scene {
    let params = vec![slider("มวลดาว", 0.1, 40.0, 1.0, 0.1, "เท่าดวงอาทิตย์"), toggle("เส้นวิวัฒนาการ", true)];
    Scene::new(cam(0.0, 6.0, 9.5).fit(1.5), params, |f, c| {
        // แกน x: อุณหภูมิ (ร้อนอยู่ซ้ายตามธรรมเนียม) แกน y: ความสว่างแบบลอการิทึม
        let at = |temp: f32, lum: f32| vec3((4.0 - temp.log10()) * 5.6 - 0.2, lum.max(1e-5).log10() * 0.52 - 0.3, 0.0);
        f.light = vec3(0.0, 0.0, 60.0);
        for l in [-4, -2, 0, 2, 4, 6] {
            let y = at(5000.0, 10f32.powi(l)).y;
            f.line(vec3(-3.4, y, 0.0), vec3(3.1, y, 0.0), a(GREY, 0.16), 1.0);
            f.label(
                vec3(3.5, y, 0.0),
                format!(
                    "{} L☉",
                    if l == 0 { "1".into() } else { crate::pow10(1.0, l).trim_start_matches("1.0×").to_string() }
                ),
            );
        }
        for k in [30000.0, 10000.0, 6000.0, 3000.0] {
            let x = at(k, 1.0).x;
            f.line(vec3(x, -2.6, 0.0), vec3(x, 3.0, 0.0), a(GREY, 0.16), 1.0);
            f.label(vec3(x, -2.85, 0.0), format!("{} K", num(k, 0)));
        }
        let mut r = Rng::new(1911);
        let mut put = |f: &mut Frame, temp: f32, lum: f32, size: f32| {
            let p = at(temp, lum) + vec3(r.gauss() * 0.05, r.gauss() * 0.09, r.gauss() * 0.35);
            f.dot(p, size, a(blackbody(temp), 0.85));
        };
        for i in 0..420 {
            let m = 0.1 * (400.0f32).powf((i as f32 / 420.0).powf(1.5));
            put(f, surface_temp(m), luminosity(m), 0.07 + 0.05 * m.log10().max(0.0));
        }
        for i in 0..110 {
            let u = i as f32 / 110.0;
            put(f, 5000.0 - 1500.0 * u, 30.0 * 30f32.powf(u), 0.2);
        }
        for i in 0..40 {
            put(f, 3400.0 + 400.0 * i as f32, 1.2e5, 0.3);
        }
        for i in 0..80 {
            let u = i as f32 / 80.0;
            put(f, 26000.0 - 19000.0 * u, 0.02 * 0.01f32.powf(u), 0.05);
        }
        let m = c.p[0];
        let (t0, l0) = (surface_temp(m), luminosity(m));
        let here = at(t0, l0);
        let rad = l0.sqrt() * (5772.0 / t0).powi(2);
        f.star(here + Vec3::Z * 0.6, (0.1 + 0.07 * rad.log10().max(-0.8)).max(0.05), blackbody(t0));
        f.label(here + vec3(0.0, 0.25, 0.6), format!("{} M☉", num(m, 1)));
        if c.on(1) {
            let track: Vec<(f32, f32)> = if m < 0.5 {
                vec![(t0, l0), (t0 * 1.25, l0 * 4.0), (9000.0, 0.001)]
            } else if m < 8.0 {
                vec![
                    (t0, l0),
                    (4900.0, l0 * 3.0),
                    (3300.0, 2500.0 * m),
                    (4700.0, 60.0 * m),
                    (3000.0, 6000.0 * m),
                    (60000.0, 6000.0 * m),
                    (28000.0, 0.03),
                    (7000.0, 2e-4),
                ]
            } else {
                vec![(t0, l0), (12000.0, l0 * 2.0), (3600.0, l0 * 2.4)]
            };
            let pts: Vec<Vec3> = track.iter().map(|&(t, l)| at(t, l) + Vec3::Z * 0.6).collect();
            f.path(&pts, a(CYAN, 0.65), 2.0);
            let s = c.cycle(14.0) * (pts.len() - 1) as f32;
            let i = (s as usize).min(pts.len() - 2);
            let p = pts[i].lerp(pts[i + 1], s - i as f32);
            f.dot(p, 0.3, a(WHITE, 1.0));
        }
        f.anchor("ms", at(7500.0, 5.0));
        f.anchor("giant", at(4000.0, 300.0));
        f.anchor("super", at(9000.0, 1.2e5));
        f.anchor("wd", at(13000.0, 1.6e-3));
        f.anchor("sun", at(5772.0, 1.0));
        // อายุบนลำดับหลัก ~ 10 พันล้านปี × เชื้อเพลิง ÷ อัตราเผา
        let life = 1e10 * m / l0;
        f.read("อุณหภูมิผิว", format!("~{} K", num(t0, 0)));
        f.read("ความสว่าง", format!("~{} เท่าดวงอาทิตย์", sci(l0)));
        f.read(
            "อายุบนลำดับหลัก",
            if life > 1e9 {
                format!("~{} พันล้านปี", num(life / 1e9, 0))
            } else {
                format!("~{} ล้านปี", num(life / 1e6, 0))
            },
        );
        f.read(
            "จุดจบ",
            if m < 8.0 {
                "ดาวแคระขาว"
            } else if m < 20.0 {
                "ซูเปอร์โนวา เหลือดาวนิวตรอน"
            } else {
                "หลุมดำ (เป็นไปได้มาก)"
            },
        );
    })
}

fn red_giant() -> Scene {
    Scene::new(
        cam(20.0, 30.0, 11.0).fit(1.2),
        vec![slider("เวลานับจากวันนี้", 0.0, 7.7, 7.4, 0.02, "พันล้านปี")],
        |f, c| {
            let k = c.p[0];
            // รัศมีดวงอาทิตย์ (เท่าปัจจุบัน) ตามแบบจำลองของ Schröder & Smith (2008) แบบย่อ
            let r = if k < 5.4 {
                1.0 + 0.1 * k
            } else if k < 7.0 {
                1.55 + 5.0 * (k - 5.4)
            } else {
                9.5 * (256.0f32 / 9.5).powf(smooth(7.0, 7.59, k))
            };
            let shed = smooth(7.59, 7.7, k);
            let au = 2.6;
            let sun_r = (r * 0.00465 * au).max(0.05);
            f.light = Vec3::ZERO;
            let temp = if k < 5.4 { 5772.0 } else { 5772.0 - 3170.0 * smooth(5.4, 7.59, k) };
            let core = sun_r * (1.0 - shed) + 0.05 * shed;
            f.star(Vec3::ZERO, core, if shed > 0.9 { blackbody(30000.0) } else { blackbody(temp) });
            if shed > 0.0 {
                f.cloud(
                    CloudKind::Shell {
                        inner: 0.8,
                        outer: 1.0,
                        color: [1.0, 0.45, 0.35],
                        count: 5000,
                        size: 0.05,
                        seed: 2,
                    },
                    Mat4::from_scale(Vec3::splat(sun_r + 2.4 * shed)),
                    0.5 * (1.0 - 0.5 * shed),
                    0.0,
                );
            }
            // วงโคจรขยายเมื่อดวงอาทิตย์เสียมวล
            let grow = 1.0 + 0.45 * smooth(7.3, 7.59, k);
            for (d, name, key, col, rad) in [
                (0.387, "ดาวพุธ", "mercury", GREY, 0.05),
                (0.723, "ดาวศุกร์", "venus", AMBER, 0.08),
                (1.0, "โลก", "earth", BLUE, 0.085),
                (1.524, "ดาวอังคาร", "mars", RED, 0.06),
            ] {
                let pr = d * au * grow;
                let gone = pr < sun_r || (key == "mercury" || key == "venus") && k > 7.55;
                f.circle(Vec3::ZERO, Quat::IDENTITY, pr, a(col, if gone { 0.1 } else { 0.5 }), 1.3);
                let p = polar(pr, c.t * 0.35 * d.powf(-1.5) + d * 7.0);
                if !gone {
                    f.sphere(p, rad, Mat::Rock(col, col.map(|v| v * 0.6)));
                    f.label(p + Vec3::Y * rad, name);
                }
                f.anchor(key, p);
            }
            f.anchor("envelope", vec3(0.0, sun_r, 0.0));
            f.anchor("core", Vec3::ZERO);
            f.read(
                "รัศมีดวงอาทิตย์",
                if shed > 0.5 {
                    "เหลือแกน ~ขนาดโลก".into()
                } else {
                    format!("~{} เท่าปัจจุบัน", num(r, if r < 10.0 { 1 } else { 0 }))
                },
            );
            f.read(
                "ระยะ",
                if k < 5.4 {
                    "ลำดับหลัก"
                } else if k < 7.0 {
                    "ดาวกึ่งยักษ์"
                } else if shed < 0.05 {
                    "ดาวยักษ์แดง"
                } else {
                    "ทิ้งเปลือกนอก"
                },
            );
        },
    )
}

fn nebula() -> Scene {
    Scene::new(
        cam(30.0, 18.0, 7.5),
        vec![slider("อายุเนบิวลา", 500.0, 20000.0, 6000.0, 100.0, "ปี")],
        |f, c| {
            let grow = 0.7 + 1.5 * (c.p[0] / 20000.0).sqrt();
            let fade = 1.15 - 0.8 * c.p[0] / 20000.0;
            let turn = Quat::from_rotation_y(c.t * 0.04);
            let shell =
                |inner, outer, color, count, seed| CloudKind::Shell { inner, outer, color, count, size: 0.07, seed };
            let m = |s: Vec3| Mat4::from_scale_rotation_translation(s * grow, turn, Vec3::ZERO);
            f.cloud(shell(0.75, 0.95, [0.3, 0.9, 0.85], 9000, 1), m(vec3(1.0, 1.25, 1.0)), 0.42 * fade, 0.0);
            f.cloud(shell(0.95, 1.12, [1.0, 0.4, 0.32], 9000, 2), m(vec3(1.0, 1.3, 1.0)), 0.36 * fade, 0.0);
            f.cloud(shell(1.3, 1.75, [0.75, 0.35, 0.55], 3500, 3), m(Vec3::ONE), 0.22 * fade, 0.0);
            f.star(Vec3::ZERO, 0.045, blackbody(30000.0));
            f.glow(Vec3::ZERO, 1.2, [0.6, 0.8, 1.0], 0.5);
            f.anchor("wd", Vec3::Y * 0.05);
            f.anchor("inner", vec3(0.55, 0.65, 0.3) * grow);
            f.anchor("outer", vec3(-0.75, 0.8, 0.4) * grow);
            f.anchor("halo", vec3(1.2, -0.8, 0.3) * grow);
            f.read("รัศมีเมื่อขยาย 25 กม./วินาที", format!("~{} ปีแสง", num(c.p[0] * 25.0 / 299_792.0, 2)));
        },
    )
}

/// รัศมีดาวแคระขาว (กม.) ตามมวล ใช้สูตรประมาณของ Nauenberg
pub fn white_dwarf_km(m: f32) -> f32 {
    let x = (m / 1.44).powf(2.0 / 3.0);
    7830.0 * (1.0 / x - x).max(0.0).sqrt()
}

fn white_dwarf() -> Scene {
    Scene::new(
        cam(0.0, 8.0, 7.5).fit(1.3),
        vec![slider("มวล", 0.2, 1.43, 0.6, 0.01, "เท่าดวงอาทิตย์")],
        |f, c| {
            let m = c.p[0];
            let km = white_dwarf_km(m);
            f.light = vec3(-1.7, 0.0, 0.0);
            f.ambient = 0.12;
            let r = km / 6371.0;
            f.star(vec3(-1.7, 0.0, 0.0), r, blackbody(14000.0)).rot(Quat::from_rotation_y(c.t * 0.2));
            let earth = f.sphere(vec3(1.8, 0.0, 0.0), 1.0, Mat::Earth).rot(Quat::from_rotation_y(c.t * 0.2));
            earth.lit_from = Some(vec3(-20.0, 20.0, 50.0));
            f.label(vec3(1.8, 1.05, 0.0), "โลก");
            f.label(vec3(-1.7, r + 0.05, 0.0), "ดาวแคระขาว");
            f.anchor("wd", vec3(-1.7 + r * 0.5, r * 0.5, r * 0.7));
            f.anchor("earth", vec3(1.8, -0.7, 0.7));
            f.anchor("limit", vec3(-1.7, -r - 0.1, 0.0));
            let g = 6.674e-11 * m * 1.989e30 / (km * 1000.0).powi(2);
            let rho = m * 1.989e30 / (4.0 / 3.0 * PI * (km * 1000.0).powi(3));
            f.read("รัศมี", format!("~{} กม.", num(km, 0)));
            f.read("ความหนาแน่นเฉลี่ย", format!("~{} ตันต่อช้อนชา", num(rho * 5e-6 / 1000.0, 1)));
            f.read("แรงโน้มถ่วงที่ผิว", format!("~{} เท่าของโลก", sci(g / 9.81)));
        },
    )
}

fn supernova_ia() -> Scene {
    Scene::new(
        cam(10.0, 24.0, 8.0).fit(1.35),
        vec![slider("ความเร็ว", 0.3, 2.0, 1.0, 0.1, "เท่า")],
        |f, c| {
            let k = (c.t * c.p[0] / 20.0).fract();
            let boom = smooth(0.7, 1.0, k);
            let turn = Quat::from_rotation_y(c.t * 0.25);
            let donor = turn * vec3(-1.6, 0.0, 0.0);
            let wd = turn * vec3(1.5, 0.0, 0.0);
            f.light = Vec3::ZERO;
            let swell = Quat::from_rotation_arc(Vec3::X, (wd - donor).normalize());
            f.glow(donor, 4.0, [1.0, 0.45, 0.2], 0.4);
            f.sphere(donor, 0.95, Mat::Star([1.0, 0.5, 0.26], 0.2)).scale(vec3(1.18, 0.95, 0.95)).rot(swell);
            let mut r = Rng::new(9);
            if k < 0.7 {
                let l1 = donor + (wd - donor) * 0.38;
                let side = Vec3::Y.cross((wd - donor).normalize());
                for _ in 0..700 {
                    // ก๊าซไหลผ่านจุด L1 แล้วม้วนเข้าจาน
                    let s = (r.f() + c.t * 0.12).fract();
                    let p = if s < 0.4 {
                        let u = s / 0.4;
                        l1.lerp(wd + side * 0.7, u) + side * 0.35 * (u * PI).sin()
                    } else {
                        let u = (s - 0.4) / 0.6;
                        let q = side * (0.75 * (1.0 - u) + 0.1);
                        wd + Quat::from_rotation_y(u * 14.0) * q
                    };
                    f.dot(p + r.dir() * 0.03, 0.06, [1.0, 0.65, 0.4, 0.6]);
                }
                f.ring(wd, Quat::IDENTITY, 0.12, 0.85, RingKind::Hot([1.0, 0.7, 0.45]), 0.8);
                f.star(wd, 0.1, blackbody(20000.0));
            } else {
                for _ in 0..1700 {
                    let v = 0.45 + 0.55 * r.f();
                    let p = wd + r.dir() * v * boom * 5.0;
                    f.dot(
                        p,
                        0.09 + 0.25 * boom,
                        a(mix([1.0, 0.95, 0.85], [1.0, 0.45, 0.3], v * boom), 0.45 * (1.0 - boom * 0.85)),
                    );
                }
                f.glow(wd, 1.0 + 7.0 * smooth(0.0, 0.2, boom), WHITE, 1.0 - boom);
            }
            f.anchor("donor", donor + Vec3::Y * 0.95);
            f.anchor("wd", wd);
            f.anchor("disk", wd + vec3(0.0, 0.05, 0.6));
            f.anchor("stream", (donor + wd) * 0.5);
            let mass = 1.1 + 0.28 * (k / 0.7).min(1.0);
            f.read(
                "มวลดาวแคระขาว",
                if k < 0.7 {
                    format!("{} M☉", num(mass, 2))
                } else {
                    "ระเบิดทั้งดวง".into()
                },
            );
        },
    )
}

fn supernova_cc() -> Scene {
    let params = vec![slider("ลำดับเหตุการณ์", 0.0, 1.0, 0.0, 0.01, ""), toggle("เดินเอง", true)];
    Scene::new(cam(42.0, 16.0, 7.5), params, |f, c| {
        let k = if c.on(1) { (c.p[0] + c.t / 24.0).fract() } else { c.p[0] };
        // เปลือกฟิวชันแบบหัวหอม (ความหนาไม่ตามสเกล)
        const SHELLS: [(&str, &str, f32, Rgb); 6] = [
            ("fe", "เหล็ก", 0.24, [0.62, 0.66, 0.75]),
            ("si", "ซิลิคอน", 0.42, [0.95, 0.85, 0.5]),
            ("o", "ออกซิเจน", 0.62, [0.45, 0.85, 0.75]),
            ("c", "คาร์บอน", 0.84, [0.55, 0.5, 0.9]),
            ("he", "ฮีเลียม", 1.12, [1.0, 0.72, 0.38]),
            ("h", "ไฮโดรเจน", 1.5, [1.0, 0.42, 0.3]),
        ];
        let boom = smooth(0.62, 1.0, k);
        let fall = smooth(0.5, 0.6, k);
        let mut inner = 0.0;
        for (i, (key, name, r, col)) in SHELLS.into_iter().enumerate() {
            let r = r * if i == 0 { 1.0 - 0.85 * fall } else { 1.0 - 0.12 * fall };
            if boom <= 0.0 {
                if i == 0 {
                    f.sphere(Vec3::ZERO, r, Mat::Star(mix(col, WHITE, fall), 0.0));
                }
                for axis in [Vec3::X, Vec3::Z] {
                    for q in 0..40 {
                        let (w0, w1) = (q as f32 / 40.0 * PI, (q + 1) as f32 / 40.0 * PI);
                        let at = |r: f32, w: f32| axis * (r * w.sin()) + Vec3::Y * (r * w.cos());
                        f.quad(
                            [at(inner, w0), at(r, w0), at(r, w1), at(inner, w1)],
                            a(col.map(|v| v * 0.92), 1.0),
                            false,
                        );
                    }
                }
                f.label(
                    (if i % 2 == 0 { Vec3::X } else { Vec3::Z }) * (inner + r) * 0.5
                        + Vec3::Y * (0.12 * (i % 3) as f32),
                    name,
                );
            }
            f.anchor(key, (if i % 2 == 0 { Vec3::X } else { Vec3::Z }) * (inner + r) * 0.5);
            inner = r;
        }
        if boom <= 0.0 {
            f.sphere(Vec3::ZERO, 1.5 * (1.0 - 0.12 * fall), Mat::Star([1.0, 0.42, 0.26], 0.2)).cut(true);
            f.glow(Vec3::ZERO, 7.0, [1.0, 0.35, 0.18], 0.35);
        } else {
            let mut r = Rng::new(87);
            for _ in 0..2600 {
                let v = 0.35 + 0.65 * r.f();
                let col = SHELLS[((v - 0.35) / 0.65 * 5.99) as usize].3;
                let d = r.dir();
                let clump = 1.0 + 0.14 * (d.x * 9.0).sin() * (d.y * 11.0).cos();
                f.dot(d * v * clump * (0.4 + 4.0 * boom), 0.07 + 0.14 * boom, a(col, 0.5 * (1.05 - boom)));
            }
            f.glow(Vec3::ZERO, 2.0 + 9.0 * smooth(0.0, 0.25, boom), WHITE, (1.0 - boom).powi(2));
            f.star(Vec3::ZERO, 0.05, [0.7, 0.85, 1.0]);
        }
        f.anchor("neutron", Vec3::Y * 0.1);
        f.anchor("shock", vec3(-0.6, 0.7, 0.4) * (1.5 + 3.0 * boom));
        f.read(
            "ขณะนี้",
            match k {
                x if x < 0.5 => "หลอมธาตุเป็นชั้นๆ",
                x if x < 0.6 => "แกนเหล็กยุบในไม่ถึง 1 วินาที",
                x if x < 0.66 => "แกนเด้งกลับ คลื่นกระแทกเกิด",
                _ => "เศษดาวขยายหลายพัน กม./วินาที",
            },
        );
    })
}

fn pulsar(magnetar: bool) -> Scene {
    let params = if magnetar {
        vec![slider("คาบหมุน", 1.0, 12.0, 5.0, 0.1, "วินาที"), toggle("แฟลร์", true)]
    } else {
        vec![slider("คาบหมุน", 0.0014, 3.0, 0.8, 0.0002, "วินาที"), slider("มุมเอียงแกนแม่เหล็ก", 0.0, 90.0, 35.0, 1.0, "°")]
    };
    Scene::new(cam(20.0, 14.0, 10.0), params, move |f, c| {
        let period = c.p[0];
        let tilt = if magnetar { 20f32 } else { c.p[1] }.to_radians();
        // ภาพหมุนช้ากว่าจริงเมื่อคาบสั้นกว่า 2 วินาที
        let shown = period.max(2.0);
        let spin = Quat::from_rotation_y(c.t / shown * TAU);
        let q = spin * Quat::from_rotation_z(tilt);
        let col = if magnetar { VIOLET } else { CYAN };
        let r = 0.42;
        f.star(Vec3::ZERO, r, [0.75, 0.88, 1.0]);
        f.line(Vec3::Y * -2.6, Vec3::Y * 2.6, a(GREY, 0.6), 1.4);
        for lat in [38.0f32, 50.0, 60.0, 67.0] {
            for i in 0..10 {
                let pts: Vec<Vec3> =
                    dipole(lat.to_radians(), i as f32 / 10.0 * TAU, 36).into_iter().map(|p| q * p * r).collect();
                f.path(&pts, a(col, if magnetar { 0.5 } else { 0.3 }), if magnetar { 1.8 } else { 1.2 });
            }
        }
        let axis = q * Vec3::Y;
        if magnetar {
            let k = c.cycle(7.0);
            if c.on(1) {
                let flash = (1.0 - k * 4.0).max(0.0);
                f.glow(axis * r, 6.0 * flash + 0.01, [0.95, 0.85, 1.0], flash);
                let mut rng = Rng::new(5);
                for _ in 0..700 {
                    f.dot(axis * r + (rng.dir() + axis).normalize() * k * 5.0, 0.06, a(VIOLET, 0.6 * (1.0 - k)));
                }
            }
            f.anchor("crust", q * vec3(0.8, 0.5, 0.35).normalize() * r);
            f.anchor("flare", axis * 1.6);
            f.anchor("field", q * vec3(1.5, 0.3, 0.0));
            f.read("ความเข้มสนามแม่เหล็ก", "10⁹–10¹¹ เทสลา");
        } else {
            for s in [1.0, -1.0] {
                f.cone_fade(axis * s * r, axis * s * 5.5, 0.05, 1.0, a(CYAN, 0.5), a(CYAN, 0.0));
                f.cone_fade(axis * s * r, axis * s * 5.5, 0.02, 0.4, a(WHITE, 0.6), a(WHITE, 0.0));
            }
            // รัศมีทรงกระบอกแสง: ระยะที่สนามหมุนด้วยความเร็วแสง
            let lc = 299_792.0 * period / TAU;
            f.ring(Vec3::ZERO, Quat::IDENTITY, 2.95, 3.0, RingKind::Zone(AMBER), 0.7);
            f.anchor("cylinder", vec3(-2.98, 0.0, 0.0));
            f.anchor("beam", axis * 2.4);
            f.anchor("star", spin * vec3(0.0, -0.3, 0.3));
            f.anchor("field", q * vec3(1.6, 0.2, 0.0));
            // ผู้สังเกตเห็นพัลส์เมื่อลำแสงกวาดผ่าน
            let seen = axis.dot(vec3(0.6, 0.8, 0.0)).abs();
            f.glow(vec3(3.0, 4.0, 0.0), 0.3 + 1.4 * smooth(0.93, 1.0, seen), CYAN, 0.3 + 0.7 * smooth(0.93, 1.0, seen));
            f.label(vec3(3.0, 4.0, 0.0), "ผู้สังเกต");
            f.read("หมุน", format!("{} รอบ/วินาที", num(1.0 / period, if period > 0.1 { 1 } else { 0 })));
            f.read("ความเร็วที่ผิว", format!("{}% ของแสง", num(TAU * 12.0 / period / 299_792.0 * 100.0, 2)));
            f.read("รัศมีทรงกระบอกแสง", format!("{} กม.", num(lc, 0)));
        }
    })
}

fn cepheid() -> Scene {
    Scene::new(cam(0.0, 10.0, 9.0).fit(1.35), vec![slider("คาบ", 3.0, 60.0, 10.0, 0.5, "วัน")], |f, c| {
        let period = c.p[0];
        // หนึ่งวันจำลองเท่ากับ 0.6 วินาที
        let phase = (c.t / 0.6 / period).fract();
        // สว่างขึ้นเร็ว มืดลงช้า
        let light = |x: f32| {
            let x = x.rem_euclid(1.0);
            if x < 0.25 { smooth(0.0, 0.25, x) } else { 1.0 - smooth(0.25, 1.0, x) }
        };
        let b = light(phase);
        // กฎของลีวิตต์ในแถบ V: M = -2.43 (log P - 1) - 4.05
        let mag = -2.43 * (period.log10() - 1.0) - 4.05;
        let lum = 10f32.powf((4.83 - mag) / 2.5);
        let size = 0.55 + 0.25 * (period / 10.0).log10();
        let r = size * (1.0 + 0.1 * (phase * TAU - 1.2).sin());
        let p = vec3(-1.9, 0.6, 0.0);
        f.glow(p, 4.0 + 1.6 * b, [1.0, 0.82, 0.5], 0.35 + 0.35 * b);
        f.sphere(p, r, Mat::Star(blackbody(5200.0 + 1300.0 * b), 0.05));
        f.circle(p, Quat::from_rotation_x(PI / 2.0), size * 1.1, a(WHITE, 0.25), 1.0);
        let at = |x: f32, y: f32| vec3(0.2 + x * 3.4, y * 1.5 - 0.3, 0.0);
        let pts: Vec<Vec3> =
            (0..=120).map(|i| at(i as f32 / 120.0, light(phase + (i as f32 / 120.0 - 1.0) * 2.5))).collect();
        f.path(&pts, a(AMBER, 0.95), 2.4);
        f.path(&[at(0.0, 1.15), at(0.0, -0.1), at(1.0, -0.1)], a(GREY, 0.6), 1.2);
        f.dot(at(1.0, b), 0.25, a(WHITE, 1.0));
        f.label(at(0.5, -0.28), "เวลา");
        f.label(at(0.0, 1.3), "ความสว่าง");
        f.anchor("star", p + vec3(0.0, r, 0.0));
        f.anchor("curve", at(0.6, 1.05));
        f.read("โชติมาตรสัมบูรณ์เฉลี่ย", num(mag, 2));
        f.read("กำลังส่องสว่าง", format!("~{} เท่าดวงอาทิตย์", num(lum, 0)));
    })
}

fn transit() -> Scene {
    let params = vec![
        choice("วิธีตรวจจับ", &["ดาวเคราะห์ผ่านหน้า", "ดาวฤกษ์ส่าย"]),
        slider("รัศมีดาวเคราะห์", 1.0, 15.0, 11.0, 0.5, "เท่าโลก"),
    ];
    Scene::new(cam(0.0, 7.0, 9.0).fit(1.35), params, |f, c| {
        let star = vec3(0.0, 1.1, 0.0);
        let w = c.t * 0.7;
        let at = |x: f32, y: f32| vec3(-2.6 + x * 5.2, -1.6 + y * 0.9, 0.0);
        let mode = c.pick(0);
        // กรณีดาวส่าย มวลดาวเคราะห์แปรคร่าวๆ ตามรัศมี
        let wobble = if mode == 1 { 0.04 + 0.016 * c.p[1] } else { 0.0 };
        let dir = |w: f32| polar(1.0, w);
        let sp = star - dir(w) * wobble;
        let planet = star + dir(w) * 2.5;
        let ratio = c.p[1] * 6371.0 / 695_700.0;
        f.light = sp;
        f.star(sp, 0.8, [1.0, 0.85, 0.6]);
        f.circle(star, Quat::IDENTITY, 2.5, a(CYAN, 0.3), 1.0);
        f.sphere(planet, (0.8 * ratio).max(0.035), Mat::Gas([0.45, 0.6, 0.85], [0.3, 0.4, 0.7]));
        let signal = |w: f32| {
            if mode == 1 {
                // ดาวเคลื่อนเข้าหาเราเป็นลบ (เลื่อนน้ำเงิน)
                0.5 - 0.4 * w.cos() * (0.25 + 0.05 * c.p[1])
            } else {
                let q = dir(w) * 2.5;
                let hide = if q.z > 0.0 { smooth(0.8 * (1.0 + ratio), 0.8 * (1.0 - ratio), q.x.abs()) } else { 0.0 };
                // ขยายความลึกให้เห็นด้วยตา
                0.9 - hide * ratio * ratio * 48.0
            }
        };
        let pts: Vec<Vec3> =
            (0..=260).map(|i| at(i as f32 / 260.0, signal(w - (1.0 - i as f32 / 260.0) * 14.0))).collect();
        f.path(&pts, a(if mode == 1 { VIOLET } else { AMBER }, 0.95), 2.2);
        f.path(&[at(0.0, 1.2), at(0.0, -0.1), at(1.0, -0.1)], a(GREY, 0.6), 1.2);
        f.dot(at(1.0, signal(w)), 0.22, a(WHITE, 1.0));
        f.label(
            at(0.0, 1.35),
            if mode == 1 {
                "ความเร็วตามแนวสายตา"
            } else {
                "ความสว่างดาว"
            },
        );
        f.anchor("star", sp + Vec3::Y * 0.8);
        f.anchor("planet", planet);
        f.anchor("dip", at(0.62, 0.45));
        if mode == 0 {
            f.read("ความสว่างลดลง", format!("{}%", num(ratio * ratio * 100.0, 3)));
            f.read("กราฟ", "ขยายความลึก 48 เท่า");
        } else {
            f.read("วัดจาก", "การเลื่อนของเส้นสเปกตรัม");
        }
    })
}

/// ความอุดมในระบบสุริยะ log ε (H = 12) จาก Asplund et al. (2009) เลขอะตอม 1 ถึง 92
/// ธาตุที่ไม่มีไอโซโทปเสถียรหรือไม่มีค่าใช้ -9
const ABUNDANCE: [f32; 92] = [
    12.0, 10.93, 3.26, 1.38, 2.70, 8.43, 7.83, 8.69, 4.56, 7.93, 6.24, 7.60, 6.45, 7.51, 5.41, 7.12, 5.50, 6.40, 5.03,
    6.34, 3.15, 4.95, 3.93, 5.64, 5.43, 7.50, 4.99, 6.22, 4.19, 4.56, 3.04, 3.65, 2.30, 3.34, 2.54, 3.25, 2.52, 2.87,
    2.21, 2.58, 1.46, 1.88, -9.0, 1.75, 0.91, 1.57, 0.94, 1.71, 0.80, 2.04, 1.01, 2.18, 1.55, 2.24, 1.08, 2.18, 1.10,
    1.58, 0.72, 1.42, -9.0, 0.96, 0.52, 1.07, 0.30, 1.10, 0.48, 0.92, 0.10, 0.84, 0.10, 0.85, -0.12, 0.85, 0.26, 1.40,
    1.38, 1.62, 0.92, 1.17, 0.90, 1.75, 0.65, -9.0, -9.0, -9.0, -9.0, -9.0, -9.0, 0.02, -9.0, -0.54,
];

const SYMBOLS: &str = "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U";

/// แถวและคอลัมน์ในตารางธาตุ แลนทาไนด์และแอกทิไนด์อยู่แถวล่าง
fn cell(z: usize) -> (f32, f32) {
    match z {
        1 => (0.0, 0.0),
        2 => (0.0, 17.0),
        3..=4 => (1.0, (z - 3) as f32),
        5..=10 => (1.0, (z + 7) as f32),
        11..=12 => (2.0, (z - 11) as f32),
        13..=18 => (2.0, (z - 1) as f32),
        19..=36 => (3.0, (z - 19) as f32),
        37..=54 => (4.0, (z - 37) as f32),
        55..=56 => (5.0, (z - 55) as f32),
        57..=71 => (7.4, (z - 55) as f32),
        72..=86 => (5.0, (z - 69) as f32),
        87..=88 => (6.0, (z - 87) as f32),
        _ => (8.4, (z - 87) as f32),
    }
}

/// แหล่งกำเนิดหลักของธาตุ สรุปจาก Johnson (2019) ซึ่งหลายธาตุมีมากกว่าหนึ่งแหล่ง
fn origin(z: usize) -> usize {
    match z {
        1..=2 => 0,
        3..=5 => 1,
        6..=7 => 2,
        8..=20 => 3,
        21..=30 => 4,
        31..=37 => 3,
        38..=42 | 50 | 56..=60 | 80..=82 => 2,
        _ => 5,
    }
}

fn elements() -> Scene {
    const NAMES: [(&str, &str, Rgb); 6] = [
        ("bigbang", "บิกแบง", [0.55, 0.75, 1.0]),
        ("cosmic", "รังสีคอสมิก", [0.8, 0.5, 1.0]),
        ("low", "ดาวมวลน้อย", [1.0, 0.85, 0.4]),
        ("massive", "ดาวมวลมากระเบิด", [1.0, 0.45, 0.3]),
        ("ia", "ดาวแคระขาวระเบิด", [0.75, 0.85, 0.9]),
        ("merge", "การชนของดาวนิวตรอนและ r-process อื่น", [0.4, 0.95, 0.65]),
    ];
    let params = vec![choice("ความสูงแท่ง", &["ความอุดมในระบบสุริยะ (ลอการิทึม)", "เท่ากันหมด"])];
    Scene::new(cam(-14.0, 48.0, 11.5).fit(1.6), params, |f, c| {
        f.light = vec3(-20.0, 60.0, 40.0);
        f.ambient = 0.35;
        let mut seen = [false; 6];
        for (i, sym) in SYMBOLS.split(' ').enumerate() {
            let z = i + 1;
            let ab = ABUNDANCE[i];
            let (row, col) = cell(z);
            let k = origin(z);
            let h = if c.pick(0) == 1 {
                0.12
            } else if ab < -5.0 {
                0.03
            } else {
                0.08 + (ab + 1.0) * 0.17
            };
            let p = vec3((col - 8.5) * 0.52, h / 2.0 - 0.6, (row - 4.2) * 0.52);
            let color = if ab < -5.0 { [0.3, 0.32, 0.36] } else { NAMES[k].2 };
            f.cuboid(p, vec3(0.23, h / 2.0, 0.23), Quat::IDENTITY, a(color, 1.0));
            let top = vec3(p.x, h - 0.58, p.z);
            if matches!(z, 1 | 2 | 6 | 8 | 14 | 26 | 47 | 79 | 82 | 92) {
                f.label(top + Vec3::Y * 0.05, sym);
            }
            if !seen[k] && ab > -5.0 || z == 79 {
                seen[k] = true;
                f.anchor(NAMES[k].0, top + Vec3::Y * 0.12);
            }
        }
    })
}

/// ลูกโซ่โปรตอน-โปรตอนสาขาหลัก (pp I)
fn fusion() -> Scene {
    Scene::new(
        cam(0.0, 12.0, 8.0).fit(1.7),
        vec![slider("อุณหภูมิแกน", 5.0, 30.0, 15.7, 0.1, "ล้านเคลวิน")],
        |f, c| {
            f.light = vec3(20.0, 40.0, 60.0);
            f.ambient = 0.25;
            f.glow(Vec3::ZERO, 11.0, [1.0, 0.45, 0.15], 0.25);
            const P: Rgb = [1.0, 0.4, 0.3];
            const N: Rgb = [0.55, 0.62, 0.75];
            fn nucleus(f: &mut Frame, p: Vec3, parts: &[Rgb], spin: f32) {
                let r = 0.17;
                let spots = [vec3(-1.0, -0.5, 0.5), vec3(1.0, -0.5, 0.5), vec3(0.0, 1.0, 0.3), vec3(0.0, -0.3, -1.0)];
                for (i, c) in parts.iter().enumerate() {
                    let q = if parts.len() == 1 { Vec3::ZERO } else { Quat::from_rotation_y(spin) * spots[i] * 0.13 };
                    f.sphere(p + q, r, Mat::Flat(*c));
                }
            }
            let k = c.cycle(15.0);
            let step = |x: f32, y: f32| smooth(x, y, k);
            let spin = c.t * 1.2;
            for s in [1.0f32, -1.0] {
                let y = s * 1.25;
                let join = step(0.02, 0.18);
                let x = -3.3;
                if k < 0.18 {
                    nucleus(f, vec3(x - 0.9 * (1.0 - join), y, 0.0), &[P], spin);
                    nucleus(f, vec3(x + 0.9 * (1.0 - join), y, 0.0), &[P], spin);
                } else if k < 0.48 {
                    let go = step(0.2, 0.44);
                    let q = vec3(x + 1.9 * go, y, 0.0);
                    nucleus(f, q, &[P, N], spin);
                    nucleus(f, vec3(-1.4, y + s * 1.4 * (1.0 - go), 0.0), &[P], spin);
                    let out = step(0.18, 0.36);
                    f.dot(vec3(x - 1.6 * out, y + s * 0.9 * out, 0.4), 0.14, a(CYAN, 1.0 - out));
                    f.dot(vec3(x - 0.5 * out, y + s * 2.4 * out, -0.4), 0.1, a(GREEN, 1.0 - out));
                    if out > 0.0 && out < 0.9 {
                        f.label(vec3(x - 1.6 * out, y + s * 0.9 * out, 0.4), "e⁺");
                        f.label(vec3(x - 0.5 * out, y + s * 2.4 * out, -0.4), "นิวทริโน");
                    }
                } else if k < 0.78 {
                    let go = step(0.5, 0.76);
                    let q = vec3(-1.4 + 2.3 * go, y * (1.0 - go) + s * 0.15 * go, 0.0);
                    nucleus(f, q, &[P, P, N], spin);
                    let g = step(0.48, 0.7);
                    let pts: Vec<Vec3> = (0..=30)
                        .map(|i| {
                            let u = i as f32 / 30.0;
                            vec3(-1.4 - 2.4 * g + u * 0.9, y + s * (1.6 * g) + 0.08 * (u * 25.0).sin(), 0.0)
                        })
                        .collect();
                    f.path(&pts, a(AMBER, 0.9 * (1.0 - g)), 2.0);
                } else {
                    let go = step(0.78, 0.98);
                    f.sphere(vec3(1.0 + 1.6 * go, s * (0.4 + 1.9 * go), 0.0), 0.17, Mat::Flat(P));
                }
            }
            if k >= 0.78 {
                nucleus(f, vec3(1.0 + 0.8 * step(0.78, 0.98), 0.0, 0.0), &[P, P, N, N], spin);
                f.glow(vec3(1.0, 0.0, 0.0), 4.0 * step(0.78, 0.84), AMBER, 0.8 * (1.0 - step(0.8, 0.95)));
            }
            f.anchor("pp", vec3(-3.3, 1.25, 0.0));
            f.anchor("deuterium", vec3(-1.4, 1.25, 0.0));
            f.anchor("helium3", vec3(-0.2, -0.8, 0.0));
            f.anchor("helium4", vec3(1.4, 0.3, 0.0));
            // อัตราต่อความหนาแน่นยกกำลังสอง เทียบกับแกนดวงอาทิตย์ (พจน์ Gamow)
            let rate = |t: f32| {
                let t6 = t / 1.0;
                t6.powf(-2.0 / 3.0) * (-33.80 * t6.powf(-1.0 / 3.0)).exp()
            };
            let cno = |t: f32| t.powf(-2.0 / 3.0) * (-152.28 * t.powf(-1.0 / 3.0)).exp();
            let pp = rate(c.p[0]) / rate(15.7);
            // วัฏจักร CNO ให้พลังงานราว 1% ที่แกนดวงอาทิตย์
            let cn = 0.01 * cno(c.p[0]) / cno(15.7);
            f.read("อัตรา pp เทียบแกนดวงอาทิตย์", format!("{} เท่า", num(pp, 2)));
            f.read(
                "วิธีหลัก",
                if cn > pp {
                    "วัฏจักร CNO"
                } else {
                    "ลูกโซ่โปรตอน-โปรตอน"
                },
            );
        },
    )
}
