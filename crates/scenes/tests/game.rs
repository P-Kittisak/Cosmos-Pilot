//! ภาพของทุกสถานที่ในเกมต้องมีของให้เห็นและไม่มีค่าเสีย

use glam::{Quat, Vec3, vec2, vec3};
use te_scenes::frame::Frame;
use te_scenes::site::{Now, Site};
use te_scenes::{body, craft, ship};

fn check(name: &str, f: &Frame) {
    assert!(f.is_finite(), "{name} มีค่าเสีย");
    let n = f.spheres.len() + f.dots.len() + f.tris.len() + f.clouds.len() + f.fogs.len() + f.lines.len();
    assert!(n > 0, "{name} ว่างเปล่า");
}

const BODIES: &[&str] = &[
    "sun",
    "mercury",
    "venus",
    "earth",
    "mars",
    "jupiter",
    "saturn",
    "uranus",
    "neptune",
    "moon",
    "phobos",
    "deimos",
    "io",
    "europa",
    "ganymede",
    "callisto",
    "mimas",
    "enceladus",
    "tethys",
    "dione",
    "rhea",
    "titan",
    "iapetus",
    "miranda",
    "ariel",
    "umbriel",
    "titania",
    "oberon",
    "triton",
    "charon",
    "pluto",
    "ceres",
    "haumea",
    "makemake",
    "eris",
    "sedna",
    "vesta",
    "psyche",
    "bennu",
    "ryugu",
    "eros",
    "apophis",
    "didymos",
    "arrokoth",
    "churyumov",
    "comet",
    "halley",
    "oumuamua",
    "borisov",
    "3i-atlas",
    "trappist-1b",
    "trappist-1e",
    "trappist-1h",
];

#[test]
fn bodies_are_drawn_at_true_size() {
    for slug in BODIES {
        let f = body::real(slug, Quat::from_rotation_y(1.0), vec3(3000.0, 0.0, 0.0), 12.0);
        check(slug, &f);
        let s = &f.spheres[0];
        assert!((0.3..1.8).contains(&s.scale.max_element()), "{slug}: {}", s.scale);
    }
}

#[test]
fn sites_are_drawn_before_and_after_their_events() {
    for slug in [
        "planetary-nebula",
        "star-formation",
        "planet-formation",
        "red-giant",
        "white-dwarf",
        "cepheid",
        "exoplanets",
        "pulsar",
        "magnetar",
        "supernova-cc",
        "supernova-ia",
        "kilonova",
        "quasar",
        "milky-way",
        "andromeda",
        "m87",
        "antennae",
        "galaxy-collision",
        "cosmic-web",
        "cmb",
    ] {
        let mut s = Site::new(slug);
        for t in [0.0, 13.0, 25.99, 26.01, 40.0] {
            let blast = (t > 26.0).then_some(((t - 26.0) * 0.5, 0.8));
            let axis = vec3(0.3, 0.9, 0.1).normalize();
            check(slug, &s.frame(&Now { t, eye: vec3(0.0, 1.0, 5.0), axis, blast, fuse: 26.0 - t }));
        }
    }
    assert!(Site::new("black-hole").is_hole());
}

#[test]
fn craft_and_tails() {
    check("voyager", &craft::voyager(Quat::IDENTITY, Vec3::X * 1e6));
    check("webb", &craft::webb(Quat::IDENTITY, Vec3::X * 1e6));
    check("tail", &body::tail(0.6, Vec3::X, Vec3::Z, 3.0));
    assert!(body::tail(9.0, Vec3::X, Vec3::Z, 3.0).dots.is_empty(), "ไกลจากดวงอาทิตย์ไม่มีหาง");
}

const LOOK: ship::Look = ship::Look {
    paint: [0.8; 3],
    dark: [0.1; 3],
    accent: [1.0, 0.5, 0.1],
    alt: [0.5; 3],
    light: [0.5, 0.8, 1.0],
    engine: [0.3, 0.6, 1.0],
    metal: 0.3,
    pattern: ship::Pattern::Plain,
};

#[test]
fn player_ship_is_whole() {
    let h = ship::hull();
    let rows = h.data.as_chunks::<8>().0;
    assert_eq!(rows.len() * 8, h.data.len());
    assert!(rows.len().is_multiple_of(3) && (6_000..110_000).contains(&rows.len()), "{} จุด", rows.len());
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for r in rows {
        assert!(r.iter().all(|v| v.is_finite()));
        let n = Vec3::from_slice(&r[3..6]).length();
        assert!((n - 1.0).abs() < 1e-3, "แนวตั้งฉากยาว {n}");
        lo = lo.min(Vec3::from_slice(r));
        hi = hi.max(Vec3::from_slice(r));
    }
    // กล้องและเงาคิดจากขนาดนี้
    assert!((hi.x + lo.x).abs() < 0.01, "ซ้ายขวาไม่เท่ากัน {lo} {hi}");
    assert!(hi.x < 20.0 && lo.z > -28.0 && hi.z < 20.0 && hi.y < 8.0 && lo.y > -6.0, "{lo} {hi}");
}

#[test]
fn exhaust_and_cockpit() {
    for power in [0.0, 0.3, 1.0] {
        let mut f = Frame::default();
        ship::exhaust(&mut f, &LOOK, power, power == 1.0, 3.3);
        check("exhaust", &f);
    }
    for tan in [vec2(1.0, 0.6), vec2(0.4, 0.9)] {
        check("cockpit", &craft::cockpit(tan, &LOOK));
    }
    for t in [0.0, 7.3, 900.0] {
        check("screens", &craft::screens(vec2(1.0, 0.6), &LOOK, t, 0.7));
    }
    assert!(craft::screens(vec2(0.4, 0.9), &LOOK, 1.0, 0.7).lines.is_empty(), "จอตั้งไม่มีแท่นข้าง");
}
