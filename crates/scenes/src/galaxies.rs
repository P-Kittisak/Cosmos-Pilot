//! กาแล็กซีแต่ละแห่ง และโครงสร้างที่กาแล็กซีรวมกัน

use crate::cloud::{CloudKind, Galaxy, Rng, Shape};
use crate::frame::*;
use crate::{Scene, cam, toggle};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const S: f32 = 2.4;

fn place(pos: Vec3, tilt: Quat, r: f32, turn: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(r), tilt * Quat::from_rotation_y(turn), pos)
}

struct Form {
    g: Galaxy,
    /// ความเอียงเริ่มต้นของกล้อง
    pitch: f32,
    jet: f32,
    dust: Option<(f32, f32, f32)>,
    halo: bool,
    companion: Option<(Vec3, f32, Galaxy)>,
}

fn form(slug: &str) -> Option<Form> {
    let sp = Galaxy::SPIRAL;
    let el = Galaxy { shape: Shape::Elliptical, thick: 0.1, disk: [1.0, 0.8, 0.6], count: 40000, ..sp };
    let irr = Galaxy { shape: Shape::Irregular, thick: 0.18, hii: 0.12, count: 26000, ..sp };
    let base = Form { g: sp, pitch: 38.0, jet: 0.0, dust: None, halo: false, companion: None };
    Some(match slug {
        "milky-way" => Form {
            g: Galaxy { arms: 4, pitch: 13.0, bar: 0.27, bulge: 0.14, thick: 0.02, count: 64000, seed: 7, ..sp },
            halo: true,
            ..base
        },
        "andromeda" => Form {
            g: Galaxy { pitch: 9.0, bulge: 0.22, hii: 0.03, count: 60000, seed: 31, ..sp },
            pitch: 20.0,
            companion: Some((vec3(0.5, 0.35, 0.95), 0.12, Galaxy { count: 5000, seed: 5, ..el })),
            ..base
        },
        "triangulum" => Form {
            g: Galaxy { arms: 5, pitch: 26.0, bulge: 0.03, hii: 0.12, disk: [0.62, 0.78, 1.0], seed: 33, ..sp },
            ..base
        },
        "lmc" => Form {
            g: Galaxy { seed: 14, hii: 0.18, ..irr },
            companion: Some((vec3(1.7, -0.3, 0.7), 0.42, Galaxy { count: 8000, seed: 21, ..irr })),
            ..base
        },
        "whirlpool" => Form {
            g: Galaxy { pitch: 19.0, bulge: 0.12, hii: 0.13, count: 56000, seed: 51, ..sp },
            pitch: 62.0,
            companion: Some((
                vec3(1.12, 0.12, -0.3),
                0.3,
                Galaxy { shape: Shape::Lenticular, bulge: 0.35, count: 9000, seed: 52, ..sp },
            )),
            ..base
        },
        "pinwheel" => Form {
            g: Galaxy { arms: 5, pitch: 24.0, bulge: 0.05, hii: 0.14, count: 52000, seed: 101, ..sp },
            pitch: 66.0,
            ..base
        },
        "sombrero" => Form {
            g: Galaxy {
                shape: Shape::Lenticular,
                bulge: 0.42,
                thick: 0.02,
                disk: [1.0, 0.85, 0.65],
                count: 52000,
                seed: 104,
                ..sp
            },
            pitch: 7.0,
            dust: Some((0.78, 0.98, 0.9)),
            halo: true,
            ..base
        },
        "cigar" => Form {
            g: Galaxy {
                shape: Shape::Lenticular,
                bulge: 0.1,
                thick: 0.07,
                disk: [0.7, 0.82, 1.0],
                count: 36000,
                seed: 82,
                ..sp
            },
            pitch: 6.0,
            jet: -1.0,
            dust: Some((0.1, 0.5, 0.6)),
            ..base
        },
        "ngc-1300" => Form {
            g: Galaxy { pitch: 17.0, bar: 0.46, bulge: 0.07, hii: 0.07, count: 50000, seed: 13, ..sp },
            pitch: 58.0,
            ..base
        },
        "m87" => Form { g: Galaxy { count: 62000, seed: 87, ..el }, pitch: 14.0, jet: 1.0, halo: true, ..base },
        "centaurus-a" => Form {
            g: Galaxy { thick: 0.18, count: 52000, seed: 128, ..el },
            pitch: 12.0,
            jet: 2.0,
            dust: Some((0.2, 0.62, 1.0)),
            ..base
        },
        "ic-1101" => Form {
            g: Galaxy { thick: 0.3, core: [1.0, 0.75, 0.48], count: 62000, seed: 110, ..el },
            halo: true,
            ..base
        },
        "spindle" => Form {
            g: Galaxy {
                shape: Shape::Lenticular,
                bulge: 0.22,
                thick: 0.02,
                disk: [0.9, 0.85, 0.8],
                count: 46000,
                seed: 58,
                ..sp
            },
            pitch: 5.0,
            dust: Some((0.25, 0.9, 0.8)),
            ..base
        },
        "hoag" => {
            Form { g: Galaxy { shape: Shape::Ring, hii: 0.03, count: 46000, seed: 15, ..sp }, pitch: 62.0, ..base }
        }
        "cartwheel" => Form {
            g: Galaxy { shape: Shape::Ring, hii: 0.35, count: 46000, seed: 35, ..sp },
            pitch: 48.0,
            companion: Some((vec3(1.5, 0.5, 0.3), 0.18, Galaxy { count: 5000, seed: 36, ..sp })),
            ..base
        },
        "df2" => Form { g: Galaxy { thick: 0.15, core: [1.0, 0.86, 0.68], count: 5200, seed: 2, ..el }, ..base },
        "malin-1" => Form {
            g: Galaxy { pitch: 14.0, bulge: 0.08, hii: 0.02, count: 15000, seed: 61, ..sp },
            pitch: 50.0,
            halo: true,
            ..base
        },
        "mom-z14" => {
            Form { g: Galaxy { count: 15000, thick: 0.35, core: [0.75, 0.85, 1.0], seed: 144, ..irr }, ..base }
        }
        _ => return None,
    })
}

pub fn galaxy(slug: &str) -> Option<Scene> {
    let form = form(slug)?;
    let mut params = vec![];
    if form.halo {
        params.push(toggle("ฮาโลและกระจุกดาวทรงกลม", true));
    }
    let slug = slug.to_string();
    let mut camera = cam(28.0, form.pitch, 6.4);
    camera.near = 0.6;
    camera.far = 22.0;
    Some(Scene::new(camera, params, move |f, c| {
        let g = form.g;
        let turn = c.t * 0.025;
        f.cloud(CloudKind::Galaxy(g), place(Vec3::ZERO, Quat::IDENTITY, S, turn), 1.0, 0.0);
        f.glow(Vec3::ZERO, S * (0.5 + g.bulge * 2.2), g.core, if slug == "df2" { 0.05 } else { 0.4 });
        if g.shape != Shape::Elliptical && g.shape != Shape::Irregular {
            f.glow(Vec3::ZERO, S * 0.3, WHITE, 0.4);
        }
        if let Some((inner, outer, alpha)) = form.dust {
            let warp = if slug == "centaurus-a" { Quat::from_rotation_z(0.18) } else { Quat::IDENTITY };
            f.ring(Vec3::ZERO, warp, inner * S, outer * S, RingKind::Dust([0.12, 0.07, 0.05]), alpha);
            for k in [-1.0, 1.0] {
                f.ring(
                    Vec3::Y * 0.018 * k,
                    warp,
                    inner * S,
                    outer * S,
                    RingKind::Dust([0.12, 0.07, 0.05]),
                    alpha * 0.7,
                );
            }
        }
        if let Some((pos, r, g)) = form.companion {
            f.cloud(CloudKind::Galaxy(g), place(pos * S, Quat::from_rotation_x(0.5), r * S, turn * 2.0), 1.0, 0.0);
            f.glow(pos * S, r * S * 1.2, g.core, 0.35);
            f.anchor("companion", pos * S);
        }
        if form.jet > 0.0 {
            jets(f, c.t, form.jet);
        }
        if form.jet < 0.0 {
            // ลมจากการก่อตัวดาวอย่างรุนแรง พุ่งออกสองข้างของจาน
            let mut r = Rng::new(82);
            for _ in 0..900 {
                let age = (r.f() + c.t * 0.05).fract();
                let up = if r.f() < 0.5 { 1.0 } else { -1.0 };
                let w = r.f() * TAU;
                let p = polar(0.12 + 0.7 * age * (0.6 + 0.4 * r.f()), w) + Vec3::Y * up * age * 1.9;
                f.dot(p, 0.05 + 0.1 * age, [1.0, 0.28, 0.25, 0.22 * (1.0 - age)]);
            }
            f.anchor("wind", vec3(0.2, 1.2, 0.0));
        }
        if form.halo && c.on(0) {
            f.cloud(
                CloudKind::Shell { inner: 0.35, outer: 1.25, color: [1.0, 0.88, 0.7], count: 170, size: 0.03, seed: 6 },
                place(Vec3::ZERO, Quat::IDENTITY, S, turn * 0.3),
                1.0,
                0.0,
            );
        }
        let spin = Quat::from_rotation_y(turn);
        f.anchor("core", Vec3::Y * 0.05);
        f.anchor("bulge", vec3(0.0, g.bulge * S * 0.9, 0.0));
        f.anchor("halo", vec3(-0.7, 0.85, 0.2) * S);
        f.anchor("bar", spin * vec3(g.bar * S * 0.8, 0.02, 0.0));
        f.anchor("arm", spin * polar(0.62 * S, 0.8));
        f.anchor("disk", spin * polar(0.85 * S, 3.4));
        f.anchor("edge", spin * polar(1.0 * S, 5.2));
        f.anchor("ring", spin * polar(0.82 * S, 2.2));
        f.anchor("gap", spin * polar(0.52 * S, 4.4));
        f.anchor("dust", polar(0.8 * S, 5.4));
        f.anchor("cluster", vec3(0.75, 0.5, -0.25) * S);
        f.anchor("hii", spin * polar(0.4 * S, 5.5));
        if slug == "milky-way" {
            // ดวงอาทิตย์อยู่ห่างใจกลาง ~26,700 ปีแสง ของรัศมีจานราว 50,000 ปีแสง
            let p = spin * polar(0.53 * S, 4.5);
            f.dot(p, 0.11, a(WHITE, 1.0));
            f.circle(p, Quat::IDENTITY, 0.09, a(AMBER, 0.9), 1.5);
            f.link(p, "ดวงอาทิตย์อยู่ตรงนี้", "sun");
            f.anchor("sun", p);
        }
    }))
}

fn jets(f: &mut Frame, t: f32, kind: f32) {
    let axis = if kind > 1.5 { vec3(-0.35, 1.0, 0.15) } else { vec3(0.85, 0.5, 0.2) }.normalize();
    let side = axis.any_orthonormal_vector();
    let up = axis.cross(side);
    let mut r = Rng::new(66);
    for i in 0..1100 {
        let s = if i % 5 == 0 && kind < 1.5 || i % 2 == 0 && kind > 1.5 { -1.0 } else { 1.0 };
        let age = (r.f() + t * 0.09).fract();
        let len = if kind > 1.5 { 3.3 } else { 2.2 };
        let knot = 1.0 + 0.5 * (age * 26.0 - t * 1.2).sin();
        let lobe = smooth(0.62, 1.0, age);
        let w = (0.012 + 0.05 * age + 0.6 * lobe * (kind - 0.6)) * r.gauss();
        let p = axis * s * len * age + (side * r.f().mul_add(2.0, -1.0) + up * r.gauss()) * w;
        let c = if kind > 1.5 { [0.75, 0.55, 1.0] } else { [0.5, 0.75, 1.0] };
        f.dot(p, 0.04 + 0.16 * lobe, a(c, (0.3 - 0.2 * age) * knot * if s < 0.0 && kind < 1.5 { 0.3 } else { 1.0 }));
    }
    f.anchor("jet", axis * 1.4);
    f.anchor("lobe", axis * 3.0);
}

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "galaxy-types" => types(),
        "group" => group(),
        "laniakea" => laniakea(),
        "collision" => collision(1.0),
        "antennae" => collision(0.0),
        _ => return None,
    })
}

fn types() -> Scene {
    Scene::new(cam(0.0, 38.0, 12.0).fit(1.75), vec![], |f, c| {
        let sp = Galaxy { count: 11000, ..Galaxy::SPIRAL };
        let el = |thick, seed| Galaxy { shape: Shape::Elliptical, thick, seed, count: 9000, ..sp };
        let row: [(&str, &str, Vec3, Galaxy); 9] = [
            ("E0", "e", vec3(-5.4, 0.0, 0.0), el(0.0, 1)),
            ("E5", "e5", vec3(-3.6, 0.0, 0.0), el(0.5, 2)),
            ("S0", "s0", vec3(-1.8, 0.0, 0.0), Galaxy { shape: Shape::Lenticular, bulge: 0.3, ..sp }),
            ("Sa", "s", vec3(0.4, 0.0, -1.7), Galaxy { pitch: 8.0, bulge: 0.28, seed: 4, ..sp }),
            ("Sb", "sb", vec3(2.5, 0.0, -2.3), Galaxy { pitch: 14.0, bulge: 0.17, seed: 5, ..sp }),
            ("Sc", "sc", vec3(4.6, 0.0, -2.9), Galaxy { pitch: 24.0, bulge: 0.06, hii: 0.12, seed: 6, ..sp }),
            ("SBa", "bar", vec3(0.4, 0.0, 1.7), Galaxy { pitch: 9.0, bulge: 0.2, bar: 0.4, seed: 7, ..sp }),
            (
                "SBc",
                "sbc",
                vec3(4.6, 0.0, 2.9),
                Galaxy { pitch: 24.0, bulge: 0.05, bar: 0.36, hii: 0.12, seed: 8, ..sp },
            ),
            (
                "Irr",
                "irr",
                vec3(6.4, 0.0, 0.0),
                Galaxy { shape: Shape::Irregular, hii: 0.15, thick: 0.2, seed: 9, ..sp },
            ),
        ];
        for (name, key, p, g) in row {
            f.cloud(CloudKind::Galaxy(g), place(p, Quat::from_rotation_x(0.2), 0.85, c.t * 0.05), 1.0, 0.0);
            f.glow(p, 0.5, g.core, 0.4);
            f.label(p + vec3(0.0, 0.0, 1.0), name);
            f.anchor(key, p + Vec3::Y * 0.25);
        }
        let fork = vec3(-0.9, -0.3, 0.0);
        f.line(vec3(-6.2, -0.3, 0.0), fork, a(GREY, 0.5), 1.5);
        f.line(fork, vec3(5.4, -0.3, -3.1), a(GREY, 0.5), 1.5);
        f.line(fork, vec3(5.4, -0.3, 3.1), a(GREY, 0.5), 1.5);
    })
}

fn group() -> Scene {
    Scene::new(cam(30.0, 24.0, 9.0).fit(1.4), vec![toggle("กาแล็กซีแคระ", true)], |f, c| {
        let sp = Galaxy { count: 14000, ..Galaxy::SPIRAL };
        // ตำแหน่งย่อส่วน 1 หน่วย ≈ 0.4 ล้านปีแสง
        let mw = vec3(-2.6, 0.0, 0.6);
        let m31 = vec3(2.6, 0.9, -0.9);
        let m33 = vec3(3.1, -0.7, 0.9);
        let big = [
            (mw, 0.7, Galaxy { arms: 4, pitch: 13.0, bar: 0.27, ..sp }, "ทางช้างเผือก", "milky-way", "mw", 0.3),
            (m31, 1.0, Galaxy { pitch: 9.0, bulge: 0.22, seed: 3, ..sp }, "แอนโดรเมดา", "andromeda", "m31", 1.1),
            (
                m33,
                0.42,
                Galaxy { arms: 5, pitch: 26.0, bulge: 0.03, seed: 4, ..sp },
                "สามเหลี่ยม",
                "triangulum",
                "m33",
                -0.6,
            ),
        ];
        for (p, r, g, name, slug, key, tilt) in big {
            f.cloud(CloudKind::Galaxy(g), place(p, Quat::from_rotation_x(tilt), r, c.t * 0.05), 1.0, 0.0);
            f.glow(p, r * 0.9, g.core, 0.5);
            f.link(p + Vec3::Y * r * 0.6, name, slug);
            f.anchor(key, p);
        }
        let mut r = Rng::new(19);
        if c.on(0) {
            for i in 0..62 {
                let hub = if i % 2 == 0 { mw } else { m31 };
                let p = hub + r.dir() * (0.7 + 1.5 * r.f());
                f.glow(p, 0.14 + 0.1 * r.f(), [1.0, 0.85, 0.7], 0.6);
            }
        }
        let lmc = mw + vec3(0.35, -0.75, 0.3);
        f.glow(lmc, 0.35, [0.7, 0.82, 1.0], 0.9);
        f.link(lmc, "เมฆแมเจลแลน", "lmc");
        f.anchor("lmc", lmc);
        f.dashed(mw, m31, a(AMBER, 0.6), 1.4);
        f.label((mw + m31) * 0.5, "~2.5 ล้านปีแสง");
        f.anchor("dwarf", mw + vec3(-0.8, 0.9, -0.4));
        f.anchor("center", (mw + m31) * 0.5 + Vec3::Y * 0.4);
    })
}

fn laniakea() -> Scene {
    Scene::new(cam(15.0, 22.0, 10.0).fit(1.3), vec![toggle("เส้นการไหล", true)], |f, c| {
        let hub = vec3(-1.2, 0.0, 0.0);
        let us = vec3(1.9, 0.35, 0.5);
        let mut r = Rng::new(52);
        for i in 0..70 {
            // เส้นทางที่กาแล็กซีเคลื่อนเข้าหาศูนย์กลางแรงดึงดูด
            let start = hub + r.dir() * vec3(3.6, 1.9, 2.8) * (0.7 + 0.3 * r.f());
            let bend = r.dir() * 0.9;
            let end = hub + r.dir() * 0.22;
            let at = |s: f32| start.lerp(end, s) + bend * (s * PI).sin() * (1.0 - s);
            if c.on(0) {
                for k in 0..22 {
                    let (p, q) = (k as f32 / 22.0, (k + 1) as f32 / 22.0);
                    let col = |s: f32| a(mix(BLUE, AMBER, s), 0.12 + 0.4 * s);
                    f.lines.push(Line { a: at(p), b: at(q), ca: col(p), cb: col(q), width: 1.4 });
                }
            }
            let flow = (r.f() + c.t * 0.03).fract();
            f.dot(at(flow), 0.06, a(WHITE, 0.9 * (1.0 - flow * 0.5)));
            for _ in 0..12 {
                f.dot(at(r.f()) + r.dir() * r.f() * 0.22, 0.03 + 0.04 * r.f(), [1.0, 0.85, 0.65, 0.6]);
            }
            let _ = i;
        }
        f.glow(hub, 1.3, AMBER, 0.6);
        f.dot(us, 0.14, a(CYAN, 1.0));
        f.link(us, "เราอยู่ตรงนี้", "local-group");
        f.anchor("us", us);
        f.anchor("attractor", hub);
        let virgo = vec3(1.0, 0.6, 0.1);
        f.glow(virgo, 0.6, [1.0, 0.8, 0.6], 0.7);
        f.anchor("virgo", virgo);
        f.sphere(hub, 1.0, Mat::Ghost(VIOLET, 0.35)).scale(vec3(3.9, 2.2, 3.1));
        f.anchor("border", hub + vec3(0.0, 2.2, 0.0));
    })
}

/// การชนของกาแล็กซีสองแห่ง: ศูนย์กลางมวลสองก้อนกับดาวทดสอบที่ไม่ดึงดูดกันเอง
/// ตามวิธีของ Toomre & Toomre (1972)
fn collision(names: f32) -> Scene {
    const N: usize = 1500;
    const DT: f32 = 0.02;
    const END: f32 = 34.0;
    struct Sim {
        t: f32,
        hub: [Vec3; 2],
        vel: [Vec3; 2],
        stars: Vec<(Vec3, Vec3, usize)>,
    }
    fn pull(d: Vec3, m: f32) -> Vec3 {
        -d * m / (d.length_squared() + 0.05).powf(1.5)
    }
    fn start() -> Sim {
        let mut r = Rng::new(72);
        // โคจรทิศเดียวกับที่จานหมุน หางจึงยืดยาว เฉียดครั้งแรกราว t=7 แล้วรวมกันราว t=17
        let hub = [vec3(-2.6, 0.0, 1.0), vec3(2.6, 0.0, -1.0)];
        let vel = [vec3(0.4, 0.0, 0.12), vec3(-0.4, 0.0, -0.12)];
        let tilt = [Quat::from_rotation_x(0.35), Quat::from_rotation_z(0.6) * Quat::from_rotation_x(0.5)];
        let mut stars = Vec::new();
        for (k, tilt) in tilt.into_iter().enumerate() {
            for _ in 0..N {
                let d = 0.14 + 1.15 * r.f().sqrt();
                let w = r.f() * TAU;
                let v = d * (d * d + 0.05).powf(-0.75);
                stars.push((hub[k] + tilt * polar(d, w), vel[k] + tilt * polar(v, w + PI / 2.0), k));
            }
        }
        Sim { t: 0.0, hub, vel, stars }
    }
    let mut sim = start();
    let params = vec![crate::slider("ความเร็วเวลา", 0.2, 3.0, 1.0, 0.1, "เท่า")];
    let mut last = 0.0f32;
    // คู่หนวดแมลงเริ่มหลังเฉียดกันครั้งแรก ตอนหางน้ำขึ้นน้ำลงยืดออกแล้ว
    let begin = if names > 0.5 { 0.0 } else { 11.0 };
    let mut goal = begin;
    Scene::new(cam(15.0, 48.0, 11.0).fit(1.2), params, move |f, c| {
        goal += (c.t - last).clamp(0.0, 0.1) * 1.6 * c.p[0];
        last = c.t;
        if goal > END {
            goal = begin;
            sim = start();
        }
        while sim.t + DT <= goal {
            let d = sim.hub[0] - sim.hub[1];
            let g = pull(d, 1.0);
            // แรงเสียดทานเชิงพลวัต ทำให้สองแกนหมุนเข้าหากันจนรวม
            let drag = 0.35 * (-d.length() * 1.1).exp();
            let rel = sim.vel[0] - sim.vel[1];
            sim.vel[0] += (g - rel * drag) * DT;
            sim.vel[1] += (-g + rel * drag) * DT;
            for k in 0..2 {
                sim.hub[k] += sim.vel[k] * DT;
            }
            let hub = sim.hub;
            for (p, v, _) in &mut sim.stars {
                *v += (pull(*p - hub[0], 1.0) + pull(*p - hub[1], 1.0)) * DT;
                *p += *v * DT;
            }
            sim.t += DT;
        }
        for (i, (p, _, k)) in sim.stars.iter().enumerate() {
            let c = if *k == 0 { [0.6, 0.78, 1.0] } else { [1.0, 0.78, 0.5] };
            f.dot(*p, 0.045 + 0.03 * ((i * 7) % 5) as f32 / 5.0, a(c, 0.55));
        }
        for (k, h) in sim.hub.iter().enumerate() {
            f.glow(*h, 1.0, [1.0, 0.85, 0.6], 0.6);
            f.anchor(if k == 0 { "a" } else { "b" }, *h);
        }
        if names > 0.5 && (sim.hub[0] - sim.hub[1]).length() > 0.8 {
            f.link(sim.hub[0] + Vec3::Y * 0.4, "ทางช้างเผือก", "milky-way");
            f.link(sim.hub[1] + Vec3::Y * 0.4, "แอนโดรเมดา", "andromeda");
        }
        // ดาวที่ถูกเหวี่ยงไกลสุดคือปลายหาง
        let far = sim.stars.iter().max_by(|x, y| x.0.length_squared().total_cmp(&y.0.length_squared()));
        f.anchor("tail", far.map_or(Vec3::Y, |s| s.0.clamp_length_max(5.0)));
        let d = (sim.hub[0] - sim.hub[1]).length();
        f.read(
            "ระยะ",
            if d < 0.4 {
                "แกนรวมกันแล้ว"
            } else if d < 1.6 {
                "กำลังชน"
            } else {
                "กำลังเข้าใกล้หรือเหวี่ยงออก"
            },
        );
    })
}
