//! ตำแหน่งดาวต้องตรงกับท้องฟ้าจริง

use glam::DVec3;
use te_content::{library, plain};
use tg_sim::bodies::{AU, System};

const SOLAR_ECLIPSE: f64 = 2461619.9215; // 2027-08-02 10:07 UT
const LUNAR_ECLIPSE: f64 = 2462137.2028; // 2028-12-31 16:52 UT
const NOW: f64 = 2461398.0;

fn at(s: &System, slug: &str, jd: f64) -> DVec3 {
    s.pos(s.find(slug).unwrap_or_else(|| panic!("ไม่มี {slug}")), jd)
}

#[test]
fn every_body_topic_exists() {
    let s = System::solar();
    for t in &library().topics {
        if t.scene.starts_with("body:") || t.scene.starts_with("comet:") {
            assert!(s.find(&t.slug).is_some(), "ไม่มีดาวของหัวข้อ {}", t.slug);
        }
    }
}

#[test]
fn earth_and_moon_distances() {
    let s = System::solar();
    for k in 0..400 {
        let jd = NOW + f64::from(k) * 0.93;
        let au = at(&s, "earth", jd).length() / AU;
        assert!((0.983..1.017).contains(&au), "โลก {au} au");
        let moon = at(&s, "moon", jd).distance(at(&s, "earth", jd));
        assert!((356_000.0..407_000.0).contains(&moon), "ดวงจันทร์ {moon} กม.");
    }
}

#[test]
fn total_solar_eclipse_2027() {
    let s = System::solar();
    let (e, m) = (at(&s, "earth", SOLAR_ECLIPSE), at(&s, "moon", SOLAR_ECLIPSE));
    let axis = m.normalize();
    let along = (e - m).dot(axis);
    let miss = (e - m - axis * along).length();
    assert!(along > 0.0 && miss < 2500.0, "แกนเงาห่างศูนย์กลางโลก {miss} กม.");
}

#[test]
fn total_lunar_eclipse_2028() {
    let s = System::solar();
    let (e, m) = (at(&s, "earth", LUNAR_ECLIPSE), at(&s, "moon", LUNAR_ECLIPSE));
    let axis = e.normalize();
    let along = (m - e).dot(axis);
    let miss = (m - e - axis * along).length();
    // เงามืดของโลกที่ระยะดวงจันทร์มีรัศมีราว 4,600 กม.
    assert!(along > 0.0 && miss + 1737.0 < 4700.0, "ดวงจันทร์ห่างแกนเงา {miss} กม.");
}

#[test]
fn greenwich_faces_the_sun_at_noon() {
    let s = System::solar();
    let i = s.find("earth").unwrap();
    // JD จำนวนเต็มคือเที่ยงวัน UT
    let to_sun = s.rotation(i, NOW).inverse() * -s.pos(i, NOW).normalize();
    let lon = (-to_sun.z).atan2(to_sun.x).to_degrees();
    assert!(lon.abs() < 5.0, "ดวงอาทิตย์อยู่ที่ลองจิจูด {lon}");
    // ปลายธันวาคมดวงอาทิตย์ตรงหัวใกล้ทรอปิกออฟแคปริคอร์น
    let lat = to_sun.y.asin().to_degrees();
    assert!((-23.6..-23.2).contains(&lat), "ละติจูด {lat}");
}

#[test]
fn locked_moons_face_their_planet() {
    let s = System::solar();
    for slug in ["moon", "io", "titan", "triton", "charon"] {
        let i = s.find(slug).unwrap();
        let p = s.bodies[i].parent.unwrap();
        let d = (s.pos(p, NOW) - s.pos(i, NOW)).normalize();
        assert!((s.rotation(i, NOW) * DVec3::X).dot(d) > 0.999, "{slug}");
    }
}

#[test]
fn radii_match_the_articles() {
    let s = System::solar();
    let mut checked = 0;
    for t in &library().topics {
        let (Some(i), Some(f)) = (s.find(&t.slug), t.facts.iter().find(|f| f.label.starts_with("รัศมี")))
        else {
            continue;
        };
        let text = plain(&f.value).replace(',', "");
        let km: f64 = text.split_whitespace().find_map(|w| w.parse().ok()).unwrap();
        assert!((s.bodies[i].radius / km - 1.0).abs() < 0.03, "{}: {} กับ {km}", t.slug, s.bodies[i].radius);
        checked += 1;
    }
    assert!(checked > 25, "ตรวจได้แค่ {checked}");
}

#[test]
fn voyager_is_beyond_the_heliopause() {
    let s = System::solar();
    let au = at(&s, "voyager-1", NOW).length() / AU;
    assert!((168.0..175.0).contains(&au), "{au}");
}

#[test]
fn planets_darken_their_moons_only_during_an_eclipse() {
    let s = System::solar();
    let i = |n| s.find(n).unwrap();
    assert_eq!(s.shade(i("moon"), LUNAR_ECLIPSE), Some(i("earth")));
    assert_eq!(s.shade(i("moon"), SOLAR_ECLIPSE), None);
    assert_eq!(s.shade(i("mars"), LUNAR_ECLIPSE), None);
    // โฟบอสเข้าเงาดาวอังคารเกือบทุกรอบ แต่ไม่ถึงหนึ่งในห้าของเวลา
    let dark = (0..1000).filter(|k| s.shade(i("phobos"), SOLAR_ECLIPSE + *k as f64 * 0.01).is_some()).count();
    assert!((20..200).contains(&dark), "{dark}");
}
