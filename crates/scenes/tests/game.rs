//! ภาพของทุกสถานที่ในเกมต้องมีของให้เห็นและไม่มีค่าเสีย

use glam::{Quat, Vec3, vec2, vec3};
use te_scenes::frame::Frame;
use te_scenes::site::{Now, Site};
use te_scenes::{body, craft};

fn check(name: &str, f: &Frame) {
    assert!(f.is_finite(), "{name} มีค่าเสีย");
    let n = f.spheres.len() + f.dots.len() + f.tris.len() + f.clouds.len() + f.fogs.len();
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
    check("ship", &craft::ship());
    check("cockpit", &craft::cockpit(vec2(1.0, 0.6)));
    check("voyager", &craft::voyager(Quat::IDENTITY, Vec3::X * 1e6));
    check("webb", &craft::webb(Quat::IDENTITY, Vec3::X * 1e6));
    check("tail", &body::tail(0.6, Vec3::X, Vec3::Z, 3.0));
    assert!(body::tail(9.0, Vec3::X, Vec3::Z, 3.0).dots.is_empty(), "ไกลจากดวงอาทิตย์ไม่มีหาง");
}
