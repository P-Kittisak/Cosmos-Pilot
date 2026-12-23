//! ภาพรวมระบบสุริยะและบริเวณต่างๆ

use crate::cloud::{CloudKind, Rng};
use crate::frame::*;
use crate::kepler::{self, PLANETS, SMALL};
use crate::{Scene, cam, choice, num, slider, toggle};
use glam::{DVec3, Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "system" => system(),
        "heliosphere" => heliosphere(),
        "belt" => belt(),
        "kuiper" => kuiper(),
        "oort" => oort(),
        "planet9" => planet9(),
        "compare" => compare(),
        "exploration" => exploration(),
        _ => return None,
    })
}

/// พิกัดสุริยวิถี (z ขึ้นเหนือ) เป็นพิกัดฉาก (y ขึ้น)
pub fn ecl(p: DVec3) -> Vec3 {
    vec3(p.x as f32, p.z as f32, -p.y as f32)
}

struct Planet {
    slug: &'static str,
    name: &'static str,
    /// รัศมี (กม.)
    km: f32,
    color: Rgb,
    mat: Mat,
}

fn planets() -> [Planet; 8] {
    let t = |name| Mat::Tex { name, tint: [1.0; 3], lon0: -180.0 };
    let p = |slug, name, km, color, mat| Planet { slug, name, km, color, mat };
    [
        p("mercury", "ดาวพุธ", 2439.7, [0.7, 0.66, 0.62], t("mercury")),
        p("venus", "ดาวศุกร์", 6051.8, [0.95, 0.8, 0.52], t("venus-atmo")),
        p("earth", "โลก", 6371.0, [0.4, 0.65, 1.0], Mat::Earth),
        p("mars", "ดาวอังคาร", 3389.5, [0.95, 0.5, 0.32], t("mars")),
        p("jupiter", "ดาวพฤหัสบดี", 69911.0, [0.9, 0.72, 0.55], t("jupiter")),
        p("saturn", "ดาวเสาร์", 58232.0, [0.93, 0.82, 0.6], t("saturn")),
        p("uranus", "ดาวยูเรนัส", 25362.0, [0.62, 0.9, 0.95], t("uranus")),
        p("neptune", "ดาวเนปจูน", 24622.0, [0.4, 0.55, 1.0], t("neptune")),
    ]
}

const DWARFS: [(&str, &str); 5] =
    [("ceres", "ซีรีส"), ("pluto", "พลูโต"), ("haumea", "เฮาเมอา"), ("makemake", "มาคีมาคี"), ("eris", "อีริส")];

fn system() -> Scene {
    let mut camera = cam(20.0, 34.0, 26.0);
    camera.near = 1.2;
    camera.far = 420.0;
    let params = vec![
        choice("มาตราส่วน", &["ดูง่าย", "ระยะและขนาดจริง"]),
        slider("ความเร็วเวลา", 0.0, 120.0, 8.0, 1.0, "วัน/วินาที"),
        toggle("ดาวเคราะห์แคระและดาวหาง", true),
    ];
    let mut jd: Option<(f64, f32)> = None;
    Scene::new(camera, params, move |f, c| {
        let (day, last) = jd.get_or_insert((c.now, c.t));
        *day += f64::from((c.t - *last).clamp(0.0, 0.2) * c.p[1]);
        *last = c.t;
        // องค์ประกอบวงโคจรชุดนี้ใช้ได้ถึง ค.ศ. 2050
        if *day > 2469807.0 {
            *day = c.now;
        }
        let day = *day;
        let real = c.pick(0) == 1;
        // โหมดดูง่ายบีบระยะด้วยรากที่สอง ทิศทางยังถูกต้อง
        let place = |p: Vec3| if real { p * 4.0 } else { p.normalize_or_zero() * p.length().sqrt() * 4.0 };
        const KM_PER_AU: f32 = 149_597_870.7;
        let size = |km: f32| if real { km / KM_PER_AU * 4.0 } else { 0.1 * (km / 6371.0).powf(0.5) + 0.03 };
        f.light = Vec3::ZERO;
        f.ambient = 0.09;
        let sun_r = if real { 695_700.0 / KM_PER_AU * 4.0 } else { 0.8 };
        f.glow(Vec3::ZERO, if real { 0.5 } else { 4.5 }, [1.0, 0.62, 0.25], 0.6);
        f.sphere(Vec3::ZERO, sun_r, Mat::Star([1.0, 0.72, 0.32], 0.3)).rot(Quat::from_rotation_y(c.t * 0.05));
        f.link(vec3(0.0, sun_r, 0.0), "ดวงอาทิตย์", "sun");
        for (p, (_, el)) in planets().iter().zip(&PLANETS) {
            let orbit: Vec<Vec3> = el.orbit(day, 160).into_iter().map(|q| place(ecl(q))).collect();
            f.path(&orbit, a(p.color, 0.3), 1.2);
            let pos = place(ecl(el.position(day)));
            let r = size(p.km);
            let spin = Quat::from_rotation_y(c.t * 0.4);
            f.sphere(pos, r, p.mat).rot(spin);
            if p.slug == "saturn" {
                let tilt = Quat::from_rotation_z(-0.466);
                f.ring(pos, tilt, r * 1.24, r * 2.27, RingKind::Saturn, 1.0).planet_r = r;
            }
            f.glow(pos, (r * 5.0).max(0.12), p.color, 0.3);
            f.link(pos + Vec3::Y * r, p.name, p.slug);
        }
        let (i, o) = (place(Vec3::X * 2.06).x, place(Vec3::X * 3.27).x);
        f.anchor("sun", vec3(0.0, -sun_r, 0.0));
        f.anchor("inner", place(vec3(-0.9, 0.0, 0.9)));
        f.anchor("belt", place(vec3(1.9, 0.0, 1.9)));
        f.anchor("outer", place(vec3(-10.0, 0.0, 10.0)));
        f.anchor("dwarf", place(vec3(26.0, 0.0, 26.0)));
        let belt = CloudKind::Belt {
            inner: i,
            outer: o,
            thick: 0.09,
            color: [0.75, 0.66, 0.55],
            count: 2600,
            gaps: true,
            seed: 4,
        };
        f.cloud(belt, Mat4::IDENTITY, 0.7, c.t * c.p[1] * 0.012);
        if c.on(2) {
            for (slug, name) in DWARFS {
                small(f, slug, name, slug, day, &place, [0.8, 0.72, 0.68], size(1000.0));
            }
            small(f, "halley", "ดาวหางฮัลเลย์", "halley", day, &place, CYAN, size(300.0));
        }
        f.read("วันที่", kepler::thai_date(day));
    })
}

#[allow(clippy::too_many_arguments)]
fn small(
    f: &mut Frame,
    key: &str,
    name: &str,
    slug: &str,
    day: f64,
    place: &impl Fn(Vec3) -> Vec3,
    color: Rgb,
    r: f32,
) {
    let Some((_, o)) = SMALL.iter().find(|s| s.0 == key) else { return };
    let orbit: Vec<Vec3> = kepler::small_orbit(o, 200).into_iter().map(|q| place(ecl(q))).collect();
    f.path(&orbit, a(color, 0.13), 1.0);
    let pos = place(ecl(kepler::small_position(o, day)));
    f.sphere(pos, r, Mat::Rock(color, color.map(|v| v * 0.6)));
    f.glow(pos, 0.14, color, 0.4);
    f.link(pos + Vec3::Y * r, name, slug);
}

fn heliosphere() -> Scene {
    Scene::new(
        cam(-25.0, 18.0, 13.0).fit(1.3),
        vec![slider("ความดันลมสุริยะ", 0.6, 1.6, 1.0, 0.05, "เท่า")],
        |f, c| {
            // ระยะที่ความดันลมสุริยะเท่ากับภายนอกแปรตามรากที่สองของความดัน
            let k = c.p[0].sqrt();
            let (ts, hp) = (1.7 * k, 2.4 * k);
            f.star(Vec3::ZERO, 0.08, [1.0, 0.8, 0.45]);
            f.sphere(Vec3::ZERO, ts, Mat::Ghost([1.0, 0.62, 0.3], 0.5));
            f.sphere(vec3(1.3 * k, 0.0, 0.0), hp, Mat::Ghost(CYAN, 0.45)).scale(vec3(1.6, 1.0, 1.0));
            let nose = 1.3 * k - hp * 1.6;
            let mut r = Rng::new(8);
            for _ in 0..500 {
                // ลมสุริยะพุ่งออก แล้วช้าลงหลังผ่าน termination shock
                let age = (r.f() + c.t * 0.1).fract();
                let d = r.dir();
                f.dot(d * ts * age, 0.03, [1.0, 0.75, 0.4, 0.5 * (1.0 - age * 0.6)]);
            }
            for _ in 0..700 {
                // ก๊าซระหว่างดาวไหลอ้อมเฮลิโอพอส
                let x = (r.f() + c.t * 0.05).fract() * 16.0 - 7.0;
                let w = r.f() * TAU;
                let b0 = 0.2 + 4.2 * r.f();
                let push = hp * 1.05 * smooth(nose - 1.6, 1.0, x);
                let b = (b0 * b0 + push * push).sqrt();
                f.dot(vec3(x, b * w.sin(), b * w.cos()), 0.035, [0.45, 0.6, 1.0, 0.35]);
            }
            for (name, key, d) in
                [("วอยเอเจอร์ 1", "v1", vec3(-0.78, 0.57, 0.2)), ("วอยเอเจอร์ 2", "v2", vec3(-0.62, -0.6, 0.45))]
            {
                let dir = d.normalize();
                let p = dir * if key == "v1" { 3.45 } else { 2.95 };
                f.trail(&(0..=20).map(|i| p * (i as f32 / 20.0)).collect::<Vec<_>>(), GREEN, 1.6);
                f.dot(p, 0.16, a(GREEN, 1.0));
                f.label(p, name);
                f.anchor(key, p);
            }
            f.anchor("shock", vec3(0.2, ts, 0.0));
            f.anchor("pause", vec3(1.3 * k, hp, 0.0));
            f.anchor("nose", vec3(nose, 0.0, 0.0));
            f.anchor("tail", vec3(1.3 * k + hp * 1.4, 0.0, 0.0));
            f.arrow(vec3(-7.0, 0.0, 0.0), vec3(-5.6, 0.0, 0.0), BLUE, 2.0);
            f.label(vec3(-7.0, 0.1, 0.0), "ก๊าซระหว่างดาว ~26 กม./วินาที");
            f.read("ระยะเฮลิโอพอสด้านหน้า", format!("~{} au", num(121.0 * k, 0)));
        },
    )
}

fn belt() -> Scene {
    let params = vec![toggle("ช่องว่างเคิร์กวูด", true), toggle("กลุ่มโทรจัน", true)];
    Scene::new(cam(10.0, 48.0, 15.0), params, |f, c| {
        f.light = Vec3::ZERO;
        f.star(Vec3::ZERO, 0.22, [1.0, 0.78, 0.4]);
        let s = 1.05; // หน่วยฉากต่อ au
        let w = |au: f32| c.t * 0.5 * au.powf(-1.5);
        for (au, name, slug, color, r) in [
            (1.0f32, "โลก", "earth", BLUE, 0.05),
            (1.524, "ดาวอังคาร", "mars", RED, 0.04),
            (5.203, "ดาวพฤหัสบดี", "jupiter", [0.9, 0.72, 0.55], 0.2),
        ] {
            f.circle(Vec3::ZERO, Quat::IDENTITY, au * s, a(color, 0.35), 1.2);
            let p = polar(au * s, w(au) + au);
            f.sphere(p, r, Mat::Rock(color, color.map(|v| v * 0.6)));
            f.link(p + Vec3::Y * r, name, slug);
        }
        let kind = CloudKind::Belt {
            inner: 2.06 * s,
            outer: 3.27 * s,
            thick: 0.13,
            color: [0.85, 0.74, 0.6],
            count: 9000,
            gaps: c.on(0),
            seed: 4,
        };
        f.cloud(kind, Mat4::IDENTITY, 1.0, c.t * 0.5);
        if c.on(1) {
            let turn = w(5.203) + 5.203;
            f.cloud(
                CloudKind::Trojans { r: 5.203 * s, color: [0.75, 0.55, 0.42] },
                Mat4::from_rotation_y(turn),
                1.0,
                0.0,
            );
        }
        let at = |au: f32, k: f32| polar(au * s, k);
        f.sphere(at(2.766, w(2.766) + 0.4), 0.06, Mat::Rock([0.6, 0.58, 0.55], [0.4, 0.38, 0.36]));
        f.link(at(2.766, w(2.766) + 0.4), "ซีรีส", "ceres");
        f.sphere(at(2.36, w(2.36) + 2.6), 0.045, Mat::Rock([0.8, 0.76, 0.7], [0.5, 0.48, 0.44]));
        f.link(at(2.36, w(2.36) + 2.6), "เวสตา", "vesta");
        f.anchor("belt", at(2.65, 5.2));
        f.anchor("kirkwood", at(2.5, 4.1));
        f.anchor("trojan", at(5.203, w(5.203) + 5.203 + PI / 3.0));
        f.anchor("hilda", at(3.97, 3.3));
    })
}

fn kuiper() -> Scene {
    Scene::new(cam(15.0, 32.0, 17.0), vec![toggle("จานกระจาย", true)], |f, c| {
        let s = 0.12;
        f.light = Vec3::ZERO;
        f.star(Vec3::ZERO, 0.1, [1.0, 0.8, 0.45]);
        for (p, (_, el)) in planets().iter().zip(&PLANETS).skip(4) {
            let o: Vec<Vec3> = el.orbit(c.now, 128).into_iter().map(|q| ecl(q) * s).collect();
            f.path(&o, a(p.color, 0.5), 1.4);
            let pos = ecl(el.position(c.now)) * s;
            f.sphere(pos, 0.08, Mat::Glow(p.color));
            f.link(pos, p.name, p.slug);
        }
        let main = CloudKind::Belt {
            inner: 39.0 * s,
            outer: 48.0 * s,
            thick: 0.32,
            color: [0.55, 0.75, 1.0],
            count: 9000,
            gaps: false,
            seed: 12,
        };
        f.cloud(main, Mat4::IDENTITY, 0.85, c.t * 2.0);
        if c.on(0) {
            let far = CloudKind::Belt {
                inner: 48.0 * s,
                outer: 95.0 * s,
                thick: 1.3,
                color: [0.75, 0.55, 0.95],
                count: 3500,
                gaps: false,
                seed: 13,
            };
            f.cloud(far, Mat4::IDENTITY, 0.45, c.t * 2.0);
        }
        for (key, name) in &DWARFS[1..] {
            small(f, key, name, key, c.now, &|p| p * s, [1.0, 0.8, 0.65], 0.05);
        }
        f.anchor("classical", polar(44.0 * s, 2.2));
        f.anchor("scattered", polar(72.0 * s, 3.4) + Vec3::Y * 0.8);
        f.anchor("resonant", polar(39.4 * s, 5.4));
        f.anchor("neptune", polar(30.07 * s, 4.2));
    })
}

fn oort() -> Scene {
    Scene::new(cam(20.0, 20.0, 11.0), vec![], |f, c| {
        f.glow(Vec3::ZERO, 0.7, [1.0, 0.8, 0.5], 0.8);
        f.dot(Vec3::ZERO, 0.08, a(WHITE, 1.0));
        let turn = Mat4::from_rotation_y(c.t * 0.01);
        f.cloud(
            CloudKind::Shell { inner: 2.2, outer: 3.6, color: [0.6, 0.78, 1.0], count: 16000, size: 0.022, seed: 3 },
            turn,
            0.75,
            0.0,
        );
        f.cloud(
            CloudKind::Belt {
                inner: 0.35,
                outer: 1.7,
                thick: 0.28,
                color: [0.9, 0.75, 0.6],
                count: 6000,
                gaps: false,
                seed: 5,
            },
            turn,
            0.55,
            0.0,
        );
        // ดาวหางคาบยาวที่ถูกรบกวนให้ตกเข้ามา
        for k in 0..5 {
            let mut r = Rng::new(40 + k);
            let dir = r.dir();
            let side = dir.any_orthonormal_vector();
            let e = 0.985;
            let at = |ea: f32| (dir * (e - ea.cos()) + side * (1.0 - e * e).sqrt() * ea.sin()) * 1.6;
            let m = f64::from((c.t * 0.02 + r.f()).fract() * TAU);
            let ea = kepler::eccentric_anomaly(m, f64::from(e)) as f32;
            let pts: Vec<Vec3> = (0..30).map(|i| at(ea - 0.02 * (30 - i) as f32)).collect();
            f.trail(&pts, CYAN, 1.8);
            let p = at(ea);
            f.dot(p, 0.09, a(WHITE, 0.9));
            if k == 0 {
                f.anchor("comet", p);
            }
        }
        f.anchor("outer", vec3(1.8, 2.4, 0.5));
        f.anchor("inner", vec3(-1.2, 0.1, 0.6));
        f.anchor("sun", Vec3::ZERO);
        f.label(vec3(0.0, -0.25, 0.0), "ระบบดาวเคราะห์ทั้งหมดอยู่ในจุดนี้");
    })
}

fn planet9() -> Scene {
    Scene::new(cam(0.0, 55.0, 15.0).fit(1.25), vec![toggle("วงโคจรสมมติ", true)], |f, c| {
        let s = 0.0085;
        f.star(Vec3::ZERO, 0.06, [1.0, 0.8, 0.45]);
        f.circle(Vec3::ZERO, Quat::IDENTITY, 30.07 * s, a(BLUE, 0.7), 1.2);
        // a, e, i, Ω, ω ของวัตถุไกลโพ้นที่รู้จัก (ค่าโดยประมาณ)
        const FAR: [(&str, [f64; 5]); 6] = [
            ("เซดนา", [506.0, 0.849, 11.9, 144.4, 311.3]),
            ("2012 VP113", [262.0, 0.69, 24.1, 90.8, 293.8]),
            ("2004 VN112", [327.0, 0.85, 25.6, 66.0, 326.8]),
            ("2010 GB174", [351.0, 0.86, 21.6, 130.7, 347.3]),
            ("2013 SY99", [735.0, 0.93, 4.2, 29.5, 32.1]),
            ("2015 TG387", [1085.0, 0.94, 11.7, 301.0, 118.0]),
        ];
        for (i, (name, [ax, e, inc, node, peri])) in FAR.iter().enumerate() {
            let at = |ea: f64| ecl(kepler::on_orbit(*ax, *e, *inc, *node, *peri, ea)) * s;
            let pts: Vec<Vec3> = (0..=140).map(|k| at(f64::from(k) / 140.0 * std::f64::consts::TAU)).collect();
            f.path(&pts, a(AMBER, 0.45), 1.3);
            let ea = kepler::eccentric_anomaly(f64::from(c.t) * 0.03 + i as f64, *e);
            f.dot(at(ea), 0.12, a(AMBER, 1.0));
            f.label(at(std::f64::consts::PI), *name);
            if i == 0 {
                f.anchor("etno", at(2.3));
            }
        }
        if c.on(0) {
            let at = |ea: f64| ecl(kepler::on_orbit(500.0, 0.25, 20.0, 100.0, 150.0, ea)) * s;
            let pts: Vec<Vec3> = (0..=140).map(|k| at(f64::from(k) / 140.0 * std::f64::consts::TAU)).collect();
            for w in pts.chunks(2) {
                f.path(w, a(CYAN, 0.8), 1.8);
            }
            let p = at(f64::from(c.t) * 0.02 + 2.6);
            f.sphere(p, 0.16, Mat::Gas([0.35, 0.5, 0.8], [0.2, 0.3, 0.6]));
            f.anchor("p9", p);
        } else {
            f.anchor("p9", ecl(kepler::on_orbit(500.0, 0.25, 20.0, 100.0, 150.0, 2.6)) * s);
        }
        f.anchor("neptune", polar(30.07 * s, 1.0));
        f.label(vec3(0.0, 0.0, 30.07 * s), "วงโคจรเนปจูน");
    })
}

fn compare() -> Scene {
    let params = vec![choice("เรียงแถว", &["ดาวเคราะห์", "ดวงจันทร์และดาวเคราะห์แคระ"]), toggle("ขอบดวงอาทิตย์", true)];
    Scene::new(cam(0.0, 8.0, 13.0).fit(2.3), params, |f, c| {
        let spin = Quat::from_rotation_y(c.t * 0.2);
        f.light = vec3(20.0, 40.0, 80.0);
        f.ambient = 0.12;
        if c.pick(0) == 0 {
            let unit = 1.7 / 69911.0;
            let mut x = -5.6;
            for p in planets() {
                let r = p.km * unit;
                let half = if p.slug == "saturn" { r * 1.75 } else { r.max(0.13) };
                x += half + 0.1;
                let pos = vec3(x, 0.0, 0.0);
                f.sphere(pos, r, p.mat).rot(spin);
                if p.slug == "saturn" {
                    f.ring(
                        pos,
                        Quat::from_rotation_z(0.2) * Quat::from_rotation_x(0.35),
                        r * 1.24,
                        r * 2.27,
                        RingKind::Saturn,
                        1.0,
                    )
                    .planet_r = r;
                }
                f.link(pos + Vec3::Y * (r + 0.06), p.name, p.slug);
                f.anchor(p.slug, pos + Vec3::Z * r);
                x += half + 0.1;
            }
            if c.on(1) {
                let r = 695_700.0 * unit;
                f.sphere(vec3(-r - 9.0, 0.0, -2.0), r, Mat::Star([1.0, 0.72, 0.32], 0.3));
                f.link(vec3(-6.9, 2.4, 0.0), "ขอบดวงอาทิตย์", "sun");
            }
        } else {
            let t = |name, tint, lon0| Mat::Tex { name, tint, lon0 };
            let one = [1.0; 3];
            let row = [
                ("แกนีมีด", "ganymede", 2634.1, t("ganymede", [0.95, 0.88, 0.8], 0.0)),
                ("ไททัน", "titan", 2574.7, t("titan", [0.95, 0.66, 0.34], 0.0)),
                ("คัลลิสโต", "callisto", 2410.3, t("callisto", [0.72, 0.65, 0.58], 0.0)),
                ("ไอโอ", "io", 1821.6, t("io", one, 0.0)),
                ("ดวงจันทร์", "moon", 1737.4, t("moon", one, 0.0)),
                ("ยูโรปา", "europa", 1560.8, t("europa", [1.25, 1.14, 1.0], 0.0)),
                ("ไทรทัน", "triton", 1353.4, t("triton", one, 0.0)),
                ("พลูโต", "pluto", 1188.3, t("pluto", one, 0.0)),
                ("อีริส", "eris", 1163.0, Mat::Ice([0.96, 0.95, 0.93], [0.8, 0.76, 0.72])),
                ("ซีรีส", "ceres", 469.7, t("ceres", [0.62, 0.6, 0.57], 0.0)),
            ];
            let mut x = -5.4;
            for (name, slug, km, mat) in row {
                let r = km / 2634.1 * 0.8;
                x += r + 0.07;
                f.sphere(vec3(x, 0.0, 0.0), r, mat).rot(spin);
                f.link(vec3(x, r + 0.05, 0.0), name, slug);
                x += r + 0.07;
            }
        }
    })
}

fn exploration() -> Scene {
    Scene::new(cam(25.0, 38.0, 18.0), vec![slider("ปี ค.ศ.", 1977.0, 2030.0, 2026.0, 0.5, "")], |f, c| {
        let year = c.p[0];
        let place = |au: f32| au.sqrt() * 0.75;
        f.light = Vec3::ZERO;
        f.star(Vec3::ZERO, 0.18, [1.0, 0.8, 0.45]);
        let jd = f64::from(year - 2000.0) * 365.25 + kepler::J2000;
        for (p, (_, el)) in planets().iter().zip(&PLANETS) {
            let sq = |q: DVec3| ecl(q).normalize_or_zero() * place(q.length() as f32);
            let o: Vec<Vec3> = el.orbit(jd, 96).into_iter().map(sq).collect();
            f.path(&o, a(p.color, 0.3), 1.0);
            let pos = sq(el.position(jd));
            f.sphere(pos, 0.07, Mat::Glow(p.color));
            f.link(pos, p.name, p.slug);
        }
        f.circle(Vec3::ZERO, Quat::IDENTITY, place(121.0), a(CYAN, 0.35), 1.5);
        f.label(polar(place(121.0), 0.3), "เฮลิโอพอส (~121 au)");
        // ปีที่ปล่อย, ความเร็วหนีออก (au/ปี), ทิศในสุริยวิถี (ลองจิจูด, ละติจูด), จุดที่ผ่าน (ปี, au)
        type Probe = (&'static str, &'static str, f32, f32, f32, f32, &'static [(f32, f32)]);
        const PROBES: [Probe; 4] = [
            ("วอยเอเจอร์ 1", "v1", 1977.7, 3.57, 255.0, 35.0, &[(1979.2, 5.2), (1980.9, 9.5)]),
            (
                "วอยเอเจอร์ 2",
                "v2",
                1977.6,
                3.22,
                290.0,
                -35.0,
                &[(1979.5, 5.2), (1981.7, 9.6), (1986.1, 19.2), (1989.7, 30.2)],
            ),
            ("นิวฮอไรซันส์", "nh", 2006.05, 2.93, 293.0, 2.0, &[(2007.2, 5.2), (2015.5, 32.9), (2019.0, 43.4)]),
            ("ไพโอเนียร์ 10", "p10", 1977.0, 2.54, 76.0, 3.0, &[(1977.0, 13.0), (1983.5, 30.0)]),
        ];
        for (name, key, launch, speed, lon, lat, legs) in PROBES {
            let dist = |y: f32| {
                let mut prev = (launch, 1.0);
                for &leg in legs {
                    if y < leg.0 {
                        return prev.1 + (leg.1 - prev.1) * ((y - prev.0) / (leg.0 - prev.0)).clamp(0.0, 1.0);
                    }
                    prev = leg;
                }
                prev.1 + (y - prev.0) * speed
            };
            let at = |y: f32| {
                let d = dist(y);
                // เลี้ยวโค้งในช่วงแรก แล้วมุ่งหน้าไปตามทิศปัจจุบัน
                let bend = 95.0 * (-(d - 1.0) / 9.0).exp();
                lat_lon(lat * smooth(8.0, 40.0, d), lon - bend) * place(d)
            };
            let shown = year.max(launch);
            let pts: Vec<Vec3> = (0..=70).map(|i| at(launch + (shown - launch) * i as f32 / 70.0)).collect();
            f.trail(&pts, GREEN, 2.0);
            let p = at(shown);
            f.anchor(key, p);
            if year >= launch {
                f.dot(p, 0.2, a(GREEN, 1.0));
                f.label(p, name);
                if key == "v1" {
                    f.read("วอยเอเจอร์ 1 ห่างดวงอาทิตย์", format!("~{} au", num(dist(shown), 0)));
                }
                if key == "nh" {
                    f.read("นิวฮอไรซันส์", format!("~{} au", num(dist(shown), 0)));
                }
            }
        }
    })
}
