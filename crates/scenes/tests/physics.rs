#![allow(clippy::excessive_precision)] // ค่าตามเอกสารต้นทางครบทุกหลัก

use te_scenes::kepler::{PLANETS, calendar, eccentric_anomaly, thai_date};
use te_scenes::*;

/// ค่าจาก JPL Horizons (จุดศูนย์กลางดวงอาทิตย์ ระนาบสุริยวิถี J2000) วันจูเลียน 2461397.5
const HORIZONS: [(&str, [f64; 3]); 8] = [
    ("mercury", [-1.311777994729290e-1, -4.469531920807736e-1, -2.449581223905957e-2]),
    ("venus", [-4.304813730044634e-1, 5.743007241814436e-1, 3.273119268257161e-2]),
    ("earth", [-1.334229741251585e-2, 9.835933996422238e-1, -6.149598245429447e-5]),
    ("mars", [-9.278785681137868e-1, 1.352351367270584, 5.109140605569210e-2]),
    ("jupiter", [-3.945141613550788, 3.587752631455202, 7.336393699700011e-2]),
    ("saturn", [9.135475127558971, 2.218007613031893, -4.022766172182199e-1]),
    ("uranus", [8.636661695764237, 1.740065982036997e1, -4.735834901994227e-2]),
    ("neptune", [2.982222976549060e1, 1.641676699052071, -7.210569593057082e-1]),
];

#[test]
fn planet_positions_match_jpl_horizons() {
    for ((name, el), (expected, xyz)) in PLANETS.iter().zip(&HORIZONS) {
        assert_eq!(name, expected);
        let truth = glam::DVec3::from_array(*xyz);
        let off = el.position(2461397.5).angle_between(truth).to_degrees();
        let radius = el.position(2461397.5).length() / truth.length() - 1.0;
        assert!(off < 0.35, "{name} คลาดทิศ {off}°");
        assert!(radius.abs() < 0.012, "{name} คลาดระยะ {radius}");
    }
}

#[test]
fn kepler_equation_is_solved_even_for_comets() {
    for e in [0.0, 0.2, 0.9671, 0.995] {
        for i in 0..200 {
            let m = f64::from(i) * 0.0631 - 6.0;
            let x = eccentric_anomaly(m, e);
            let back = (x - e * x.sin() - m).rem_euclid(std::f64::consts::TAU);
            assert!(back < 1e-6 || back > std::f64::consts::TAU - 1e-6, "e={e} m={m} เหลือ {back}");
        }
    }
}

#[test]
fn calendar_dates() {
    assert_eq!(calendar(2451545.0), (2000, 1, 1));
    assert_eq!(calendar(2461397.5), (2026, 12, 23));
    assert_eq!(thai_date(2461397.5), "23 ธ.ค. ค.ศ. 2026");
}

#[test]
fn numbers_are_readable() {
    assert_eq!(num(1234567.0, 0), "1,234,567");
    assert_eq!(num(-0.5, 2), "−0.50");
    assert_eq!(num(-0.001, 1), "0.0");
    assert_eq!(num(999.0, 0), "999");
    assert_eq!(sci(1.5e9), "1.5×10⁹");
    assert_eq!(sci(2.5e-6), "2.5×10⁻⁶");
    assert_eq!(sci(12000.0), "12,000");
}
