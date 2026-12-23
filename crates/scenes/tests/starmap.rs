//! ตรวจว่าไฟล์ดาวฉากหลังตรงกับท้องฟ้าจริง

use te_scenes::starmap::{Star, decode, direction, to_equatorial};

fn stars() -> Vec<Star> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/stars.bin");
    decode(&std::fs::read(path).expect("อ่าน stars.bin"))
}

/// ดาวสว่างที่สุดภายใน 0.1° จากพิกัด (องศา)
fn near(all: &[Star], ra: f32, dec: f32) -> Star {
    let d = direction(ra, dec);
    *all.iter().find(|s| s.dir.dot(d) > 0.1f32.to_radians().cos()).expect("ไม่พบดาวที่พิกัดนี้")
}

#[test]
fn famous_stars_are_where_they_should_be() {
    let all = stars();
    assert!(all.len() > 80_000, "{}", all.len());
    assert!(all.windows(2).all(|w| w[0].mag <= w[1].mag), "ต้องเรียงจากสว่างไปจาง");
    // ชื่อ, RA, Dec, โชติมาตร จาก SIMBAD
    for (name, ra, dec, mag) in [
        ("ซีริอุส", 101.287, -16.716, -1.46),
        ("เวกา", 279.235, 38.784, 0.03),
        ("บีเทลจุส", 88.793, 7.407, 0.42),
        ("ไรเจล", 78.634, -8.202, 0.13),
        ("ดาวเหนือ", 37.954, 89.264, 1.98),
    ] {
        let s = near(&all, ra, dec);
        assert!((s.mag - mag).abs() < 0.15, "{name}: {}", s.mag);
    }
    assert!((all[0].mag + 1.44).abs() < 0.1, "ดาวสว่างที่สุดต้องเป็นซีริอุส");
    let (red, blue) = (near(&all, 88.793, 7.407).color, near(&all, 78.634, -8.202).color);
    assert!(red[0] > red[2] + 0.2 && blue[2] >= blue[0], "สีบีเทลจุส {red:?} ไรเจล {blue:?}");
}

#[test]
fn sky_lines_up_with_the_ecliptic() {
    // ขั้วสุริยวิถีเหนืออยู่ที่ RA 270° Dec 66.56° และต้องชี้ขึ้นในฉาก
    assert!(direction(270.0, 66.561).dot(glam::Vec3::Y) > 0.99999);
    // จุดครีษมายัน (RA 90°, Dec +23.44°) อยู่บนระนาบสุริยวิถี ลองจิจูด 90°
    let d = direction(90.0, 23.439);
    assert!(d.y.abs() < 1e-3 && d.z < -0.999, "{d}");
    let back = to_equatorial() * direction(40.0, -30.0);
    assert!((back.z - (-0.5)).abs() < 1e-4 && (back.y.atan2(back.x).to_degrees() - 40.0).abs() < 1e-2);
}
