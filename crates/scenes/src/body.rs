//! ดาวหนึ่งดวง: พื้นผิว บรรยากาศ วงแหวน ดวงจันทร์ และภาพผ่าชั้นภายใน

use crate::cloud::Rng;
use crate::frame::*;
use crate::{Ctx, Scene, cam, choice, slider, toggle};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};
use te_content::Topic;

struct Moon {
    name: &'static str,
    slug: &'static str,
    dist: f32,
    r: f32,
    /// คาบโคจรจริง (วัน) ลบคือย้อนทาง
    days: f32,
    color: Rgb,
}

fn moon(name: &'static str, slug: &'static str, dist: f32, r: f32, days: f32, color: Rgb) -> Moon {
    Moon { name, slug, dist, r, days, color }
}

struct Look {
    mat: Mat,
    scale: Vec3,
    tilt: f32,
    /// ทิศหมุน
    spin: f32,
    air: Option<(Rgb, f32)>,
    clouds: Option<&'static str>,
    ring: Option<(RingKind, f32, f32)>,
    lumpy: f32,
    seed: f32,
    /// ก้อนที่สอง (ตำแหน่ง, ขนาด) สำหรับวัตถุสองก้อนติดกัน
    lobe: Option<(Vec3, Vec3)>,
    moons: Vec<Moon>,
}

fn look(mat: Mat) -> Look {
    Look {
        mat,
        scale: Vec3::ONE,
        tilt: 0.0,
        spin: 1.0,
        air: None,
        clouds: None,
        ring: None,
        lumpy: 0.0,
        seed: 1.0,
        lobe: None,
        moons: vec![],
    }
}

fn tex(name: &'static str) -> Mat {
    Mat::Tex { name, tint: [1.0; 3], lon0: -180.0 }
}

fn tinted(name: &'static str, tint: Rgb) -> Mat {
    Mat::Tex { name, tint, lon0: -180.0 }
}

/// แผนที่ดวงจันทร์ดาวเสาร์และดาวพลูโตเริ่มที่ลองจิจูด 0
fn from_zero(name: &'static str) -> Mat {
    Mat::Tex { name, tint: [1.0; 3], lon0: 0.0 }
}

fn looks(slug: &str) -> Option<Look> {
    let pale: Rgb = [0.85, 0.84, 0.8];
    Some(match slug {
        "sun" => look(Mat::Star([1.0, 0.72, 0.32], 0.35)),
        "mercury" => look(tex("mercury")),
        "venus" => {
            Look { tilt: 177.4, clouds: Some("venus-atmo"), air: Some(([1.0, 0.85, 0.55], 0.05)), ..look(tex("venus")) }
        }
        "earth" => Look {
            tilt: 23.44,
            clouds: Some("earth-clouds"),
            air: Some(([0.35, 0.62, 1.0], 0.035)),
            moons: vec![moon("ดวงจันทร์", "moon", 5.0, 0.273, 27.32, [0.75, 0.74, 0.7])],
            ..look(Mat::Earth)
        },
        "mars" => Look {
            tilt: 25.19,
            air: Some(([1.0, 0.6, 0.4], 0.02)),
            moons: vec![
                moon("โฟบอส", "phobos", 2.0, 0.035, 0.319, [0.6, 0.52, 0.46]),
                moon("ดีมอส", "deimos", 3.1, 0.025, 1.263, [0.7, 0.62, 0.54]),
            ],
            ..look(tinted("mars", [0.8, 0.86, 0.92]))
        },
        "jupiter" => Look {
            scale: vec3(1.0, 0.935, 1.0),
            tilt: 3.13,
            air: Some(([1.0, 0.8, 0.6], 0.015)),
            ring: Some((RingKind::Thin([0.5, 0.4, 0.32]), 1.72, 1.81)),
            moons: vec![
                moon("ไอโอ", "io", 2.6, 0.06, 1.769, [0.95, 0.82, 0.4]),
                moon("ยูโรปา", "europa", 3.3, 0.052, 3.551, [0.85, 0.78, 0.68]),
                moon("แกนีมีด", "ganymede", 4.2, 0.085, 7.155, [0.62, 0.57, 0.52]),
                moon("คัลลิสโต", "callisto", 5.4, 0.078, 16.69, [0.42, 0.38, 0.35]),
            ],
            ..look(tex("jupiter"))
        },
        "saturn" => Look {
            scale: vec3(1.0, 0.902, 1.0),
            tilt: 26.73,
            air: Some(([1.0, 0.88, 0.65], 0.012)),
            ring: Some((RingKind::Saturn, 1.239, 2.27)),
            moons: vec![
                moon("เอนเซลาดัส", "enceladus", 2.75, 0.03, 1.37, [0.95, 0.97, 1.0]),
                moon("ดีโอนี", "dione", 3.3, 0.035, 2.737, pale),
                moon("เรีย", "rhea", 3.9, 0.04, 4.518, pale),
                moon("ไททัน", "titan", 5.0, 0.075, 15.95, [0.95, 0.68, 0.3]),
                moon("ไอยาพิตัส", "iapetus", 6.4, 0.04, 79.3, [0.6, 0.52, 0.45]),
            ],
            ..look(tex("saturn"))
        },
        "uranus" => Look {
            scale: vec3(1.0, 0.977, 1.0),
            tilt: 97.77,
            air: Some(([0.6, 0.95, 1.0], 0.025)),
            ring: Some((RingKind::Thin([0.45, 0.48, 0.52]), 1.6, 2.01)),
            moons: vec![
                moon("มิแรนดา", "miranda", 2.5, 0.025, 1.413, pale),
                moon("แอเรียล", "ariel", 2.95, 0.04, 2.52, pale),
                moon("อัมเบรียล", "umbriel", 3.45, 0.04, 4.144, [0.45, 0.45, 0.46]),
                moon("ไททาเนีย", "titania", 4.2, 0.052, 8.706, [0.72, 0.68, 0.64]),
                moon("โอเบอรอน", "oberon", 4.9, 0.05, 13.46, [0.65, 0.58, 0.55]),
            ],
            ..look(tex("uranus"))
        },
        "neptune" => Look {
            scale: vec3(1.0, 0.983, 1.0),
            tilt: 28.32,
            air: Some(([0.45, 0.75, 0.95], 0.025)),
            ring: Some((RingKind::Thin([0.35, 0.35, 0.42]), 1.69, 2.54)),
            moons: vec![moon("ไทรทัน", "triton", 4.0, 0.055, -5.877, [0.9, 0.82, 0.8])],
            ..look(tex("neptune"))
        },
        "pluto" => Look {
            tilt: 122.5,
            air: Some(([0.5, 0.65, 1.0], 0.03)),
            moons: vec![moon("คารอน", "charon", 4.4, 0.51, 6.387, [0.62, 0.6, 0.58])],
            ..look(from_zero("pluto"))
        },
        "ceres" => look(tinted("ceres", [0.62, 0.6, 0.57])),
        "eris" => Look {
            moons: vec![moon("ดิสโนเมีย", "", 4.0, 0.26, 15.79, [0.3, 0.29, 0.28])],
            ..look(Mat::Ice([0.96, 0.95, 0.93], [0.8, 0.76, 0.72]))
        },
        "haumea" => Look {
            scale: vec3(1.35, 0.66, 0.98),
            spin: 5.0,
            ring: Some((RingKind::Thin([0.6, 0.6, 0.62]), 2.72, 2.8)),
            moons: vec![moon("นามาคา", "", 3.6, 0.08, 18.3, pale), moon("ฮีอีอาคา", "", 5.0, 0.13, 49.5, pale)],
            ..look(Mat::Ice([0.95, 0.95, 0.96], [0.72, 0.56, 0.5]))
        },
        "makemake" => Look {
            scale: vec3(1.0, 0.97, 1.0),
            moons: vec![moon("MK2", "", 4.2, 0.11, 18.0, [0.2, 0.19, 0.18])],
            ..look(Mat::Ice([0.93, 0.76, 0.62], [0.75, 0.5, 0.38]))
        },
        "sedna" => look(Mat::Ice([0.75, 0.33, 0.22], [0.5, 0.2, 0.15])),
        "moon" => look(tex("moon")),
        "phobos" => {
            Look { scale: vec3(1.17, 0.82, 1.0), lumpy: 0.12, seed: 3.0, ..look(tinted("phobos", [0.8, 0.7, 0.62])) }
        }
        "deimos" => {
            Look { scale: vec3(1.2, 0.82, 0.94), lumpy: 0.1, seed: 5.0, ..look(tinted("deimos", [0.9, 0.8, 0.7])) }
        }
        "io" => Look { air: Some(([0.5, 0.42, 0.2], 0.012)), ..look(tex("io")) },
        "europa" => look(tinted("europa", [1.25, 1.14, 1.0])),
        "ganymede" => look(tinted("ganymede", [0.95, 0.88, 0.8])),
        "callisto" => look(tinted("callisto", [0.72, 0.65, 0.58])),
        "mimas" => look(from_zero("mimas")),
        "enceladus" => look(Mat::Tex { name: "enceladus", tint: [1.55, 1.6, 1.68], lon0: 0.0 }),
        "tethys" => look(Mat::Tex { name: "tethys", tint: [1.3, 1.3, 1.3], lon0: 0.0 }),
        "dione" => look(from_zero("dione")),
        "rhea" => look(from_zero("rhea")),
        "iapetus" => look(from_zero("iapetus")),
        "titan" => Look {
            air: Some(([1.0, 0.62, 0.22], 0.09)),
            ..look(Mat::Tex { name: "titan", tint: [0.95, 0.66, 0.34], lon0: 0.0 })
        },
        "triton" => Look { air: Some(([0.6, 0.75, 1.0], 0.012)), ..look(tinted("triton", [1.06, 0.9, 1.1])) },
        "charon" => look(tinted("charon", [0.88, 0.85, 0.82])),
        "miranda" => look(Mat::Ice([0.78, 0.78, 0.8], [0.45, 0.45, 0.48])),
        "ariel" => look(Mat::Ice([0.86, 0.85, 0.83], [0.6, 0.58, 0.57])),
        "umbriel" => look(Mat::Rock([0.36, 0.36, 0.38], [0.25, 0.25, 0.27])),
        "titania" => look(Mat::Rock([0.68, 0.63, 0.59], [0.48, 0.44, 0.42])),
        "oberon" => look(Mat::Rock([0.6, 0.53, 0.5], [0.38, 0.32, 0.3])),
        "vesta" => {
            Look { scale: vec3(1.09, 0.85, 1.06), lumpy: 0.07, seed: 2.0, ..look(tinted("vesta", [0.86, 0.82, 0.76])) }
        }
        "psyche" => Look {
            scale: vec3(1.22, 0.76, 1.04),
            lumpy: 0.22,
            seed: 8.0,
            ..look(Mat::Rock([0.62, 0.56, 0.5], [0.36, 0.32, 0.3]))
        },
        "bennu" => Look {
            scale: vec3(1.0, 0.9, 1.0),
            spin: -1.0,
            lumpy: 0.12,
            seed: 4.0,
            ..look(Mat::Rock([0.27, 0.27, 0.28], [0.13, 0.13, 0.14]))
        },
        "ryugu" => Look {
            scale: vec3(1.0, 0.88, 1.0),
            spin: -1.0,
            lumpy: 0.1,
            seed: 6.0,
            ..look(Mat::Rock([0.24, 0.23, 0.23], [0.12, 0.12, 0.12]))
        },
        "eros" => Look {
            scale: vec3(1.65, 0.56, 0.56),
            lumpy: 0.3,
            seed: 12.0,
            ..look(Mat::Rock([0.68, 0.55, 0.42], [0.42, 0.32, 0.25]))
        },
        "apophis" => Look {
            scale: vec3(1.35, 0.8, 0.85),
            lumpy: 0.28,
            seed: 9.0,
            ..look(Mat::Rock([0.56, 0.48, 0.4], [0.34, 0.28, 0.24]))
        },
        "didymos" => Look {
            scale: vec3(1.0, 0.76, 1.0),
            lumpy: 0.1,
            seed: 7.0,
            moons: vec![moon("ไดมอร์ฟอส", "", 3.0, 0.2, 0.474, [0.55, 0.5, 0.45])],
            ..look(Mat::Rock([0.58, 0.52, 0.46], [0.36, 0.32, 0.28]))
        },
        "arrokoth" => Look {
            scale: vec3(0.86, 0.45, 0.82),
            lumpy: 0.09,
            seed: 11.0,
            lobe: Some((vec3(1.28, 0.02, 0.0), vec3(0.58, 0.42, 0.56))),
            ..look(Mat::Rock([0.6, 0.3, 0.2], [0.4, 0.18, 0.12]))
        },
        "churyumov" => Look {
            scale: vec3(0.95, 0.68, 0.75),
            lumpy: 0.3,
            seed: 14.0,
            lobe: Some((vec3(0.85, 0.72, 0.0), vec3(0.62, 0.5, 0.55))),
            ..look(Mat::Rock([0.25, 0.23, 0.22], [0.12, 0.11, 0.1]))
        },
        "oumuamua" => Look {
            scale: vec3(1.6, 0.27, 1.55),
            spin: 0.0,
            lumpy: 0.2,
            seed: 21.0,
            ..look(Mat::Rock([0.52, 0.28, 0.2], [0.32, 0.16, 0.12]))
        },
        _ => return None,
    })
}

fn spot_dir(anchor: &str) -> Option<Vec3> {
    let (lat, lon) = anchor.split_once(',')?;
    Some(lat_lon(lat.trim().parse().ok()?, lon.trim().parse().ok()?))
}

/// ระยะเฉลี่ยจากดวงอาทิตย์ (au) ใช้กำหนดขนาดดวงอาทิตย์บนฟ้าของดาวดวงนั้น
fn sun_distance(slug: &str, group: &str) -> Option<f32> {
    let own = match slug {
        "sun" => return None,
        "mercury" => 0.387,
        "venus" => 0.723,
        "earth" | "moon" | "bennu" | "ryugu" | "apophis" => 1.0,
        "mars" | "eros" | "didymos" => 1.52,
        "vesta" => 2.36,
        "ceres" | "psyche" => 2.8,
        "churyumov" => 3.5,
        "jupiter" => 5.2,
        "saturn" => 9.58,
        "uranus" => 19.2,
        "neptune" | "triton" => 30.1,
        "pluto" | "charon" => 39.5,
        "haumea" | "arrokoth" => 44.0,
        "makemake" => 45.8,
        "eris" => 68.0,
        "sedna" => 84.0,
        "oumuamua" => 1.2,
        _ => match group {
            g if g.contains("อังคาร") => 1.52,
            g if g.contains("พฤหัส") => 5.2,
            g if g.contains("เสาร์") => 9.58,
            g if g.contains("ยูเรนัส") => 19.2,
            _ => 1.0,
        },
    };
    Some(own)
}

pub fn body(slug: &str, topic: &Topic) -> Option<Scene> {
    let look = looks(slug)?;
    let layers = topic.layers.clone();
    let spots: Vec<(String, Vec3)> =
        topic.spots.iter().filter_map(|s| Some((s.anchor.clone(), spot_dir(&s.anchor)?))).collect();
    let sun = slug == "sun";
    let au = sun_distance(slug, &topic.group);
    let slug = slug.to_string();
    let mut params = vec![];
    if !layers.is_empty() {
        params.push(choice("มุมมอง", &["ภายนอก", "ผ่าโครงสร้าง"]));
    }
    let cloud_param = params.len();
    if look.clouds.is_some() {
        params.push(toggle("ชั้นเมฆ", true));
    }
    let dist = if look.ring.is_some_and(|r| r.0 == RingKind::Saturn) { 5.4 } else { 3.7 };
    let mut camera = cam(42.0, 14.0, dist).fit(if look.ring.is_some() || look.lobe.is_some() {
        1.5
    } else {
        (look.scale.max_element() * 1.2).max(1.05)
    });
    camera.near = if look.lumpy > 0.0 { 1.9 } else { 1.42 };
    camera.far = 26.0;

    Some(Scene::new(camera, params, move |f: &mut Frame, c: &Ctx| {
        let cut = !layers.is_empty() && c.on(0);
        // ดวงจันทร์เริ่มด้วยด้านที่หันเข้าหาโลก
        let first = if slug == "moon" { -0.84 } else { 0.0 };
        let turn = if cut { 0.0 } else { first + c.t * 0.07 * look.spin };
        let axis = Quat::from_rotation_z(-look.tilt.to_radians());
        let rot = if cut { Quat::IDENTITY } else { axis * Quat::from_rotation_y(turn) };
        f.light = if cut { vec3(30.0, 30.0, 60.0) } else { vec3(70.0, 22.0, 62.0) };
        f.ambient = 0.045;
        f.sun_au = au.filter(|_| !cut);
        // วัตถุสองก้อนหมุนรอบจุดศูนย์ถ่วง ไม่ใช่รอบก้อนใหญ่
        let mid = look.lobe.map_or(Vec3::ZERO, |l| l.0 * 0.42);
        let show_clouds = look.clouds.filter(|_| c.on(cloud_param));

        if sun {
            sun_extras(f, c.t, cut);
        }
        let ring = look.ring.filter(|_| !cut);
        let s = f.sphere(rot * -mid, 1.0, look.mat).scale(look.scale).rot(rot).lumpy(look.lumpy, look.seed).cut(cut);
        s.air = look.air.filter(|_| !cut);
        s.ring = ring.filter(|r| r.0 == RingKind::Saturn).map(|r| (r.1, r.2));
        if let Some((pos, scale)) = look.lobe {
            f.sphere(rot * (pos - mid), 1.0, look.mat).scale(scale).rot(rot).lumpy(look.lumpy, look.seed + 3.0);
        }
        if let Some(name) = show_clouds
            && !cut
        {
            f.sphere(Vec3::ZERO, 1.012, Mat::Clouds(name)).rot(axis * Quat::from_rotation_y(turn * 1.12));
        }
        if let Some((kind, inner, outer)) = ring {
            f.ring(Vec3::ZERO, axis, inner, outer, kind, 1.0).planet_r = 1.0;
        }
        if cut {
            cutaway(f, look.scale, &layers);
        } else {
            for (name, dir) in &spots {
                let n = rot * *dir;
                let r = if look.lumpy > 0.0 { 1.04 } else { 1.005 };
                f.anchor_on(name.clone(), rot * (*dir * look.scale * r - mid), n);
            }
        }
        // ดวงจันทร์: ระยะย่อให้เห็นในจอ แต่อัตราเร็วสัมพัทธ์ตามคาบจริง
        if !cut {
            let slowest = look.moons.iter().map(|m| m.days.abs()).fold(0.0, f32::max);
            for (i, m) in look.moons.iter().enumerate() {
                let w = c.t * TAU / 70.0 * (slowest / m.days.abs()).powf(0.7) * m.days.signum() + i as f32 * 2.1 + 0.9;
                let p = axis * polar(m.dist, w);
                f.circle(Vec3::ZERO, axis, m.dist, a(m.color, 0.16), 1.0);
                f.sphere(p, m.r, Mat::Rock(m.color, m.color.map(|v| v * 0.6)));
                if m.slug.is_empty() || m.slug == slug {
                    f.label(p + Vec3::Y * m.r, m.name);
                } else {
                    f.link(p + Vec3::Y * m.r, m.name, m.slug);
                }
            }
            if look.tilt > 0.0 {
                let y = look.scale.y;
                f.line(axis * (Vec3::Y * y), axis * (Vec3::Y * (y + 0.32)), a(WHITE, 0.35), 1.5);
                f.line(axis * (-Vec3::Y * y), axis * (-Vec3::Y * (y + 0.32)), a(WHITE, 0.35), 1.5);
            }
        }
        if slug == "enceladus" && !cut {
            plumes(f, rot * -Vec3::Y, rot, c.t, [0.8, 0.92, 1.0], 0.9);
        }
        if slug == "io" && !cut {
            plumes(f, rot * lat_lon(-18.0, 105.0), rot, c.t, [1.0, 0.85, 0.5], 0.4);
        }
        if slug == "churyumov" {
            plumes(f, rot * vec3(0.35, 0.8, 0.45).normalize(), rot, c.t, [0.8, 0.85, 0.95], 1.4);
        }
    }))
}

/// พวยพุ่งจากผิวดาวในทิศ `dir`
fn plumes(f: &mut Frame, dir: Vec3, rot: Quat, t: f32, color: Rgb, height: f32) {
    let mut r = Rng::new(31);
    let u = (rot * Vec3::X).reject_from_normalized(dir).normalize_or(Vec3::X);
    let w = dir.cross(u);
    for _ in 0..420 {
        let age = (r.f() + t * (0.12 + 0.1 * r.f())).fract();
        let vent = u * (r.f() - 0.5) * 0.3 + w * r.gauss() * 0.025;
        let spread = (u * r.gauss() + w * r.gauss()) * 0.13 * age * height;
        f.dot(dir * (0.97 + height * age) + vent + spread, 0.012 + 0.05 * age, a(color, 0.4 * (1.0 - age)));
    }
}

fn sun_extras(f: &mut Frame, t: f32, cut: bool) {
    f.glow(Vec3::ZERO, 5.2, [1.0, 0.55, 0.18], if cut { 0.18 } else { 0.5 });
    if cut {
        return;
    }
    let mut r = Rng::new(3);
    // ลำแสงโคโรนา
    for i in 0..56 {
        let d = r.dir();
        let len = 0.35 + 0.8 * r.f() * (0.8 + 0.2 * (t * 0.3 + i as f32).sin());
        f.lines.push(Line {
            a: d * 1.01,
            b: d * (1.0 + len),
            ca: [1.0, 0.72, 0.4, 0.2],
            cb: [1.0, 0.6, 0.3, 0.0],
            width: 3.0,
        });
    }
    // บ่วงพลาสมาบนบริเวณกัมมันต์
    for i in 0..7 {
        let lat = (10.0 + 18.0 * r.f()) * if i % 2 == 0 { 1.0 } else { -1.0 };
        arch(f, lat_lon(lat, r.f() * 360.0 + t * 4.0), r.f() * PI, 0.1 + 0.12 * r.f(), [1.0, 0.5, 0.2]);
    }
}

/// บ่วงสนามแม่เหล็กบนทรงกลมรัศมี 1
pub fn arch(f: &mut Frame, dir: Vec3, twist: f32, size: f32, c: Rgb) {
    let u = Quat::from_axis_angle(dir, twist) * dir.any_orthonormal_vector();
    for k in 0..4 {
        let s = size * (0.55 + 0.15 * k as f32);
        let pts: Vec<Vec3> = (0..=18)
            .map(|i| {
                let w = i as f32 / 18.0 * PI;
                (dir * (1.0 + s * 1.3 * w.sin()) + u * s * w.cos()) + dir.cross(u) * (k as f32 - 1.5) * 0.012
            })
            .collect();
        f.path(&pts, a(c, 0.75), 1.6);
    }
}

/// หน้าตัดสองระนาบของส่วนที่ผ่าออก กับแกนกลางเป็นลูกกลมเต็ม
fn cutaway(f: &mut Frame, scale: Vec3, layers: &[te_content::Layer]) {
    let mut inner = 0.0;
    for (i, l) in layers.iter().enumerate() {
        let r = l.outer;
        if i == 0 {
            f.sphere(Vec3::ZERO, r, Mat::Rock(l.color, l.color.map(|v| v * 0.8))).scale(scale);
        }
        for (axis, turn) in [(Vec3::X, 0.0f32), (Vec3::Z, 1.0)] {
            const N: usize = 48;
            for k in 0..N {
                let (w0, w1) = (k as f32 / N as f32 * PI, (k + 1) as f32 / N as f32 * PI);
                let at = |r: f32, w: f32| (axis * (r * w.sin()) + Vec3::Y * (r * w.cos())) * scale;
                let shade = 0.92 - 0.14 * turn;
                let c = |k: f32| a(l.color.map(|v| v * shade * k), 1.0);
                // ไล่ความสว่างในชั้นเดียวกันให้เห็นรอยต่อ
                let (p, q, s, u) = (at(inner, w0), at(r, w0), at(r, w1), at(inner, w1));
                for (v, k) in [(p, 1.12), (q, 0.86), (s, 0.86), (p, 1.12), (s, 0.86), (u, 1.12)] {
                    f.tris.push(Vertex { pos: v, normal: Vec3::ZERO, color: c(k) });
                }
            }
        }
        let n = layers.len() as f32;
        // กระจายป้ายตามแนวตั้งไม่ให้ทับกัน
        let w = PI * (0.5 + 0.62 * ((i as f32 + 0.5) / n - 0.5));
        let mid = if i == 0 { r } else { (inner + r) * 0.5 };
        let side = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
        let p =
            if i == 0 { (Vec3::X + Vec3::Z).normalize() * mid } else { side * mid * w.sin() + Vec3::Y * mid * w.cos() };
        f.anchor(format!("layer:{i}"), p * scale);
        inner = r;
    }
}

pub fn comet(slug: &str) -> Scene {
    let (body, green) = match slug {
        "borisov" => (Mat::Rock([0.6, 0.52, 0.46], [0.36, 0.3, 0.27]), 0.3),
        "atlas" => (Mat::Rock([0.6, 0.43, 0.34], [0.36, 0.26, 0.2]), 0.7),
        _ => (Mat::Rock([0.46, 0.42, 0.4], [0.27, 0.24, 0.23]), 0.5),
    };
    let seed = slug.len() as f32 + 2.0;
    let long = if slug == "halley" { vec3(1.6, 0.8, 0.8) } else { Vec3::ONE };
    let mut camera = cam(35.0, 16.0, 6.5);
    camera.near = 0.6;
    camera.far = 30.0;
    Scene::new(
        camera,
        vec![slider("ระยะจากดวงอาทิตย์", 0.6, 6.0, 1.2, 0.1, "au")],
        move |f, c| {
            let au = c.p[0];
            // น้ำแข็งน้ำเริ่มระเหิดแรงเมื่อใกล้กว่าราว 3 au
            let active = smooth(4.2, 0.8, au);
            f.light = vec3(-66.0, 26.0, 60.0);
            f.ambient = 0.4;
            f.sun_au = Some(au);
            let r = 0.16;
            let rot = Quat::from_rotation_y(c.t * 0.25) * Quat::from_rotation_z(0.3);
            f.sphere(Vec3::ZERO, r, body).scale(long).rot(rot).lumpy(0.35, seed);
            let coma = mix([0.85, 0.92, 1.0], [0.55, 1.0, 0.7], green);
            f.glow(Vec3::ZERO, 0.8 + 2.4 * active, coma, 0.12 + 0.5 * active);
            f.glow(Vec3::ZERO, 0.6 + 0.6 * active, WHITE, 0.4 * active);
            let away = -f.light.normalize();
            let mut rng = Rng::new(17);
            let len = 7.5 * active;
            let n = (1100.0 * active) as usize;
            for _ in 0..n {
                // หางฝุ่น: แรงดันแสงผลักออก โค้งตามหลังวงโคจร
                let age = (rng.f() + c.t * 0.035).fract();
                let k = 0.4 + 0.6 * rng.f();
                let p = away * len * age * k
                    + vec3(0.1, -0.12, 0.95) * len * 0.32 * age * age * (1.4 - k)
                    + rng.dir() * rng.f() * (0.12 + 0.55 * age) * active;
                f.dot(p, 0.05 + 0.15 * age, [1.0, 0.86, 0.62, 0.17 * (1.0 - age)]);
            }
            for i in 0..n / 2 {
                // หางไอออน: ลมสุริยะพาไป ตรงข้ามดวงอาทิตย์เกือบพอดี
                let age = (rng.f() + c.t * 0.12).fract();
                let ray = (i % 7) as f32 - 3.0;
                let wave = (age * 14.0 - c.t * 2.0 + ray).sin() * 0.05 * age;
                let p = away * len * 1.25 * age
                    + (Vec3::Y * (ray * 0.05 + wave) + Vec3::Z * rng.gauss() * 0.02) * (0.3 + age * 1.5);
                f.dot(p, 0.045 + 0.06 * age, [0.4, 0.68, 1.0, 0.34 * (1.0 - age)]);
            }
            f.arrow(away * -2.6, away * -1.7, AMBER, 2.0);
            f.label(away * -2.7, "ทิศจากดวงอาทิตย์");
            f.anchor("nucleus", vec3(0.0, r, 0.0));
            f.anchor("coma", vec3(0.0, 0.3 + 0.6 * active, 0.2));
            f.anchor("ion", away * (0.6 + len * 0.75));
            f.anchor("dust", away * (0.4 + len * 0.5) + vec3(0.1, -0.12, 0.95) * len * 0.13);
            f.read(
                "สถานะ",
                if active > 0.6 {
                    "หางพัฒนาเต็มที่"
                } else if active > 0.05 {
                    "เริ่มระเหิด"
                } else {
                    "แข็งตัว ไม่มีหาง"
                },
            );
            // แสงที่ได้รับลดลงตามกำลังสองของระยะ
            f.read("แสงแดดเทียบกับที่โลก", format!("{} เท่า", crate::num(1.0 / (au * au), 2)));
        },
    )
}

pub fn has_map(slug: &str) -> Option<bool> {
    looks(slug).map(|l| matches!(l.mat, Mat::Tex { .. } | Mat::Earth))
}

/// ดาวหนึ่งดวงในขนาดจริง หนึ่งหน่วยคือรัศมีเฉลี่ยของดาว ศูนย์กลางอยู่ที่จุดกำเนิด
///
/// `rot` หมุนจากพิกัดของดาว (แกน y คือขั้วเหนือ) เป็นพิกัดฉาก `sun` คือตำแหน่งดวงอาทิตย์
pub fn real(slug: &str, rot: Quat, sun: Vec3, t: f32) -> Frame {
    let mut f = Frame { light: sun, ambient: 0.012, ..Frame::default() };
    let look = match slug {
        "halley" => Look { scale: vec3(1.6, 0.8, 0.8), lumpy: 0.3, seed: 8.0, ..look(comet_rock(slug)) },
        "comet" | "borisov" | "3i-atlas" => Look { lumpy: 0.3, seed: slug.len() as f32, ..look(comet_rock(slug)) },
        _ => match looks(slug).or_else(|| exoplanet(slug)) {
            Some(l) => l,
            None => return f,
        },
    };
    // ดาวแป้นที่ปริมาตรเท่าทรงกลมรัศมีเฉลี่ย
    let k = if look.lumpy == 0.0 && look.lobe.is_none() { look.scale.element_product().powf(-1.0 / 3.0) } else { 1.0 };
    let mid = look.lobe.map_or(Vec3::ZERO, |l| l.0 * 0.42);
    if slug == "sun" {
        f.glow(Vec3::ZERO, 3.6, [1.0, 0.62, 0.28], 0.35);
        let mut r = Rng::new(3);
        for i in 0..9 {
            let lat = (10.0 + 20.0 * r.f()) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let dir = rot * lat_lon(lat, r.f() * 360.0);
            arch(&mut f, dir, r.f() * PI, 0.03 + 0.06 * r.f(), [1.0, 0.45, 0.16]);
        }
    }
    let s = f.sphere(rot * -mid, k, look.mat).scale(look.scale).rot(rot).lumpy(look.lumpy, look.seed);
    s.air = look.air;
    s.ring = look.ring.filter(|r| r.0 == RingKind::Saturn).map(|r| (r.1 * k, r.2 * k));
    if let Some((pos, scale)) = look.lobe {
        f.sphere(rot * (pos - mid), 1.0, look.mat).scale(scale).rot(rot).lumpy(look.lumpy, look.seed + 3.0);
    }
    if let Some(name) = look.clouds {
        // เมฆไหลช้ากว่าการหมุนเล็กน้อย
        f.sphere(Vec3::ZERO, 1.006, Mat::Clouds(name)).rot(rot * Quat::from_rotation_y(t * 0.0006));
    }
    if let Some((kind, inner, outer)) = look.ring {
        f.ring(Vec3::ZERO, rot, inner * k, outer * k, kind, 1.0).planet_r = 1.0;
    }
    match slug {
        "enceladus" => plumes(&mut f, rot * -Vec3::Y, rot, t, [0.8, 0.92, 1.0], 0.9),
        "io" => plumes(&mut f, rot * lat_lon(-18.0, 105.0), rot, t, [1.0, 0.85, 0.5], 0.2),
        _ => {}
    }
    f
}

fn comet_rock(slug: &str) -> Mat {
    match slug {
        "borisov" => Mat::Rock([0.6, 0.52, 0.46], [0.36, 0.3, 0.27]),
        "3i-atlas" => Mat::Rock([0.6, 0.43, 0.34], [0.36, 0.26, 0.2]),
        _ => Mat::Rock([0.46, 0.42, 0.4], [0.27, 0.24, 0.23]),
    }
}

/// ดาวเคราะห์ของ TRAPPIST-1 ยังไม่มีใครเคยเห็นผิว สีเลือกตามปริมาณแสงที่ได้รับเท่านั้น
fn exoplanet(slug: &str) -> Option<Look> {
    let (mat, air) = match slug.strip_prefix("trappist-1")? {
        "b" => (Mat::Rock([0.42, 0.27, 0.2], [0.2, 0.12, 0.1]), None),
        "c" => (Mat::Rock([0.56, 0.42, 0.3], [0.3, 0.2, 0.15]), None),
        "d" => (Mat::Rock([0.6, 0.5, 0.42], [0.36, 0.3, 0.28]), None),
        "e" => (Mat::Rock([0.42, 0.46, 0.42], [0.13, 0.22, 0.32]), Some(([0.5, 0.66, 0.9], 0.03))),
        "f" => (Mat::Ice([0.72, 0.78, 0.82], [0.32, 0.42, 0.52]), Some(([0.55, 0.7, 0.9], 0.025))),
        "g" => (Mat::Ice([0.8, 0.84, 0.88], [0.45, 0.52, 0.6]), None),
        "h" => (Mat::Ice([0.86, 0.87, 0.9], [0.56, 0.58, 0.64]), None),
        _ => return None,
    };
    Some(Look { air, seed: slug.len() as f32 + f32::from(slug.as_bytes()[slug.len() - 1]), ..look(mat) })
}

/// หัวและหางของดาวหาง หนึ่งหน่วยคือหนึ่งล้านกิโลเมตร `away` ชี้ออกจากดวงอาทิตย์ `ahead` คือทิศที่ดาวหางเคลื่อนที่
pub fn tail(au: f32, away: Vec3, ahead: Vec3, t: f32) -> Frame {
    let mut f = Frame::default();
    // น้ำแข็งน้ำเริ่มระเหิดแรงเมื่อใกล้กว่าราว 3 au
    let active = smooth(4.0, 0.7, au);
    if active <= 0.01 {
        return f;
    }
    f.glow(Vec3::ZERO, 0.5 * active, [0.62, 1.0, 0.78], 0.8 * active);
    f.glow(Vec3::ZERO, 0.12, WHITE, 0.9 * active);
    let mut r = Rng::new(17);
    let len = 26.0 * active;
    let side = away.any_orthonormal_vector();
    let up = away.cross(side);
    for i in 0..2600 {
        let age = (r.f() + t * 0.012).fract();
        let ion = i % 3 == 0;
        let wide = if ion { 0.03 + 0.25 * age } else { 0.05 + 1.5 * age };
        let spread = (side * r.gauss() + up * r.gauss()) * wide;
        // หางฝุ่นโค้งตามหลังวงโคจร หางไอออนตรงไปตามลมสุริยะ
        let bend = if ion { Vec3::ZERO } else { -ahead * len * 0.3 * age * age };
        let c = if ion { [0.4, 0.62, 1.0] } else { [1.0, 0.9, 0.7] };
        let p = away * len * age * if ion { 1.3 } else { 0.8 } + bend + spread;
        f.dot(p, 0.22 + 1.5 * age, a(c, 0.16 * (1.0 - age).powi(2) * active));
    }
    f
}
