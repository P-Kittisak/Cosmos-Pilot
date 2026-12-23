//! ปรากฏการณ์ที่เห็นจากโลก

use crate::body::arch;
use crate::cloud::Rng;
use crate::frame::*;
use crate::{Scene, cam, choice, num, slider, toggle};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const MOON: Mat = Mat::Tex { name: "moon", tint: [1.0; 3], lon0: -180.0 };

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "eclipse-solar" => solar_eclipse(),
        "eclipse-lunar" => lunar_eclipse(),
        "phases" => phases(),
        "seasons" => seasons(),
        "tides" => tides(),
        "precession" => precession(),
        "retrograde" => retrograde(),
        "meteor" => meteor(),
        "magnetosphere" => magnetosphere(),
        "solar-activity" => solar_activity(),
        _ => return None,
    })
}

fn earth(f: &mut Frame, pos: Vec3, r: f32, rot: Quat) -> &mut Sphere {
    f.sphere(pos, r * 1.012, Mat::Clouds("earth-clouds")).rot(rot);
    f.sphere(pos, r, Mat::Earth).rot(rot).air([0.35, 0.62, 1.0], 0.035)
}

fn solar_eclipse() -> Scene {
    let params = vec![
        slider("ระยะดวงจันทร์", 356.0, 407.0, 362.0, 1.0, "พัน กม."),
        slider("เยื้องจากแนวดวงอาทิตย์", -1.5, 1.5, 0.0, 0.05, "รัศมีโลก"),
    ];
    let mut camera = cam(-38.0, 14.0, 8.0).fit(1.6);
    camera.near = 2.0;
    Scene::new(camera, params, |f, c| {
        let km = c.p[0] * 1000.0;
        let sun = vec3(-60.0, 0.0, 0.0);
        f.light = sun;
        f.ambient = 0.03;
        let moon = vec3(-2.7, c.p[1], 0.9 * (c.t * 0.22).sin());
        let e = vec3(2.5, 0.0, 0.0);
        // เงามืดยาวราว 374,000 กม. จากดวงจันทร์ (รัศมีดวงจันทร์ × ระยะดวงอาทิตย์ ÷ ผลต่างรัศมี)
        let umbra_len = 1737.4 * 149.2e6 / (695_700.0 - 1737.4);
        let gap = km - 6371.0;
        let umbra_km = 1737.4 * (1.0 - gap / umbra_len);
        let total = umbra_km > 0.0;
        // ขนาดเชิงมุมของดวงจันทร์เทียบกับดวงอาทิตย์ กำหนดความเข้มของเงาบนผิวโลก
        let r = 0.27;
        earth(f, e, 1.0, Quat::from_rotation_y(c.t * 0.05 + 1.8)).shade(moon, r);
        f.sphere(moon, r, MOON).rot(Quat::from_rotation_y(PI));
        let tip = moon + Vec3::X * if total { 4.3 } else { 3.4 };
        let dark = [0.02, 0.02, 0.05, 0.55];
        f.cone_fade(moon, tip, r, 0.02, dark, [0.02, 0.02, 0.05, 0.35]);
        let wide = moon + Vec3::X * 4.4;
        f.cone_fade(moon, wide, r, 0.72, [1.0, 0.75, 0.4, 0.14], [1.0, 0.75, 0.4, 0.05]);
        if !total {
            f.cone_fade(tip, moon + Vec3::X * 4.4, 0.02, 0.09, [1.0, 0.45, 0.2, 0.3], [1.0, 0.45, 0.2, 0.3]);
        }
        for k in -3..=3 {
            let y = k as f32 * 0.42;
            f.line(vec3(-6.4, y, 0.0), vec3(-3.7, y, 0.0), a(AMBER, 0.35), 1.5);
        }
        f.label(vec3(-5.4, 1.5, 0.0), "แสงจากดวงอาทิตย์");
        f.anchor("moon", moon + Vec3::Y * r);
        f.anchor("umbra", moon + Vec3::X * 2.2);
        f.anchor("penumbra", moon + vec3(3.0, 0.5, 0.0));
        f.anchor("earth", e + vec3(-0.2, 1.0, 0.0));
        let hit = (moon.y * moon.y + moon.z * moon.z).sqrt();
        f.read(
            "ชนิดของอุปราคา",
            match () {
                () if hit > 1.55 => "เงาไม่โดนโลก",
                () if hit > 1.0 => "บางส่วน",
                () if total => "เต็มดวง",
                () => "วงแหวน",
            },
        );
        if hit <= 1.0 {
            f.read("ความกว้างของเงามืด", format!("~{} กม.", num(2.0 * umbra_km.abs(), 0)));
        }
        f.read("ขนาดดวงจันทร์ : ดวงอาทิตย์", num((1737.4 / gap) / (695_700.0 / 149.6e6), 3));
    })
}

fn lunar_eclipse() -> Scene {
    let mut camera = cam(-30.0, 16.0, 9.5).fit(1.6);
    camera.near = 2.0;
    Scene::new(
        camera,
        vec![slider("เยื้องจากกลางเงา", 0.0, 2.0, 0.2, 0.05, "รัศมีโลก"), toggle("เคลื่อนที่", true)],
        |f, c| {
            f.light = vec3(-60.0, 0.0, 0.0);
            f.ambient = 0.03;
            earth(f, vec3(-2.6, 0.0, 0.0), 1.0, Quat::from_rotation_y(c.t * 0.05));
            // ที่ระยะดวงจันทร์ เงามืดของโลกมีรัศมี ~0.72 และเงามัว ~1.28 เท่าของรัศมีโลก
            let (umbra, penumbra) = (0.72, 1.28);
            let x = 3.0;
            let z = if c.on(1) { (c.cycle(26.0) * 2.0 - 1.0) * 2.6 } else { 0.0 };
            let moon = vec3(x, c.p[0], z);
            let d = (moon.y * moon.y + z * z).sqrt();
            let r = 0.273;
            let deep = smooth(umbra + r, umbra - r, d);
            let half = smooth(penumbra + r, umbra, d);
            let tint = mix(mix([1.0; 3], [0.55, 0.55, 0.58], half), [0.62, 0.16, 0.07], deep);
            f.sphere(moon, r, Mat::Tex { name: "moon", tint, lon0: -180.0 }).rot(Quat::from_rotation_y(PI));
            f.cone_fade(
                vec3(-2.6, 0.0, 0.0),
                vec3(x + 1.2, 0.0, 0.0),
                1.0,
                0.66,
                [0.05, 0.03, 0.05, 0.45],
                [0.35, 0.08, 0.04, 0.3],
            );
            f.cone_fade(
                vec3(-2.6, 0.0, 0.0),
                vec3(x + 1.2, 0.0, 0.0),
                1.0,
                1.34,
                [1.0, 0.7, 0.4, 0.1],
                [1.0, 0.7, 0.4, 0.04],
            );
            let face = Quat::from_rotation_z(PI / 2.0);
            f.circle(vec3(x, 0.0, 0.0), face, umbra, a(RED, 0.6), 1.4);
            f.circle(vec3(x, 0.0, 0.0), face, penumbra, a(AMBER, 0.35), 1.2);
            f.dashed(vec3(x, c.p[0], -2.6), vec3(x, c.p[0], 2.6), a(GREY, 0.4), 1.0);
            f.anchor("umbra", vec3(0.8, 0.55, 0.0));
            f.anchor("penumbra", vec3(1.6, 1.15, 0.0));
            f.anchor("moon", moon + Vec3::Y * r);
            f.anchor("air", vec3(-2.6, 1.0, 0.0));
            f.read(
                "ระยะของอุปราคา",
                match () {
                    () if d + r < umbra => "เต็มดวง ดวงจันทร์สีแดงอิฐ",
                    () if d - r < umbra => "บางส่วน",
                    () if d - r < penumbra => "เงามัว สังเกตยาก",
                    () => "นอกเงา",
                },
            );
        },
    )
}

fn phases() -> Scene {
    let params = vec![slider("อายุดวงจันทร์", 0.0, 29.5, 7.4, 0.1, "วัน"), toggle("เดินเอง", true)];
    Scene::new(cam(0.0, 50.0, 10.5).fit(1.3), params, |f, c| {
        let age = if c.on(1) { (c.p[0] + c.t * 0.8).rem_euclid(29.53) } else { c.p[0] };
        let w = age / 29.53 * TAU;
        f.light = vec3(80.0, 0.0, 0.0);
        f.ambient = 0.03;
        let hub = vec3(-1.4, 0.0, 0.0);
        earth(f, hub, 0.55, Quat::from_rotation_y(c.t * 0.3));
        f.circle(hub, Quat::IDENTITY, 2.5, a(GREY, 0.4), 1.2);
        for (key, k, name) in
            [("new", 0.0, "จันทร์ดับ"), ("first", 0.25, "ขึ้น 8 ค่ำ"), ("full", 0.5, "เพ็ญ"), ("last", 0.75, "แรม 8 ค่ำ")]
        {
            let p = hub + polar(2.5, k * TAU);
            f.sphere(p, 0.13, MOON).rot(Quat::from_rotation_y(k * TAU + PI));
            f.label(p + Vec3::Y * 0.18, name);
            f.anchor(key, p);
        }
        let p = hub + polar(2.5, w);
        f.sphere(p, 0.24, MOON).rot(Quat::from_rotation_y(w + PI));
        f.line(hub, p, a(CYAN, 0.5), 1.4);
        // ภาพที่เห็นจากโลก: ดวงเดียวกัน แสงมาจากมุมเดียวกัน แต่หันหน้าหากล้อง
        let big = vec3(3.3, 0.0, 0.6);
        let to_eye = (c.eye - big).normalize();
        let right = Vec3::Y.cross(to_eye).normalize();
        let up = to_eye.cross(right);
        let face = Quat::from_mat3(&glam::Mat3::from_cols(to_eye, up, -right));
        let lit = 0.5 * (1.0 - w.cos());
        // แสงบนดวงใหญ่กำหนดเองให้ตรงกับมุมที่เห็นจากโลก
        let dir = right * w.sin() - to_eye * w.cos();
        f.sphere(big, 1.0, MOON).rot(face).lit_from = Some(big + dir * 50.0);
        f.label(big + up * 1.15, "ที่เห็นจากโลก (ซีกเหนือ)");
        f.anchor("view", big - up * 0.98 + to_eye * 0.2);
        for k in -2..=2 {
            f.arrow(vec3(6.4, 0.0, k as f32 * 0.8 - 2.4), vec3(5.5, 0.0, k as f32 * 0.8 - 2.4), AMBER, 1.6);
        }
        f.label(vec3(6.4, 0.3, -2.4), "แสงอาทิตย์");
        let name = match age / 29.53 {
            x if !(0.02..0.98).contains(&x) => "จันทร์ดับ",
            x if x < 0.23 => "ข้างขึ้น เสี้ยว",
            x if x < 0.27 => "ขึ้น 8 ค่ำ ครึ่งดวง",
            x if x < 0.48 => "ข้างขึ้น ค่อนดวง",
            x if x < 0.52 => "จันทร์เพ็ญ",
            x if x < 0.73 => "ข้างแรม ค่อนดวง",
            x if x < 0.77 => "แรม 8 ค่ำ ครึ่งดวง",
            _ => "ข้างแรม เสี้ยว",
        };
        f.read("ดิถี", name);
        f.read("ส่วนสว่าง", format!("{}%", num(lit * 100.0, 0)));
        f.read("อายุ", format!("{} วัน", num(age, 1)));
    })
}

/// ความยาวกลางวัน (ชั่วโมง) ไม่คิดการหักเหของบรรยากาศ
pub fn day_length(lat_deg: f32, decl: f32) -> f32 {
    let x = -(lat_deg.to_radians().tan() * decl.tan());
    24.0 / PI * x.clamp(-1.0, 1.0).acos()
}

fn seasons() -> Scene {
    let params =
        vec![slider("ความเอียงแกนโลก", 0.0, 45.0, 23.4, 0.2, "°"), slider("ละติจูด", -66.0, 66.0, 13.8, 0.2, "°")];
    Scene::new(cam(0.0, 28.0, 12.0).fit(1.4), params, |f, c| {
        f.light = Vec3::ZERO;
        f.ambient = 0.05;
        f.star(Vec3::ZERO, 0.55, [1.0, 0.78, 0.4]);
        let tilt = c.p[0].to_radians();
        let axis = Quat::from_rotation_z(-tilt);
        let r = 4.2;
        f.circle(Vec3::ZERO, Quat::IDENTITY, r, a(BLUE, 0.4), 1.4);
        // แกนเอียงไปทาง +x: ตำแหน่ง -x คือซีกเหนือหันเข้าหาดวงอาทิตย์
        for (key, w, name) in
            [("jun", PI, "มิ.ย."), ("sep", 1.5 * PI, "ก.ย."), ("dec", 0.0, "ธ.ค."), ("mar", 0.5 * PI, "มี.ค.")]
        {
            let p = polar(r, w);
            f.sphere(p, 0.34, Mat::Earth).rot(axis * Quat::from_rotation_y(c.t * 0.5));
            f.line(p - axis * Vec3::Y * 0.55, p + axis * Vec3::Y * 0.55, a(WHITE, 0.7), 1.6);
            f.label(p + Vec3::Y * 0.6, name);
            f.anchor(key, p + Vec3::Y * 0.34);
        }
        let w = c.t * 0.18 + PI;
        let p = polar(r, w);
        earth(f, p, 0.5, axis * Quat::from_rotation_y(c.t * 1.5));
        f.line(p - axis * Vec3::Y * 0.85, p + axis * Vec3::Y * 0.85, a(CYAN, 0.9), 2.0);
        let lat = c.p[1].to_radians();
        f.circle(p + axis * Vec3::Y * 0.5 * lat.sin(), axis, 0.508 * lat.cos(), a(AMBER, 1.0), 2.0);
        f.anchor("axis", p + axis * Vec3::Y * 0.85);
        let decl = (axis * Vec3::Y).dot(-p.normalize()).asin();
        let day = day_length(c.p[1], decl);
        f.read("กลางวันที่ละติจูดนี้", format!("{} ชม.", num(day, 1)));
        f.read("ดวงอาทิตย์เที่ยงวันสูง", format!("{}°", num(90.0 - (c.p[1] - decl.to_degrees()).abs(), 0)));
        let month = ((w - PI) / TAU * 12.0 + 5.7).rem_euclid(12.0) as usize;
        f.read(
            "ช่วงเดือน",
            ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."]
                [month.min(11)],
        );
    })
}

fn tides() -> Scene {
    let params = vec![slider("มุมดวงจันทร์กับดวงอาทิตย์", 0.0, 180.0, 0.0, 1.0, "°"), toggle("เดินเอง", true)];
    Scene::new(cam(0.0, 62.0, 9.5), params, |f, c| {
        let w = c.p[0].to_radians() + if c.on(1) { c.t * 0.16 } else { 0.0 };
        f.light = vec3(80.0, 0.0, 0.0);
        let moon = polar(3.6, w);
        // แรงไทดัลของดวงอาทิตย์ราว 46% ของดวงจันทร์
        let (m, s) = (1.0f32, 0.46f32);
        let (x, y) = (m * (2.0 * w).cos() + s, m * (2.0 * w).sin());
        let amp = (x * x + y * y).sqrt();
        let dir = 0.5 * y.atan2(x);
        let k = 0.17 * amp;
        f.sphere(Vec3::ZERO, 1.03, Mat::Ghost([0.25, 0.6, 1.0], 0.95))
            .scale(vec3(1.0 + k, 1.0 - k * 0.3, 1.0 - k * 0.45))
            .rot(Quat::from_rotation_y(dir));
        f.sphere(Vec3::ZERO, 0.9, Mat::Earth).rot(Quat::from_rotation_y(c.t * 0.5));
        f.circle(Vec3::ZERO, Quat::IDENTITY, 3.6, a(GREY, 0.35), 1.0);
        f.sphere(moon, 0.27, MOON).rot(Quat::from_rotation_y(w + PI));
        f.arrow(moon * 0.62, moon * 0.84, CYAN, 2.0);
        for q in -1..=1 {
            f.arrow(vec3(5.6, 0.0, q as f32 * 0.5), vec3(4.6, 0.0, q as f32 * 0.5), AMBER, 1.6);
        }
        f.label(vec3(5.6, 0.2, 0.0), "ทิศดวงอาทิตย์");
        let bulge = polar(1.03 + k, dir);
        let near = if bulge.dot(moon) >= 0.0 { bulge } else { -bulge };
        f.anchor("near", near);
        f.anchor("far", -near);
        f.anchor("low", polar(1.0, dir + PI / 2.0));
        f.anchor("moon", moon + Vec3::Y * 0.27);
        f.read(
            "ชนิดน้ำ",
            if amp > 1.3 {
                "น้ำเกิด (ช่วงต่างมากสุด)"
            } else if amp < 0.72 {
                "น้ำตาย (ช่วงต่างน้อยสุด)"
            } else {
                "ระหว่างน้ำเกิดกับน้ำตาย"
            },
        );
        f.read("แรงรวมเทียบดวงจันทร์อย่างเดียว", format!("{} เท่า", num(amp, 2)));
    })
}

fn precession() -> Scene {
    Scene::new(
        cam(25.0, 14.0, 10.2),
        vec![slider("ปี ค.ศ.", -11000.0, 15000.0, 2026.0, 50.0, ""), toggle("เดินเอง", false)],
        |f, c| {
            let year = if c.on(1) { (c.p[0] + c.t * 600.0 + 11000.0).rem_euclid(26000.0) - 11000.0 } else { c.p[0] };
            let w = -(year - 2100.0) / 25772.0 * TAU;
            let tilt = 23.44f32.to_radians();
            let dir = Quat::from_rotation_y(w) * vec3(tilt.sin(), tilt.cos(), 0.0);
            let rot = Quat::from_rotation_arc(Vec3::Y, dir);
            let base = Vec3::Y * -2.2;
            earth(f, base, 1.0, rot * Quat::from_rotation_y(c.t * 0.6));
            f.line(base - dir * 1.5, base + dir * 4.6, a(CYAN, 0.9), 2.2);
            f.dashed(base, base + Vec3::Y * 4.6, a(GREY, 0.5), 1.2);
            let top = base + Vec3::Y * 4.6 * tilt.cos();
            let r = 4.6 * tilt.sin();
            f.circle(top, Quat::IDENTITY, r, a(AMBER, 0.7), 1.6);
            f.cone(base, top, 0.0, r, [1.0, 0.7, 0.35, 0.07]);
            // ดาวใกล้เส้นทางขั้วฟ้าเหนือ (ปีที่ใกล้สุด, ระยะเยื้องจากเส้นทาง)
            for (name, key, y, off) in [
                ("ดาวเหนือ (Polaris)", "polaris", 2100.0, 0.02),
                ("เวกา", "vega", 13700.0, 0.2),
                ("ทูบัน", "thuban", -2800.0, 0.0),
                ("แกมมา เซฟีอัส", "errai", 4200.0, 0.04),
            ] {
                let p = top + polar(r * (1.0 - off), -(y - 2100.0) / 25772.0 * TAU);
                f.dot(p, 0.22, a(WHITE, 1.0));
                f.label(p, name);
                f.anchor(key, p);
            }
            f.anchor("axis", base + dir * 2.4);
            let best = [("ดาวเหนือ (Polaris)", 2100.0), ("เวกา", 13700.0), ("ทูบัน", -2800.0), ("แกมมา เซฟีอัส", 4200.0)]
                .into_iter()
                .min_by(|x, y| (x.1 - year).abs().total_cmp(&(y.1 - year).abs()));
            f.read(
                "ปี",
                if year < 1.0 {
                    format!("{} ก่อน ค.ศ.", num(1.0 - year, 0))
                } else {
                    format!("ค.ศ. {}", year.round())
                },
            );
            if let Some((name, y)) = best {
                f.read(
                    "ดาวใกล้ขั้วฟ้าที่สุด",
                    if (y - year).abs() < 1600.0 {
                        name
                    } else {
                        "ไม่มีดาวสว่างใกล้ขั้ว"
                    },
                );
            }
        },
    )
}

fn retrograde() -> Scene {
    Scene::new(
        cam(0.0, 58.0, 13.0),
        vec![slider("ความเร็วเวลา", 5.0, 60.0, 22.0, 1.0, "วัน/วินาที")],
        |f, c| {
            f.light = Vec3::ZERO;
            f.star(Vec3::ZERO, 0.25, [1.0, 0.78, 0.4]);
            let hub = Vec3::ZERO;
            let span = 520.0;
            let day = (c.t * c.p[0]).rem_euclid(span) - span / 2.0;
            // วันที่ 0 คือวันที่โลกแซงดาวอังคาร (ตรงข้ามดวงอาทิตย์)
            let earth_at = |d: f32| hub + polar(1.35, d / 365.25 * TAU);
            let mars_at =
                |d: f32| hub + polar(1.35 * 1.524, d / 686.98 * TAU) + Vec3::Y * (d / 686.98 * TAU + 0.6).sin() * 0.08;
            let sky = |d: f32| {
                let dir = (mars_at(d) - earth_at(d)).normalize();
                dir * 5.6
            };
            f.circle(hub, Quat::IDENTITY, 1.35, a(BLUE, 0.5), 1.4);
            f.circle(hub, Quat::IDENTITY, 1.35 * 1.524, a(RED, 0.5), 1.4);
            let n = 180;
            let pts: Vec<Vec3> = (0..=n).map(|i| sky(-span / 2.0 + (day + span / 2.0) * i as f32 / n as f32)).collect();
            for (i, w) in pts.windows(2).enumerate() {
                // ทิศย้อนกลับเมื่อมุมลดลง
                let back = w[0].cross(w[1]).y < 0.0;
                let _ = i;
                f.line(
                    w[0] + Vec3::Y * w[0].y * 6.0,
                    w[1] + Vec3::Y * w[1].y * 6.0,
                    a(if back { AMBER } else { RED }, 0.95),
                    2.6,
                );
            }
            let (e, m, s) = (earth_at(day), mars_at(day), sky(day));
            let s = s + Vec3::Y * s.y * 6.0;
            f.sphere(e, 0.16, Mat::Earth);
            f.sphere(m, 0.12, Mat::Tex { name: "mars", tint: [1.0; 3], lon0: -180.0 });
            f.line(e, s, a(WHITE, 0.45), 1.2);
            f.dot(s, 0.3, a(RED, 1.0));
            let mut r = Rng::new(10);
            for _ in 0..160 {
                f.dot(polar(5.9, r.f() * TAU) + Vec3::Y * r.gauss() * 0.7, 0.05 + 0.05 * r.f(), a(WHITE, 0.7));
            }
            f.anchor("earth", e);
            f.anchor("mars", m);
            f.anchor("sky", s);
            f.anchor("loop", sky(0.0));
            let back = sky(day - 1.0).cross(sky(day + 1.0)).y < 0.0;
            f.read("ดาวอังคารบนฟ้า", if back { "เดินถอยหลัง" } else { "เดินหน้า" });
            f.read("เทียบวันที่โลกแซง", format!("{}{} วัน", if day >= 0.0 { "+" } else { "" }, num(day, 0)));
        },
    )
}

fn meteor() -> Scene {
    Scene::new(
        cam(30.0, 30.0, 9.0).fit(1.5),
        vec![slider("ความหนาแน่นสายธาร", 0.1, 1.0, 0.6, 0.05, "")],
        |f, c| {
            let sun = vec3(1.3, 0.0, 0.0);
            f.light = sun;
            f.star(sun, 0.3, [1.0, 0.78, 0.4]);
            f.circle(sun, Quat::IDENTITY, 3.8, a(BLUE, 0.35), 1.2);
            // วงโคจรดาวหางวงรี เอียง ตัดวงโคจรโลก
            let (ax, e) = (4.6f32, 0.72f32);
            let tilt = Quat::from_rotation_x(0.75) * Quat::from_rotation_y(-0.45);
            let at = |w: f32| sun + tilt * vec3(ax * (w.cos() - e), 0.0, -ax * (1.0 - e * e).sqrt() * w.sin());
            let orbit: Vec<Vec3> = (0..=120).map(|i| at(i as f32 / 120.0 * TAU)).collect();
            f.path(&orbit, a(CYAN, 0.3), 1.2);
            let mut r = Rng::new(23);
            for _ in 0..(1500.0 * c.p[0]) as usize {
                let w = (r.f() + c.t * 0.01).fract() * TAU;
                f.dot(at(w) + r.dir() * r.gauss() * 0.09, 0.025 + 0.02 * r.f(), [0.85, 0.8, 0.7, 0.6]);
            }
            let comet = at(c.t * 0.06 + 2.4);
            let away = (comet - sun).normalize();
            f.dot(comet, 0.35, a(CYAN, 0.8));
            for i in 0..40 {
                f.dot(comet + away * i as f32 * 0.03, 0.14, a(CYAN, 0.12 * (1.0 - i as f32 / 40.0)));
            }
            // จุดที่สายธารตัดระนาบวงโคจรโลก
            let node = orbit.iter().copied().min_by(|p, q| {
                let g = |v: &Vec3| ((*v - sun).length() - 3.8).abs() + v.y.abs();
                g(p).total_cmp(&g(q))
            });
            let ep = node.unwrap_or(Vec3::ZERO);
            earth(f, ep, 0.42, Quat::from_rotation_y(c.t * 0.3));
            let flow = (at(0.02) - at(0.0)).normalize();
            for i in 0..14 {
                let age = (r.f() + c.t * 0.7).fract();
                let d = (Vec3::Y * 0.5 + r.dir()).normalize();
                let hit = ep + d * 0.48;
                let from = hit - flow * 0.5;
                let p = from.lerp(hit, age);
                f.lines.push(Line { a: p - flow * 0.2, b: p, ca: a(GREEN, 0.0), cb: a(WHITE, 1.0 - age), width: 2.2 });
                let _ = i;
            }
            f.anchor("comet", comet);
            f.anchor("stream", at(1.9));
            f.anchor("earth", ep + Vec3::Y * 0.42);
            f.anchor("radiant", ep - flow * 1.1);
        },
    )
}

/// เส้นสนามแม่เหล็กขั้วคู่ที่ผิวละติจูด `lat` ลองจิจูด `lon` (เรเดียน) สำหรับดาวรัศมี 1
pub fn dipole(lat: f32, lon: f32, n: usize) -> Vec<Vec3> {
    let l = 1.0 / lat.cos().powi(2);
    (0..=n)
        .map(|i| {
            let m = -lat + 2.0 * lat * i as f32 / n as f32;
            polar(l * m.cos().powi(3), lon) + Vec3::Y * l * m.cos().powi(2) * m.sin()
        })
        .collect()
}

fn magnetosphere() -> Scene {
    let params = vec![
        slider("ความเร็วลมสุริยะ", 300.0, 900.0, 400.0, 10.0, "กม./วินาที"),
        slider("ความหนาแน่น", 1.0, 30.0, 5.0, 1.0, "อนุภาค/ซม.³"),
    ];
    Scene::new(cam(-20.0, 16.0, 13.0).fit(1.3), params, |f, c| {
        let (v, n) = (c.p[0], c.p[1]);
        f.light = vec3(-60.0, 5.0, 25.0);
        // ความดันพลวัต (nPa) และระยะแมกนีโตพอสจากการสมดุลความดัน
        let p = 1.67e-6 * n * v * v;
        let stand = 10.2 * (2.0 / p.max(0.1)).powf(1.0 / 6.0);
        let k = stand / 10.2;
        let r0 = 2.6 * k;
        let e = 0.62;
        let tilt = Quat::from_rotation_z(0.18);
        earth(f, Vec3::ZERO, e, Quat::from_rotation_z(-0.41) * Quat::from_rotation_y(c.t * 0.15));
        // บีบด้านกลางวัน ยืดด้านกลางคืน
        let warp = |q: Vec3| {
            let q = tilt * q * e;
            let r = q.length();
            if q.x < 0.0 {
                let lim = r0 * 0.97;
                q * if r > 0.01 { (lim * (1.0 - (-r / lim).exp())).min(r) / r } else { 1.0 }
            } else {
                vec3(q.x * (1.0 + 0.32 * r), q.y * (1.0 - 0.1 * (r * 0.25).min(1.0)), q.z)
            }
        };
        for lat in [52.0f32, 60.0, 66.0, 70.0] {
            for i in 0..12 {
                let line: Vec<Vec3> =
                    dipole(lat.to_radians(), i as f32 / 12.0 * TAU, 40).into_iter().map(warp).collect();
                f.path(&line, a(if lat > 65.0 { VIOLET } else { BLUE }, 0.32), 1.3);
            }
        }
        // พื้นผิวแมกนีโตพอสแบบพาราโบลา และคลื่นกระแทก
        let shell = |r: f32, c: Rgb, alpha: f32, f: &mut Frame| {
            f.surface(
                22,
                |u, v| {
                    let x = -r + u * u * 8.2;
                    let rad = (2.0 * r * (x + r)).sqrt().min(3.3 * k + x.max(0.0) * 0.14);
                    let w = v * TAU;
                    (vec3(x, rad * w.cos(), rad * w.sin()), a(c, alpha * (1.0 - u)))
                },
                alpha,
            );
        };
        shell(r0, CYAN, 0.10, f);
        shell(r0 * 1.32, AMBER, 0.05, f);
        let mut r = Rng::new(4);
        for _ in 0..(260.0 + n * 32.0) as usize {
            let x = (r.f() + c.t * v / 5200.0).fract() * 15.0 - 7.5;
            let w = r.f() * TAU;
            let b0 = 0.1 + 3.6 * r.f();
            let lim = if x > -r0 * 1.2 { (2.0 * r0 * (x + r0 * 1.2)).sqrt().min(3.3 * k) } else { 0.0 };
            let b = (b0 * b0 + lim * lim).sqrt();
            f.dot(vec3(x, b * w.cos(), b * w.sin()), 0.04, [1.0, 0.75, 0.4, 0.55]);
        }
        // วงออโรรา: พายุแรงขึ้นวงขยายลงละติจูดต่ำ
        let kp = ((p.ln() + 1.0) * 1.9).clamp(0.0, 9.0);
        let edge = (67.0 - 2.0 * kp).to_radians();
        for s in [1.0, -1.0] {
            let pts: Vec<Vec3> = (0..=80)
                .map(|i| {
                    let w = i as f32 / 80.0 * TAU;
                    let lat = edge + 0.035 * (w * 5.0 + c.t).sin();
                    tilt * (polar(lat.cos(), w) + Vec3::Y * s * lat.sin()) * e * 1.03
                })
                .collect();
            for w in pts.windows(2) {
                let (u, q) = (w[0] * 1.09, w[1] * 1.09);
                f.quad([w[0], w[1], q, u], [0.25, 1.0, 0.55, 0.55], false);
                f.quad([u, q, q * 1.05, u * 1.05], [1.0, 0.25, 0.5, 0.25], false);
            }
        }
        f.ring(Vec3::ZERO, tilt, e * 1.4, e * 2.0, RingKind::Zone([1.0, 0.45, 0.3]), 0.35);
        f.ring(Vec3::ZERO, tilt, e * 2.6, e * 4.0 * k.min(1.0), RingKind::Zone([0.6, 0.5, 1.0]), 0.25);
        f.anchor("bow", vec3(-r0 * 1.32, 0.0, 0.0));
        f.anchor("pause", vec3(-r0 * 0.75, r0 * 0.7, 0.0));
        f.anchor("oval", tilt * vec3(0.0, e * 1.08, 0.12));
        f.anchor("belts", tilt * polar(e * 1.7, 1.2));
        f.anchor("tail", vec3(5.0, 0.3, 0.0));
        f.read("ระยะแมกนีโตพอส", format!("~{} รัศมีโลก", num(stand, 1)));
        f.read("ขอบวงออโรรา", format!("ละติจูดแม่เหล็ก ~{}°", num(edge.to_degrees(), 0)));
        f.read("ความดันลมสุริยะ", format!("{} nPa", num(p, 1)));
    })
}

/// กลุ่มจุดมืด: จุดหลักมีเงามัวล้อมเงามืด กับจุดเล็กกระจายรอบๆ
fn sunspots(f: &mut Frame, lat: f32, lon: f32, size: f32, r: &mut Rng) {
    for i in 0..6 {
        let (k, off) = if i == 0 { (1.0, 0.0) } else { (0.12 + 0.3 * r.f(), 3.2) };
        let d = lat_lon(lat + off * r.gauss() * 0.6, lon + off * r.gauss());
        let rot = Quat::from_rotation_arc(Vec3::Z, d) * Quat::from_rotation_z(r.f() * TAU);
        let (w, h) = (size * k, size * k * (0.6 + 0.35 * r.f()));
        let seed = r.f() * 50.0;
        f.sphere(d * 1.0005, 1.0, Mat::Glow([0.62, 0.3, 0.1])).scale(vec3(w, h, 0.002)).rot(rot).lumpy(0.5, seed);
        f.sphere(d * 1.002, 1.0, Mat::Glow([0.2, 0.07, 0.025]))
            .scale(vec3(w * 0.52, h * 0.5, 0.002))
            .rot(rot)
            .lumpy(0.5, seed);
    }
}

fn solar_activity() -> Scene {
    let params = vec![slider("ปีในวัฏจักร", 0.0, 11.0, 4.5, 0.1, "ปี"), choice("แสดง", &["การปะทุ CME", "จุดมืดและบ่วง"])];
    let mut camera = cam(20.0, 10.0, 6.5);
    camera.near = 1.6;
    Scene::new(camera, params, |f, c| {
        let year = c.p[0];
        let level = (year / 11.0 * PI).sin().powi(2) * (1.15 - year / 30.0);
        let turn = c.t * 0.05;
        f.sphere(Vec3::ZERO, 1.0, Mat::Star([1.0, 0.7, 0.3], 0.3 * level)).rot(Quat::from_rotation_y(turn));
        f.glow(Vec3::ZERO, 5.0, [1.0, 0.55, 0.18], 0.45);
        let mut r = Rng::new(61);
        // แถบกำเนิดจุดมืดเลื่อนจากละติจูด ~30° ลงหาเส้นศูนย์สูตร (กฎของชเปอเรอร์)
        let belt = 30.0 - 23.0 * year / 11.0;
        let n = 1 + (level * 11.0) as usize;
        for i in 0..n {
            let lat = (belt + 5.0 * r.gauss()) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let lon = r.f() * 360.0 + turn.to_degrees();
            let d = lat_lon(lat, lon);
            arch(f, d, r.f() * 0.6, 0.12 + 0.12 * r.f(), [1.0, 0.55, 0.25]);
            for s in [-1.0, 1.0] {
                sunspots(f, lat + s, lon + 5.0 * s, 0.022 + 0.016 * r.f(), &mut r);
            }
            if i == 0 {
                f.anchor_on("spot", d * 1.01, d);
                f.anchor_on("loop", d * 1.22, d);
            }
        }
        // แฉกโคโรนา: ช่วงต่ำสุดยาวแถบศูนย์สูตร ช่วงสูงสุดกระจายรอบทิศ
        for i in 0..60 {
            let d = r.dir() * vec3(1.0, 0.25 + 0.75 * level, 1.0);
            let d = d.normalize_or(Vec3::X);
            let len = 0.5 + 0.9 * r.f();
            f.lines.push(Line {
                a: d * 1.02,
                b: d * (1.0 + len),
                ca: [1.0, 0.8, 0.55, 0.22],
                cb: [1.0, 0.7, 0.4, 0.0],
                width: 3.0,
            });
            let _ = i;
        }
        let dir = lat_lon(belt, 60.0);
        if c.pick(1) == 0 {
            let k = c.cycle(12.0);
            let (u, w) = (dir.any_orthonormal_vector(), dir.cross(dir.any_orthonormal_vector()));
            let reach = 1.0 + 4.2 * k;
            for _ in 0..1300 {
                let t = r.f() * PI;
                let q = r.f() * TAU;
                let tube = 0.16 + 0.05 * r.gauss();
                let ring = u * (t.cos() * (0.9 + tube * q.cos()))
                    + dir * (t.sin() * (0.9 + tube * q.cos()))
                    + w * tube * q.sin() * 2.2;
                let p = dir * (reach - 0.4 * k) + ring * (0.12 + 1.15 * k);
                if p.length() > 1.02 {
                    f.dot(p, 0.05 + 0.12 * k, [1.0, 0.5 + 0.3 * r.f(), 0.25, 0.32 * (1.0 - k)]);
                }
            }
            if k < 0.12 {
                f.glow(dir * 1.03, 1.3, WHITE, 1.0 - k / 0.12);
            }
            f.anchor("cme", dir * (reach + 0.4 * k));
        } else {
            f.anchor("cme", dir * 1.4);
        }
        f.anchor_on("pole", vec3(0.0, 1.01, 0.0), Vec3::Y);
        f.read(
            "ระดับกิจกรรม",
            if level > 0.75 {
                "ช่วงสูงสุด"
            } else if level < 0.2 {
                "ช่วงต่ำสุด"
            } else {
                "ปานกลาง"
            },
        );
        f.read("แถบจุดมืด", format!("ละติจูด ~±{}°", num(belt, 0)));
    })
}
