//! เครื่องมือและวิธีที่นักดาราศาสตร์ใช้

use crate::cloud::Rng;
use crate::frame::*;
use crate::stars::{luminosity, surface_temp};
use crate::{Scene, cam, choice, num, pow10, sci, slider, toggle};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn build(kind: &str) -> Option<Scene> {
    Some(match kind {
        "history" => history(),
        "sky-sphere" => sky_sphere(),
        "spectrum" => spectrum(),
        "prism" => prism(),
        "telescope" => telescope(),
        "ladder" => ladder(),
        "habitable" => habitable(),
        "messengers" => messengers(),
        "scale" => scale(),
        _ => return None,
    })
}

fn history() -> Scene {
    Scene::new(
        cam(0.0, 56.0, 10.5),
        vec![choice("แบบจำลอง", &["โลกเป็นศูนย์กลาง (ปโตเลมี)", "ดวงอาทิตย์เป็นศูนย์กลาง (โคเพอร์นิคัส)"])],
        |f, c| {
            let helio = c.pick(0) == 1;
            let t = c.t * 0.35;
            f.ambient = 0.25;
            // ระยะ (au), คาบ (ปี)
            const WORLDS: [(&str, f32, f32, Rgb, &str); 5] = [
                ("ดาวพุธ", 0.387, 0.241, GREY, "mercury"),
                ("ดาวศุกร์", 0.723, 0.615, AMBER, "venus"),
                ("โลก", 1.0, 1.0, BLUE, "earth"),
                ("ดาวอังคาร", 1.524, 1.881, RED, "mars"),
                ("ดาวพฤหัสบดี", 5.203, 11.86, [0.9, 0.75, 0.6], "jupiter"),
            ];
            // บีบระยะดาวพฤหัสบดีให้อยู่ในภาพ
            let s = |d: f32| if d > 3.0 { 3.7 } else { d * 1.7 };
            let helio_at = |i: usize, t: f32| polar(s(WORLDS[i].1), t * TAU / WORLDS[i].2 * 0.3);
            if helio {
                f.star(Vec3::ZERO, 0.28, [1.0, 0.78, 0.4]);
                for (i, (name, d, _, col, _)) in WORLDS.iter().enumerate() {
                    f.circle(Vec3::ZERO, Quat::IDENTITY, s(*d), a(*col, 0.45), 1.4);
                    let p = helio_at(i, t);
                    f.sphere(p, 0.11, Mat::Glow(*col));
                    f.label(p + Vec3::Y * 0.12, *name);
                }
                f.anchor("center", Vec3::Y * 0.3);
                f.anchor("mars", helio_at(3, t));
                f.anchor("epicycle", helio_at(2, t));
            } else {
                f.sphere(Vec3::ZERO, 0.24, Mat::Earth).rot(Quat::from_rotation_y(c.t));
                f.label(Vec3::Y * 0.28, "โลก");
                // วงใหญ่กับวงเล็กซ้อน: มุมเดียวกับที่เห็นจากโลกจริง
                let sun = -helio_at(2, t) * 1.35;
                f.circle(Vec3::ZERO, Quat::IDENTITY, sun.length(), a(AMBER, 0.45), 1.4);
                f.star(sun, 0.2, [1.0, 0.78, 0.4]);
                f.label(sun + Vec3::Y * 0.2, "ดวงอาทิตย์");
                for (i, big, small, col, name) in
                    [(1usize, 1.45f32, 1.0f32, WHITE, "ดาวศุกร์"), (3, 3.2, 1.25, RED, "ดาวอังคาร")]
                {
                    let outer = i == 3;
                    let (slow, fast) =
                        if outer { (helio_at(3, t), -helio_at(2, t)) } else { (-helio_at(2, t), helio_at(1, t)) };
                    let hub = slow.normalize() * big;
                    let arm = fast.normalize() * small * if outer { 1.0 } else { 0.62 };
                    f.circle(Vec3::ZERO, Quat::IDENTITY, big, a(col, 0.35), 1.2);
                    f.circle(hub, Quat::IDENTITY, arm.length(), a(col, 0.55), 1.2);
                    f.line(hub, hub + arm, a(col, 0.4), 1.0);
                    f.dot(hub, 0.08, a(GREY, 1.0));
                    let p = hub + arm;
                    f.sphere(p, 0.11, Mat::Glow(col));
                    f.label(p + Vec3::Y * 0.12, name);
                    if outer {
                        let pts: Vec<Vec3> = (0..=260)
                            .map(|k| {
                                let q = t - (260 - k) as f32 * 0.035;
                                helio_at(3, q).normalize() * big - helio_at(2, q).normalize() * small
                            })
                            .collect();
                        f.trail(&pts, RED, 2.0);
                        f.anchor("mars", p);
                        f.anchor("epicycle", hub);
                    }
                }
                f.anchor("center", Vec3::Y * 0.26);
            }
            f.read(
                "อธิบายดาวเดินถอยหลังด้วย",
                if helio {
                    "โลกแซงดาวอังคาร"
                } else {
                    "วงกลมซ้อนวงกลม (เอพิไซเคิล)"
                },
            );
        },
    )
}

/// ดาวสว่าง: ชื่อ, ไรต์แอสเซนชัน (ชั่วโมง), เดคลิเนชัน (องศา), โชติมาตร
const STARS: [(&str, f32, f32, f32); 62] = [
    ("ซิริอุส", 6.752, -16.72, -1.46),
    ("คาโนปัส", 6.399, -52.70, -0.74),
    ("อาร์คทูรัส", 14.261, 19.18, -0.05),
    ("เวกา", 18.616, 38.78, 0.03),
    ("คาเพลลา", 5.278, 46.0, 0.08),
    ("ไรเจล", 5.242, -8.20, 0.13),
    ("โปรซิออน", 7.655, 5.22, 0.34),
    ("บีเทลจุส", 5.919, 7.41, 0.5),
    ("อะเคอร์นาร์", 1.629, -57.24, 0.46),
    ("อัลแทร์", 19.846, 8.87, 0.76),
    ("อัลดิบะแรน", 4.599, 16.51, 0.86),
    ("แอนทาเรส", 16.490, -26.43, 1.06),
    ("สไปกา", 13.420, -11.16, 0.97),
    ("พอลลักซ์", 7.755, 28.03, 1.14),
    ("โฟมัลฮอต", 22.961, -29.62, 1.16),
    ("เดเนบ", 20.690, 45.28, 1.25),
    ("เรกิวลัส", 10.140, 11.97, 1.35),
    ("แอลฟาเซนทอรี", 14.660, -60.83, -0.27),
    ("ดาวเหนือ", 2.530, 89.26, 1.98),
    // นายพราน
    ("", 5.419, 6.35, 1.64),
    ("", 5.533, -0.30, 2.23),
    ("", 5.604, -1.20, 1.69),
    ("", 5.679, -1.94, 1.77),
    ("", 5.796, -9.67, 2.06),
    // หมีใหญ่ (กระบวยใหญ่)
    ("", 11.062, 61.75, 1.79),
    ("", 11.031, 56.38, 2.37),
    ("", 11.897, 53.69, 2.44),
    ("", 12.257, 57.03, 3.31),
    ("", 12.900, 55.96, 1.77),
    ("", 13.399, 54.93, 2.27),
    ("", 13.792, 49.31, 1.86),
    // แคสซิโอเปีย
    ("", 0.153, 59.15, 2.27),
    ("", 0.675, 56.54, 2.24),
    ("", 0.945, 60.72, 2.47),
    ("", 1.430, 60.24, 2.68),
    ("", 1.907, 63.67, 3.38),
    // กางเขนใต้
    ("", 12.443, -63.10, 0.76),
    ("", 12.795, -59.69, 1.25),
    ("", 12.519, -57.11, 1.63),
    ("", 12.252, -58.75, 2.80),
    // แมงป่อง
    ("", 16.006, -22.62, 2.32),
    ("", 16.091, -19.81, 2.62),
    ("", 15.981, -26.11, 2.89),
    ("", 16.598, -28.22, 2.82),
    ("", 16.836, -34.29, 2.29),
    ("", 16.864, -38.05, 3.0),
    ("", 16.910, -42.36, 3.62),
    ("", 17.203, -43.24, 3.33),
    ("", 17.622, -43.00, 1.87),
    ("", 17.708, -39.03, 2.41),
    ("", 17.560, -37.10, 1.63),
    // สิงโต
    ("", 10.122, 16.76, 3.52),
    ("", 10.333, 19.84, 2.08),
    ("", 10.278, 23.42, 3.44),
    ("", 9.764, 23.77, 2.98),
    ("", 11.235, 20.52, 2.56),
    ("", 11.818, 14.57, 2.14),
    ("", 11.237, 15.43, 3.32),
    // หงส์
    ("", 20.370, 40.26, 2.23),
    ("", 19.512, 27.96, 3.18),
    ("", 20.770, 33.97, 2.48),
    ("", 19.750, 45.13, 2.87),
];

/// (ชื่อจุด, ชื่อกลุ่มดาว, คู่ดาวที่ลากเส้นถึงกัน)
type Figure = (&'static str, &'static str, &'static [(usize, usize)]);
const FIGURES: [Figure; 7] = [
    ("orion", "นายพราน (ดาวเต่า)", &[(7, 19), (7, 22), (19, 20), (20, 21), (21, 22), (20, 5), (22, 23), (23, 5)]),
    ("ursa", "กระบวยใหญ่ (ดาวจระเข้)", &[(24, 25), (25, 26), (26, 27), (27, 24), (27, 28), (28, 29), (29, 30)]),
    ("cassiopeia", "แคสซิโอเปีย (ดาวค้างคาว)", &[(31, 32), (32, 33), (33, 34), (34, 35)]),
    ("crux", "กางเขนใต้", &[(36, 38), (37, 39)]),
    (
        "scorpius",
        "แมงป่อง",
        &[(41, 40), (40, 42), (40, 11), (11, 43), (43, 44), (44, 45), (45, 46), (46, 47), (47, 48), (48, 49), (49, 50)],
    ),
    ("leo", "สิงโต", &[(16, 51), (51, 52), (52, 53), (53, 54), (52, 55), (55, 56), (56, 57), (57, 16)]),
    ("cygnus", "หงส์", &[(15, 58), (58, 59), (60, 58), (58, 61)]),
];

fn sky_sphere() -> Scene {
    let mut camera = cam(20.0, 20.0, 9.0);
    camera.near = 0.3;
    Scene::new(
        camera,
        vec![
            slider("ละติจูดผู้สังเกต", -90.0, 90.0, 13.8, 0.2, "°"),
            slider("เวลาดาราคติ", 0.0, 24.0, 5.5, 0.1, "ชม."),
            toggle("หมุนตามเวลา", true),
        ],
        |f, c| {
            let r = 3.0;
            let lat = c.p[0].to_radians();
            let lst = c.p[1] + if c.on(2) { c.t * 0.15 } else { 0.0 };
            // แกน: +y จุดเหนือศีรษะ, -z ทิศเหนือ, +x ทิศตะวันออก
            let pole = vec3(0.0, lat.sin(), -lat.cos());
            let south = vec3(0.0, lat.cos(), lat.sin()); // จุดบนเมริเดียนที่เดคลิเนชัน 0
            let dir = move |ra: f32, dec: f32| {
                let h = (lst - ra) / 24.0 * TAU;
                let d = dec.to_radians();
                pole * d.sin() + (south * h.cos() - Vec3::X * h.sin()) * d.cos()
            };
            f.ring(Vec3::ZERO, Quat::IDENTITY, 0.0, r, RingKind::Zone([0.25, 0.5, 0.35]), 0.35);
            f.circle(Vec3::ZERO, Quat::IDENTITY, r, a(GREEN, 0.8), 1.8);
            f.sphere(Vec3::ZERO, r, Mat::Ghost([0.35, 0.45, 0.8], 0.3));
            for (p, n) in [
                (vec3(0.0, 0.0, -r), "เหนือ"),
                (vec3(0.0, 0.0, r), "ใต้"),
                (vec3(r, 0.0, 0.0), "ตะวันออก"),
                (vec3(-r, 0.0, 0.0), "ตะวันตก"),
            ] {
                f.label(p * 1.06, n);
            }
            let great = |f: &mut Frame, g: &dyn Fn(f32) -> Vec3, col: Rgb| {
                let pts: Vec<Vec3> = (0..=96).map(|i| g(i as f32 / 96.0) * r).collect();
                f.path(&pts, a(col, 0.75), 1.6);
            };
            great(f, &|u| dir(u * 24.0, 0.0), CYAN);
            let ob = 23.44f32.to_radians();
            let ecl = move |l: f32| {
                let (s, co) = l.sin_cos();
                let ra = (s * ob.cos()).atan2(co) / TAU * 24.0;
                dir(ra, (s * ob.sin()).asin().to_degrees())
            };
            great(f, &|u| ecl(u * TAU), AMBER);
            f.line(pole * -r, pole * r, a(GREY, 0.5), 1.2);
            let up = |d: Vec3| if d.y > -0.02 { 1.0 } else { 0.22 };
            for (name, ra, dec, mag) in STARS {
                let d = dir(ra, dec);
                let k = up(d);
                f.dot(d * r, 0.24 - 0.035 * mag.max(-1.0), a(WHITE, k));
                if !name.is_empty() && mag < 1.0 && k > 0.5 {
                    f.label(d * r, name);
                }
            }
            for (key, name, lines) in FIGURES {
                let mut mid = Vec3::ZERO;
                for &(i, j) in lines {
                    let (p, q) = (dir(STARS[i].1, STARS[i].2), dir(STARS[j].1, STARS[j].2));
                    f.line(p * r, q * r, a([0.6, 0.75, 1.0], 0.75 * up(p + q)), 1.4);
                    mid += p + q;
                }
                let mid = mid.normalize() * r;
                f.anchor(key, mid);
                if mid.y > 0.0 {
                    f.label(mid * 1.04, name);
                }
            }
            f.dot(Vec3::ZERO, 0.2, a(GREEN, 1.0));
            f.anchor("observer", Vec3::Y * 0.05);
            f.anchor("pole", pole * r * if lat >= 0.0 { 1.0 } else { -1.0 });
            f.anchor("equator", dir(lst + 2.0, 0.0) * r);
            f.anchor("ecliptic", ecl(1.2) * r);
            f.read("ขั้วฟ้าสูงจากขอบฟ้า", format!("{}°", num(c.p[0].abs(), 1)));
            f.read("ดาวที่ไม่เคยตก", format!("เดคลิเนชันเกิน {}°", num(90.0 - c.p[0].abs(), 0)));
        },
    )
}

/// สีของแสงที่ความยาวคลื่น `nm`
pub fn wavelength_color(nm: f32) -> Rgb {
    let bump = |mid: f32, w: f32| (-((nm - mid) / w).powi(2)).exp();
    let r = bump(610.0, 55.0) + 0.35 * bump(425.0, 25.0);
    let edge = smooth(375.0, 420.0, nm) * smooth(760.0, 690.0, nm);
    [r.min(1.0), bump(543.0, 50.0), bump(455.0, 35.0)]
        .map(|v| (v * (0.35 + 0.65 * edge) * if edge > 0.0 { 1.0 } else { 0.0 }).min(1.0))
}

fn spectrum() -> Scene {
    Scene::new(
        cam(25.0, 18.0, 9.0).fit(1.5),
        vec![slider("ความยาวคลื่น", -13.0, 3.0, -6.26, 0.02, "log เมตร")],
        |f, c| {
            let lg = c.p[0];
            let m = 10f32.powf(lg);
            let (name, col): (&str, Rgb) = match lg {
                x if x < -11.0 => ("รังสีแกมมา", VIOLET),
                x if x < -8.0 => ("รังสีเอกซ์", [0.5, 0.45, 1.0]),
                x if x < -6.42 => ("อัลตราไวโอเลต", [0.62, 0.4, 1.0]),
                x if x < -6.12 => ("แสงที่ตามองเห็น", wavelength_color(m * 1e9)),
                x if x < -3.0 => ("อินฟราเรด", [1.0, 0.35, 0.22]),
                x if x < -0.5 => ("ไมโครเวฟ", [1.0, 0.65, 0.35]),
                _ => ("คลื่นวิทยุ", [0.75, 0.8, 0.6]),
            };
            // จำนวนลูกคลื่นในภาพเป็นสเกลลอการิทึม
            let n = 1.3 + (3.0 - lg) * 0.85;
            let at = |u: f32| ((u * n) - c.t * 0.5) * TAU;
            let x = |u: f32| -4.3 + 8.6 * u;
            const K: usize = 420;
            let e: Vec<Vec3> = (0..=K)
                .map(|i| {
                    let u = i as f32 / K as f32;
                    vec3(x(u), at(u).sin() * 1.05, 0.0)
                })
                .collect();
            let b: Vec<Vec3> = (0..=K)
                .map(|i| {
                    let u = i as f32 / K as f32;
                    vec3(x(u), 0.0, at(u).sin() * 1.05)
                })
                .collect();
            f.path(&e, a(col, 1.0), 3.0);
            f.path(&b, a(CYAN, 0.6), 1.8);
            for i in 0..=60 {
                let u = i as f32 / 60.0;
                f.line(vec3(x(u), 0.0, 0.0), vec3(x(u), at(u).sin() * 1.05, 0.0), a(col, 0.35), 1.2);
                f.line(vec3(x(u), 0.0, 0.0), vec3(x(u), 0.0, at(u).sin() * 1.05), a(CYAN, 0.2), 1.0);
            }
            f.arrow(vec3(-4.5, 0.0, 0.0), vec3(4.9, 0.0, 0.0), GREY, 1.4);
            // แถบสเปกตรัมทั้งช่วง
            let bar = |l: f32| (l + 13.0) / 16.0 * 8.6 - 4.3;
            for i in 0..120 {
                let (l0, l1) = (-13.0 + i as f32 / 7.5, -13.0 + (i + 1) as f32 / 7.5);
                let mid = (l0 + l1) * 0.5;
                let c = if (-6.5..-6.1).contains(&mid) {
                    WHITE
                } else {
                    mix(VIOLET, [0.9, 0.35, 0.2], (mid + 13.0) / 16.0)
                };
                f.quad(
                    [
                        vec3(bar(l0), -1.9, 0.0),
                        vec3(bar(l1), -1.9, 0.0),
                        vec3(bar(l1), -1.65, 0.0),
                        vec3(bar(l0), -1.65, 0.0),
                    ],
                    a(c, 0.55),
                    false,
                );
            }
            f.cone(vec3(bar(lg), -1.35, 0.0), vec3(bar(lg), -1.6, 0.0), 0.1, 0.0, a(WHITE, 1.0));
            for (l, n) in
                [(-12.0, "แกมมา"), (-9.5, "เอกซ์"), (-7.2, "UV"), (-4.6, "IR"), (-1.8, "ไมโครเวฟ"), (1.5, "วิทยุ")]
            {
                f.label(vec3(bar(l), -2.15, 0.0), n);
            }
            f.anchor("electric", vec3(-1.8, 1.05, 0.0));
            f.anchor("magnetic", vec3(1.4, 0.0, 1.05));
            f.anchor("visible", vec3(bar(-6.27), -1.62, 0.0));
            f.read("ชนิด", name);
            let len = match m {
                m if m < 1e-9 => format!("{} พิโกเมตร", sci(m * 1e12)),
                m if m < 1e-6 => format!("{} นาโนเมตร", num(m * 1e9, 0)),
                m if m < 1e-3 => format!("{} ไมโครเมตร", num(m * 1e6, 1)),
                m if m < 1.0 => format!("{} มิลลิเมตร", num(m * 1e3, 0)),
                m => format!("{} เมตร", num(m, 0)),
            };
            f.read("ความยาวคลื่น", len);
            f.read("พลังงานโฟตอน", format!("{} eV", sci(1.23984e-6 / m)));
            // กฎการกระจัดของวีน T = 2.898 มม.·K / λ
            f.read("วัตถุที่แผ่คลื่นนี้แรงสุด", format!("ร้อน {} K", sci(2.898e-3 / m)));
        },
    )
}

fn prism() -> Scene {
    let params = vec![
        choice("ก๊าซที่แสงผ่าน", &["ไม่มี", "ไฮโดรเจน", "ฮีเลียม", "โซเดียม", "แคลเซียม"]).start(1),
        slider("เรดชิฟต์ z", 0.0, 0.3, 0.0, 0.005, ""),
        choice("ชนิดสเปกตรัม", &["ดูดกลืน", "เปล่งแสง"]),
    ];
    Scene::new(cam(-12.0, 16.0, 9.0).fit(1.6), params, |f, c| {
        // เส้นสเปกตรัมหลักในช่วงที่ตามองเห็น (นาโนเมตร)
        const LINES: [&[f32]; 5] = [
            &[],
            &[656.3, 486.1, 434.0, 410.2],
            &[667.8, 587.6, 501.6, 492.2, 471.3, 447.1],
            &[589.0, 589.6],
            &[393.4, 396.8, 422.7],
        ];
        let gas = c.pick(0).min(4);
        let z = c.p[1];
        let emit = c.pick(2) == 1;
        f.light = vec3(-20.0, 40.0, 60.0);
        f.ambient = 0.4;
        let (p0, p1, p2) = (vec3(-1.6, -0.8, 0.0), vec3(0.2, -0.8, 0.0), vec3(-0.7, 0.8, 0.0));
        let d = Vec3::Z * 0.8;
        for s in [1.0, -1.0] {
            f.tri([p0 + d * s, p1 + d * s, p2 + d * s], [0.6, 0.8, 1.0, 0.22], true);
        }
        for (p, q) in [(p0, p1), (p1, p2), (p2, p0)] {
            f.quad([p - d, q - d, q + d, p + d], [0.6, 0.8, 1.0, 0.14], true);
            f.line(p + d, q + d, a(WHITE, 0.5), 1.2);
            f.line(p - d, q - d, a(WHITE, 0.3), 1.0);
            f.line(p - d, p + d, a(WHITE, 0.4), 1.0);
        }
        f.star(vec3(-5.0, -0.7, 0.0), 0.34, [1.0, 0.9, 0.7]);
        f.line(vec3(-4.7, -0.65, 0.0), vec3(-1.18, -0.05, 0.0), a(WHITE, 0.95), 5.0);
        if gas > 0 {
            let mut r = Rng::new(8);
            for _ in 0..260 {
                f.dot(vec3(-3.0, -0.36, 0.0) + r.dir() * 0.62 * r.f().cbrt(), 0.09, [0.6, 0.75, 1.0, 0.3]);
            }
        }
        f.anchor("gas", vec3(-3.0, 0.2, 0.0));
        // แสงสีม่วงหักเหมากกว่าสีแดง
        let screen = |nm: f32| vec3(4.0, 1.35 - (nm - 380.0) / 370.0 * 2.7 - 0.6, 0.0);
        const N: usize = 185;
        for i in 0..N {
            let nm = 380.0 + (i as f32 + 0.5) * 2.0;
            let rest = nm / (1.0 + z);
            let near = LINES[gas].iter().map(|l| (l - rest).abs()).fold(99.0, f32::min);
            let line = smooth(2.6, 0.8, near);
            let k = if gas == 0 {
                1.0
            } else if emit {
                line + 0.03
            } else {
                1.0 - 0.94 * line
            };
            let col = wavelength_color(nm);
            let (hi, lo) = (screen(nm - 1.0), screen(nm + 1.0));
            let w = Vec3::Z * 1.1;
            f.quad([hi - w, lo - w, lo + w, hi + w], a(col, k), false);
            if i % 3 == 0 {
                let entry = vec3(-0.32, 0.02, 0.0);
                f.line(entry, screen(nm), a(col, 0.22 * k), 2.0);
            }
        }
        f.line(vec3(-1.18, -0.05, 0.0), vec3(-0.32, 0.02, 0.0), a(WHITE, 0.7), 4.0);
        f.anchor("prism", p2);
        f.anchor("red", screen(690.0) + Vec3::Z * 1.1);
        f.anchor("violet", screen(410.0) + Vec3::Z * 1.1);
        let first = LINES[gas].first().copied().unwrap_or(500.0);
        f.anchor("line", screen((first * (1.0 + z)).min(745.0)));
        if gas > 0 {
            f.read("เส้นแรกอยู่ที่", format!("{} นาโนเมตร (ปกติ {})", num(first * (1.0 + z), 1), num(first, 1)));
        }
        // ความเร็วจากดอปเปลอร์แบบสัมพัทธภาพ
        let q = (1.0 + z).powi(2);
        f.read("ถอยห่างด้วยความเร็ว", format!("{} กม./วินาที", num((q - 1.0) / (q + 1.0) * 299_792.0, 0)));
    })
}

fn telescope() -> Scene {
    let params = vec![
        choice("แบบกล้อง", &["หักเหแสง", "สะท้อนแสงแบบนิวตัน", "แคสซิเกรน", "เว็บบ์ (JWST)"]).start(1),
        slider("เส้นผ่านศูนย์กลาง", 0.05, 39.0, 2.4, 0.05, "ม."),
    ];
    Scene::new(cam(35.0, 16.0, 9.5).fit(1.6), params, |f, c| {
        let kind = c.pick(0).min(3);
        f.light = vec3(30.0, 50.0, 60.0);
        f.ambient = 0.3;
        let glass = [0.55, 0.8, 1.0, 0.35];
        let gold = if kind == 3 { [1.0, 0.75, 0.25, 1.0] } else { [0.75, 0.82, 0.9, 1.0] };
        // กระจกเว้าหันไปทาง -x ขอบที่ x=2.4
        let bowl = |f: &mut Frame, x0: f32, rad: f32, depth: f32, hole: f32, col: Rgba| {
            let at = |r: f32, w: f32| vec3(x0 - depth * (r / rad).powi(2), r * w.cos(), r * w.sin());
            for i in 0..8 {
                for j in 0..36 {
                    let (r0, r1) = (hole + (rad - hole) * i as f32 / 8.0, hole + (rad - hole) * (i + 1) as f32 / 8.0);
                    let (w0, w1) = (j as f32 / 36.0 * TAU, (j + 1) as f32 / 36.0 * TAU);
                    f.quad([at(r0, w0), at(r1, w0), at(r1, w1), at(r0, w1)], col, true);
                }
            }
        };
        let ray = |f: &mut Frame, pts: &[Vec3], k: usize| {
            f.path(pts, a(AMBER, 0.6), 1.5);
            let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            let mut s = (c.t * 2.2 + k as f32 * 0.7) % total;
            for w in pts.windows(2) {
                let d = w[0].distance(w[1]);
                if s <= d {
                    f.dot(w[0].lerp(w[1], s / d), 0.13, a(WHITE, 1.0));
                    break;
                }
                s -= d;
            }
        };
        let offs = [
            vec3(0.0, 1.0, 0.0),
            vec3(0.0, -1.0, 0.0),
            vec3(0.0, 0.0, 1.0),
            vec3(0.0, 0.0, -1.0),
            vec3(0.0, 0.62, 0.62),
            vec3(0.0, -0.62, -0.62),
        ];
        match kind {
            0 => {
                f.sphere(vec3(-2.6, 0.0, 0.0), 1.0, Mat::Ghost([0.55, 0.8, 1.0], 1.0)).scale(vec3(0.16, 1.15, 1.15));
                f.cone(vec3(-2.6, 0.0, 0.0), vec3(1.4, 0.0, 0.0), 1.18, 0.4, [0.5, 0.6, 0.8, 0.1]);
                f.sphere(vec3(2.35, 0.0, 0.0), 0.3, Mat::Ghost([0.55, 0.8, 1.0], 1.0)).scale(vec3(0.3, 1.0, 1.0));
                for (k, o) in offs.iter().enumerate() {
                    ray(
                        f,
                        &[
                            vec3(-5.0, 0.0, 0.0) + *o,
                            vec3(-2.6, 0.0, 0.0) + *o,
                            vec3(1.8, 0.0, 0.0),
                            vec3(2.35, 0.0, 0.0) - *o * 0.13,
                            vec3(3.6, 0.0, 0.0) - *o * 0.13,
                        ],
                        k,
                    );
                }
                f.anchor("primary", vec3(-2.6, 1.15, 0.0));
                f.anchor("focus", vec3(1.8, 0.0, 0.0));
                f.anchor("secondary", vec3(2.35, 0.3, 0.0));
            }
            1 => {
                bowl(f, 2.4, 1.15, 0.2, 0.0, gold);
                f.cone(vec3(-2.8, 0.0, 0.0), vec3(2.5, 0.0, 0.0), 1.25, 1.25, [0.5, 0.6, 0.8, 0.08]);
                f.cuboid(
                    vec3(-1.3, 0.0, 0.0),
                    vec3(0.03, 0.28, 0.2),
                    Quat::from_rotation_z(PI / 4.0),
                    [0.85, 0.9, 1.0, 1.0],
                );
                for (k, o) in offs.iter().enumerate() {
                    ray(
                        f,
                        &[
                            vec3(-5.0, 0.0, 0.0) + *o,
                            vec3(2.2, 0.0, 0.0) + *o,
                            vec3(-1.3, 0.0, 0.0) + *o * 0.22,
                            vec3(-1.3, 1.75, 0.0),
                        ],
                        k,
                    );
                }
                f.anchor("primary", vec3(2.3, 1.1, 0.0));
                f.anchor("secondary", vec3(-1.3, 0.1, 0.0));
                f.anchor("focus", vec3(-1.3, 1.75, 0.0));
            }
            _ => {
                if kind == 2 {
                    bowl(f, 2.2, 1.2, 0.24, 0.24, gold);
                    f.cone(vec3(-2.0, 0.0, 0.0), vec3(2.3, 0.0, 0.0), 1.3, 1.3, [0.5, 0.6, 0.8, 0.07]);
                } else {
                    // กระจกหกเหลี่ยม 18 บาน และฉากบังแดด 5 ชั้น
                    for q in -2i32..=2 {
                        for s in -2i32..=2 {
                            if (q + s).abs() > 2 || (q, s) == (0, 0) {
                                continue;
                            }
                            let h = 0.3;
                            let (y, z) = (h * 3f32.sqrt() * (s as f32 + q as f32 / 2.0), h * 1.5 * q as f32);
                            let x = 2.2 - 0.12 * (y * y + z * z);
                            let mid = vec3(x, y, z);
                            for k in 0..6 {
                                let v = |k: i32| {
                                    let w = PI / 3.0 * k as f32;
                                    mid + vec3(0.0, w.sin(), w.cos()) * h * 0.96
                                };
                                f.tri([mid, v(k), v(k + 1)], gold, true);
                            }
                        }
                    }
                    for i in 0..5 {
                        let y = -1.75 - 0.1 * i as f32;
                        f.quad(
                            [vec3(-1.6, y, 0.0), vec3(1.4, y, -1.9), vec3(4.2, y, 0.0), vec3(1.4, y, 1.9)],
                            [0.85, 0.7, 0.8, 0.5],
                            false,
                        );
                    }
                    f.anchor("shield", vec3(0.6, -1.75, 1.2));
                }
                f.sphere(vec3(-1.5, 0.0, 0.0), 0.3, Mat::Flat([gold[0], gold[1], gold[2]])).scale(vec3(0.25, 1.0, 1.0));
                for (k, o) in offs.iter().enumerate() {
                    ray(
                        f,
                        &[
                            vec3(-5.0, 0.0, 0.0) + *o,
                            vec3(2.05, 0.0, 0.0) + *o,
                            vec3(-1.45, 0.0, 0.0) + *o * 0.24,
                            vec3(3.1, 0.0, 0.0),
                        ],
                        k,
                    );
                }
                f.anchor("primary", vec3(2.1, 1.1, 0.0));
                f.anchor("secondary", vec3(-1.5, 0.3, 0.0));
                f.anchor("focus", vec3(3.1, 0.0, 0.0));
            }
        }
        let _ = glass;
        f.anchor("light", vec3(-4.6, 1.0, 0.0));
        let d = c.p[1];
        // เกณฑ์ของเรย์ลี 1.22 λ/D ที่ 550 นาโนเมตร
        f.read("แยกรายละเอียดได้", format!("{} พิลิปดา (ที่ 550 นาโนเมตร)", num(1.22 * 550e-9 / d * 206_265.0, 4)));
        f.read("รับแสงเทียบตาคน (7 มม.)", format!("{} เท่า", num((d / 0.007).powi(2), 0)));
    })
}

fn ladder() -> Scene {
    Scene::new(
        cam(25.0, 26.0, 10.0).fit(1.5),
        vec![choice("ขั้นบันได", &["ทั้งหมด", "พารัลแลกซ์", "เซเฟอิด", "ซูเปอร์โนวา Ia", "กฎฮับเบิล"])],
        |f, c| {
            let pick = c.pick(0);
            f.dot(Vec3::ZERO, 0.3, a(AMBER, 1.0));
            f.label(Vec3::Y * 0.12, "เรา");
            // รัศมีเป็นสเกลลอการิทึมของระยะ (ปีแสง)
            let r = |ly: f32| ly.log10() * 0.36;
            let steps = [
                ("parallax", "พารัลแลกซ์ ~3 หมื่นปีแสง", 3e4f32, CYAN),
                ("cepheid", "เซเฟอิด ~1 ร้อยล้านปีแสง", 1e8, AMBER),
                ("snia", "ซูเปอร์โนวา Ia ~หมื่นล้านปีแสง", 1e10, VIOLET),
                ("hubble", "กฎฮับเบิล ถึงขอบที่สังเกตได้", 4.6e10, RED),
            ];
            for (i, (key, name, ly, col)) in steps.into_iter().enumerate() {
                let on = pick == 0 || pick == i + 1;
                f.sphere(Vec3::ZERO, r(ly), Mat::Ghost(col, if on { 0.42 } else { 0.06 }));
                f.circle(Vec3::ZERO, Quat::IDENTITY, r(ly), a(col, if on { 0.85 } else { 0.15 }), 1.6);
                let p = polar(r(ly), 0.9 + i as f32 * 1.25);
                f.anchor(key, p);
                if on {
                    f.label(p, name);
                }
            }
            let mut g = Rng::new(12);
            for _ in 0..260 {
                let ly = 10f32.powf(1.0 + 9.4 * g.f());
                let p = g.dir() * r(ly);
                f.dot(p, 0.07, a(mix(WHITE, [1.0, 0.5, 0.4], ly.log10() / 10.0), 0.8));
            }
            if pick <= 1 {
                // เรขาคณิตพารัลแลกซ์ (ขยายวงโคจรโลก)
                let w = c.t * 0.8;
                let e = polar(0.32, w);
                f.circle(Vec3::ZERO, Quat::IDENTITY, 0.32, a(BLUE, 0.7), 1.3);
                f.sphere(e, 0.05, Mat::Glow(BLUE));
                let star = vec3(1.0, 0.45, 0.2);
                f.dot(star, 0.2, a(WHITE, 1.0));
                let far = star + (star - e).normalize() * 1.5;
                f.line(e, far, a(CYAN, 0.8), 1.5);
                f.dot(far, 0.12, a(CYAN, 1.0));
            }
            f.read(
                "หลักการ",
                [
                    "แต่ละขั้นปรับเทียบขั้นถัดไป",
                    "มุมที่ดาวใกล้ขยับเมื่อโลกโคจร",
                    "คาบบอกกำลังส่องสว่างจริง",
                    "ความสว่างสูงสุดใกล้เคียงกัน",
                    "เรดชิฟต์บอกระยะ",
                ][pick.min(4)],
            );
        },
    )
}

fn habitable() -> Scene {
    Scene::new(
        cam(15.0, 42.0, 11.0),
        vec![slider("มวลดาวฤกษ์", 0.1, 1.6, 1.0, 0.02, "เท่าดวงอาทิตย์")],
        |f, c| {
            let m = c.p[0];
            let l = luminosity(m);
            // ขอบเขตคร่าวของ Kopparapu et al. (2013): 0.99 และ 1.70 au สำหรับดวงอาทิตย์
            let (inner, outer) = (0.99 * l.sqrt(), 1.70 * l.sqrt());
            let s = |au: f32| (au.max(0.001) * 60.0).ln_1p() * 0.92;
            f.light = Vec3::ZERO;
            f.ambient = 0.08;
            f.star(Vec3::ZERO, 0.18 + 0.2 * m.powf(0.8), blackbody(surface_temp(m)));
            f.ring(Vec3::ZERO, Quat::IDENTITY, s(inner), s(outer), RingKind::Zone(GREEN), 0.45);
            f.circle(Vec3::ZERO, Quat::IDENTITY, s(inner), a(RED, 0.8), 1.8);
            f.circle(Vec3::ZERO, Quat::IDENTITY, s(outer), a(CYAN, 0.8), 1.8);
            for (name, au, col, r) in [
                ("ระยะดาวศุกร์", 0.723f32, AMBER, 0.12),
                ("ระยะโลก", 1.0, BLUE, 0.125),
                ("ระยะดาวอังคาร", 1.524, RED, 0.08),
                ("พร็อกซิมา b", 0.0485, VIOLET, 0.12),
                ("TRAPPIST-1e", 0.0293, GREEN, 0.11),
            ] {
                let p = polar(s(au), c.t * 0.12 * au.powf(-0.5) + au * 9.0);
                f.circle(Vec3::ZERO, Quat::IDENTITY, s(au), a(col, 0.25), 1.0);
                f.sphere(p, r, Mat::Rock(col, col.map(|v| v * 0.6)));
                f.label(p + Vec3::Y * r, name);
                if name == "ระยะโลก" {
                    f.anchor("earth", p);
                }
                if name == "TRAPPIST-1e" {
                    f.anchor("trappist", p);
                }
            }
            f.anchor("inner", polar(s(inner), 2.6));
            f.anchor("outer", polar(s(outer), 4.0));
            f.anchor("zone", polar(s((inner * outer).sqrt()), 5.2));
            f.read("เขตอยู่อาศัยได้", format!("{}–{} au", num(inner, 2), num(outer, 2)));
            f.read(
                "ระยะโลกอยู่",
                if 1.0 < inner {
                    "ร้อนเกินไป"
                } else if 1.0 > outer {
                    "หนาวเกินไป"
                } else {
                    "ในเขต"
                },
            );
            f.read(
                "ชนิดดาว",
                if m < 0.45 {
                    "แคระแดง (M)"
                } else if m < 0.8 {
                    "ส้ม (K)"
                } else if m < 1.04 {
                    "เหลือง (G)"
                } else {
                    "ขาวเหลือง (F)"
                },
            );
        },
    )
}

fn messengers() -> Scene {
    Scene::new(
        cam(10.0, 20.0, 10.5).fit(1.6),
        vec![choice("ผู้ส่งสาร", &["ทั้งหมด", "แสง", "คลื่นความโน้มถ่วง", "นิวทริโน", "รังสีคอสมิก"])],
        |f, c| {
            let pick = c.pick(0);
            let on = |i: usize| pick == 0 || pick == i;
            let src = vec3(-4.0, 0.6, 0.0);
            let home = vec3(4.0, -0.4, 0.0);
            f.light = src;
            f.ambient = 0.2;
            f.glow(src, 2.4, AMBER, 0.8);
            for s in [0.0, PI] {
                f.star(src + polar(0.28, c.t * 3.0 + s), 0.14, [0.75, 0.88, 1.0]);
            }
            f.sphere(home, 0.6, Mat::Earth).rot(Quat::from_rotation_y(c.t * 0.2));
            let ax = (home - src).normalize();
            let up = ax.any_orthonormal_vector();
            let side = ax.cross(up);
            let len = src.distance(home) - 0.6;
            if on(1) {
                let pts: Vec<Vec3> = (0..=160)
                    .map(|i| {
                        let u = i as f32 / 160.0;
                        src + ax * len * u + Vec3::Y * (0.9 * (u * PI).sin() + 0.14 * (u * 60.0 - c.t * 9.0).sin())
                    })
                    .collect();
                f.path(&pts, a(AMBER, 0.95), 2.4);
            }
            if on(2) {
                for i in 0..7 {
                    let u = ((i as f32 + c.t * 0.9) / 7.0).fract();
                    let face = Quat::from_rotation_arc(Vec3::Y, ax);
                    let sq = 1.0 + 0.25 * (u * 30.0).sin();
                    let pts: Vec<Vec3> = (0..=48)
                        .map(|k| {
                            let w = k as f32 / 48.0 * TAU;
                            src + ax * len * u + face * vec3((0.3 + u) * sq * w.cos(), 0.0, (0.3 + u) / sq * w.sin())
                        })
                        .collect();
                    f.path(&pts, a(CYAN, 0.75 * (1.0 - u * 0.6)), 2.0);
                }
            }
            let mut r = Rng::new(56);
            if on(3) {
                for _ in 0..60 {
                    // นิวทริโนทะลุโลกไปได้
                    let u = (r.f() + c.t * 0.28).fract() * 1.25;
                    let o = (up * r.gauss() + side * r.gauss()) * 0.28;
                    let p = src + ax * len * u * 1.05 + o - Vec3::Y * 0.5 * (u.min(1.0) * PI).sin();
                    f.dot(p, 0.1, a(GREEN, 0.9));
                }
            }
            if on(4) {
                for k in 0..4 {
                    // อนุภาคมีประจุถูกสนามแม่เหล็กเบี่ยงจนไม่ชี้กลับไปที่แหล่ง
                    let bend = r.dir() * 2.2;
                    let at =
                        |u: f32| src + ax * len * u + bend * (u * PI).sin() * (1.0 + 0.4 * (u * 9.0 + k as f32).sin());
                    let pts: Vec<Vec3> = (0..=70).map(|i| at(i as f32 / 70.0)).collect();
                    f.path(&pts, a(RED, 0.35), 1.3);
                    f.dot(at((c.t * 0.12 + k as f32 * 0.25).fract()), 0.16, a(RED, 1.0));
                }
            }
            f.anchor("source", src + Vec3::Y * 0.4);
            f.anchor("light", src + ax * len * 0.5 + Vec3::Y * 0.9);
            f.anchor("gw", src + ax * len * 0.68);
            f.anchor("neutrino", src + ax * len * 0.4 - Vec3::Y * 0.5);
            f.anchor("cosmic", src + ax * len * 0.75 + vec3(0.0, 1.5, 0.4));
            f.anchor("earth", home + Vec3::Y * 0.6);
        },
    )
}

fn scale() -> Scene {
    Scene::new(cam(25.0, 18.0, 8.0), vec![slider("ขนาด", 6.0, 27.0, 7.1, 0.05, "log เมตร")], |f, c| {
        let here = c.p[0];
        // (เส้นผ่านศูนย์กลางเป็น log10 เมตร, ชื่อ, สี, หัวข้อ)
        const THINGS: [(f32, &str, Rgb, &str); 13] = [
            (6.54, "ดวงจันทร์", [0.75, 0.74, 0.7], "moon"),
            (7.11, "โลก", BLUE, "earth"),
            (8.15, "ดาวพฤหัสบดี", [0.9, 0.72, 0.55], "jupiter"),
            (9.14, "ดวงอาทิตย์", AMBER, "sun"),
            (11.48, "วงโคจรโลก", CYAN, "earth"),
            (12.95, "วงโคจรเนปจูน", BLUE, "neptune"),
            (13.56, "เฮลิโอสเฟียร์", AMBER, "heliosphere"),
            (16.2, "เมฆออร์ต", [0.6, 0.78, 1.0], "oort-cloud"),
            (16.6, "ถึงดาวฤกษ์ที่ใกล้ที่สุด", WHITE, "distance-ladder"),
            (20.98, "ทางช้างเผือก", [0.7, 0.8, 1.0], "milky-way"),
            (22.98, "กลุ่มกาแล็กซีท้องถิ่น", VIOLET, "local-group"),
            (24.69, "ลานิอาเคอา", AMBER, "laniakea"),
            (26.94, "เอกภพที่สังเกตได้", RED, "cosmic-web"),
        ];
        let mut best = ("", 99.0f32);
        // วางทรงกลมเรียงแถวจากเล็กไปใหญ่ ผิวชิดกัน ให้ชิ้นที่ใกล้ขนาดอ้างอิงอยู่กลางจอ
        let size = |lg: f32| 10f32.powf(lg - here) * 1.6;
        let mut row = [Vec3::ZERO; 4];
        let mut edge = 0.0;
        for (i, p) in row.iter_mut().enumerate() {
            let r = size(THINGS[i].0);
            *p = vec3(edge - r * 0.75, 0.0, -r * 0.66);
            edge -= r * 1.75 + 0.12 * size(THINGS[i].0).min(3.0);
        }
        let mid = (0..4)
            .min_by(|a, b| (THINGS[*a].0 - here).abs().total_cmp(&(THINGS[*b].0 - here).abs()))
            .map_or(Vec3::ZERO, |i| row[i]);
        for (i, (lg, name, col, slug)) in THINGS.into_iter().enumerate() {
            let r = size(lg);
            if (lg - here).abs() < best.1 {
                best = (name, (lg - here).abs());
            }
            // ลูกที่ใหญ่กว่าจอมากจะบังทั้งฉาก รอให้ผู้ใช้เลื่อนไปถึงก่อน
            if !(0.02..60.0).contains(&r) || (lg < 9.5 && r > 9.0) {
                continue;
            }
            let fade = smooth(0.02, 0.1, r) * smooth(60.0, 9.0, r);
            if lg < 9.5 {
                let mat = match i {
                    0 => Mat::Tex { name: "moon", tint: [1.0; 3], lon0: -180.0 },
                    1 => Mat::Earth,
                    2 => Mat::Tex { name: "jupiter", tint: [1.0; 3], lon0: -180.0 },
                    _ => Mat::Star([1.0, 0.72, 0.32], 0.2),
                };
                let p = row[i] - mid;
                f.sphere(p, r, mat).rot(Quat::from_rotation_y(c.t * 0.1));
                f.link(p + Vec3::Y * r.min(3.0) * 1.02, name, slug);
            } else {
                f.sphere(Vec3::ZERO, r, Mat::Ghost(col, 0.5 * fade));
                f.circle(Vec3::ZERO, Quat::IDENTITY, r, a(col, 0.8 * fade), 1.8);
                if r < 5.0 {
                    f.link(polar(r, 0.8 + i as f32), name, slug);
                }
            }
        }
        f.anchor("here", polar(1.6, 5.4));
        f.anchor("inside", Vec3::ZERO);
        f.read(
            "ความกว้างของวงอ้างอิง",
            if here < 9.0 {
                format!("{} กม.", num(10f32.powf(here - 3.0), 0))
            } else if here < 14.5 {
                format!("{} au", sci(10f32.powf(here - 11.175)))
            } else {
                let ly = here - 15.976;
                if ly < 5.0 {
                    format!("{} ปีแสง", sci(10f32.powf(ly)))
                } else {
                    format!("{} ปีแสง", pow10(10f32.powf(ly.fract()), ly as i32))
                }
            },
        );
        f.read("ใกล้เคียงกับ", best.0);
    })
}
