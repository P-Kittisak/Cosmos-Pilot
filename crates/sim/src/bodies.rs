//! วัตถุในแต่ละระบบ ขนาด มวล วงโคจร และการหมุนจริง หน่วย กม. และวินาที

use crate::orbit::{Conic, ecl, equatorial, moon};
use glam::{DMat3, DQuat, DVec3, dvec3};
use te_scenes::kepler::PLANETS;

pub const AU: f64 = 149_597_870.7;
pub const LIGHT: f64 = 299_792.458;
pub const LY: f64 = 9.460_730_472_580_8e12;
pub const SUN_R: f64 = 695_700.0;
pub const SUN_GM: f64 = 1.327_124_400_18e11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// อุณหภูมิผิว (K)
    Star(f64),
    Planet,
    Craft,
    /// รัศมีของวัตถุคือรัศมีชวาร์ซชิลด์
    Hole,
    /// คาบหมุน (วินาที)
    Pulsar(f64),
    /// บินทะลุได้ เช่น เนบิวลาและกาแล็กซี
    Haze,
    /// อยู่ข้างในเสมอ
    Shell,
}

#[derive(Clone, Copy, Debug)]
enum Path {
    Still,
    Planet(usize),
    Moon,
    Conic(Conic),
    /// จุดลากรานจ์ L2 ของโลก
    Lagrange2,
}

#[derive(Clone, Copy, Debug)]
enum Spin {
    /// แกนหมุน (ไรต์แอสเซนชัน เดคลิเนชัน) มุมเริ่มต้นที่ J2000 และอัตราต่อวัน (องศา) ตาม IAU
    Pole { ra: f64, dec: f64, w: f64, rate: f64 },
    /// หันด้านเดิมเข้าหาดาวแม่
    Locked,
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub slug: &'static str,
    /// กม.
    pub radius: f64,
    /// GM (กม.³/วินาที²)
    pub gm: f64,
    pub parent: Option<usize>,
    pub kind: Kind,
    /// ระยะที่ยานถือว่าโคจรไปกับวัตถุนี้ (กม.)
    pub influence: f64,
    /// ด้านที่ยาวที่สุดเทียบกับรัศมี ใช้กันชน
    pub bulk: f64,
    /// ขอบนอกของวงแหวนเทียบกับรัศมี
    pub ring: f64,
    path: Path,
    spin: Spin,
}

pub struct System {
    pub bodies: Vec<Body>,
    /// กม. ต่อหนึ่งหน่วยของฉาก (ระบบนอกระบบสุริยะ)
    pub unit: f64,
}

const LOCKED: Spin = Spin::Locked;

fn pole(ra: f64, dec: f64, w: f64, rate: f64) -> Spin {
    Spin::Pole { ra, dec, w, rate }
}

/// หมุนรอบแกนตั้งฉากสุริยวิถีด้วยคาบเป็นชั่วโมง ใช้เมื่อไม่รู้ทิศแกนแน่ชัด
fn hours(h: f64) -> Spin {
    pole(270.0, 66.56, 0.0, 360.0 * 24.0 / h)
}

impl Body {
    pub fn new(slug: &'static str, radius: f64, gm: f64, kind: Kind) -> Self {
        Self {
            slug,
            radius,
            gm,
            parent: None,
            kind,
            influence: f64::INFINITY,
            bulk: 1.0,
            ring: 0.0,
            path: Path::Still,
            spin: hours(24.0),
        }
    }

    pub fn solid(&self) -> bool {
        !matches!(self.kind, Kind::Haze | Kind::Shell)
    }
}

impl System {
    pub fn single(body: Body, unit: f64) -> Self {
        Self { bodies: vec![body], unit }
    }

    pub fn find(&self, slug: &str) -> Option<usize> {
        self.bodies.iter().position(|b| b.slug == slug)
    }

    fn add(&mut self, mut b: Body, parent: usize, path: Path, spin: Spin) -> &mut Body {
        b.parent = Some(parent);
        b.path = path;
        b.spin = spin;
        self.bodies.push(b);
        let i = self.bodies.len() - 1;
        let reach = self.local(i, 2461397.5).length() * (b.gm / self.bodies[parent].gm).powf(0.4);
        // วัตถุเล็กวิ่งรอบดวงอาทิตย์ราว 30 กม./วินาที ต้องเกาะไปด้วยก่อนที่โหมดเร่งจะช้ากว่านั้น
        let least = if parent == 0 { 3000.0 } else { 200.0 };
        self.bodies[i].influence = reach.max(b.radius * 15.0).max(least);
        &mut self.bodies[i]
    }

    pub fn solar() -> Self {
        let mut s = Self::single(Body::new("sun", SUN_R, SUN_GM, Kind::Star(5772.0)), 1.0);
        s.bodies[0].spin = pole(286.13, 63.87, 84.176, 14.1844);
        let planets = [
            (2439.7, 22031.87, pole(281.01, 61.41, 329.5988, 6.1385108)),
            (6051.8, 324_858.59, pole(272.76, 67.16, 160.20, -1.4813688)),
            (6371.0, 398_600.44, pole(0.0, 90.0, 190.147, 360.985_623_5)),
            (3389.5, 42_828.37, pole(317.681, 52.887, 176.630, 350.891_982_26)),
            (69_911.0, 126_686_531.9, pole(268.057, 64.495, 284.95, 870.536)),
            (58_232.0, 37_931_206.2, pole(40.589, 83.537, 38.90, 810.793_902_4)),
            (25_362.0, 5_793_951.3, pole(257.311, -15.175, 203.81, -501.160_092_8)),
            (24_622.0, 6_835_099.5, pole(299.36, 43.46, 253.18, 536.312_849_2)),
        ];
        for (k, (r, gm, spin)) in planets.into_iter().enumerate() {
            let b = s.add(Body::new(PLANETS[k].0, r, gm, Kind::Planet), 0, Path::Planet(k), spin);
            b.ring = if b.slug == "saturn" { 2.35 } else { 0.0 };
            // ดาวแก๊สแป้นตรงกลาง
            b.bulk = if b.radius > 50_000.0 { 1.04 } else { 1.0 };
        }
        s.add(Body::new("moon", 1737.4, 4902.8, Kind::Planet), 3, Path::Moon, LOCKED);
        s.add(Body::new("jwst", 0.0105, 0.0, Kind::Craft), 3, Path::Lagrange2, LOCKED).influence = 40_000.0;
        // ชื่อ รัศมี GM ด้านยาวสุด และการหมุน พลูโตต้องมาก่อนคารอน
        type Row = (&'static str, f64, f64, f64, Spin);
        let small: [Row; 41] = [
            ("pluto", 1188.3, 869.3, 1.0, pole(132.993, -6.163, 302.695, 56.3625225)),
            ("charon", 606.0, 106.1, 1.0, LOCKED),
            ("phobos", 11.1, 7.087e-4, 1.25, LOCKED),
            ("deimos", 6.2, 9.615e-5, 1.25, LOCKED),
            ("io", 1821.5, 5959.9, 1.0, LOCKED),
            ("europa", 1560.8, 3202.7, 1.0, LOCKED),
            ("ganymede", 2631.2, 9887.8, 1.0, LOCKED),
            ("callisto", 2410.3, 7179.3, 1.0, LOCKED),
            ("mimas", 198.2, 2.503, 1.0, LOCKED),
            ("enceladus", 252.1, 7.21, 1.0, LOCKED),
            ("tethys", 531.1, 41.21, 1.0, LOCKED),
            ("dione", 561.4, 73.11, 1.0, LOCKED),
            ("rhea", 763.8, 153.94, 1.0, LOCKED),
            ("titan", 2574.7, 8978.1, 1.0, LOCKED),
            ("iapetus", 734.5, 120.5, 1.0, LOCKED),
            ("ariel", 578.9, 83.5, 1.0, LOCKED),
            ("umbriel", 584.7, 85.1, 1.0, LOCKED),
            ("titania", 788.9, 226.9, 1.0, LOCKED),
            ("oberon", 761.4, 205.3, 1.0, LOCKED),
            ("miranda", 235.8, 4.3, 1.0, LOCKED),
            ("triton", 1353.4, 1428.5, 1.0, LOCKED),
            ("ceres", 473.0, 62.63, 1.0, pole(291.42, 66.76, 170.65, 952.1532)),
            ("vesta", 262.7, 17.29, 1.12, pole(309.031, 42.235, 285.39, 1617.3329428)),
            ("psyche", 113.0, 1.53, 1.3, hours(4.196)),
            ("eros", 10.3, 4.463e-4, 1.8, hours(5.27)),
            ("haumea", 860.0, 267.4, 1.4, hours(3.9155)),
            ("makemake", 715.0, 207.0, 1.0, hours(22.83)),
            ("eris", 1163.0, 1108.0, 1.0, hours(378.9)),
            ("sedna", 500.0, 60.0, 1.0, hours(10.27)),
            ("bennu", 0.245, 4.89e-9, 1.1, hours(4.296)),
            ("ryugu", 0.45, 3.0e-8, 1.1, hours(7.63)),
            ("apophis", 0.17, 2.7e-9, 1.5, hours(30.6)),
            ("didymos", 0.39, 3.6e-8, 1.1, hours(2.26)),
            ("arrokoth", 13.0, 5.0e-5, 2.0, hours(15.92)),
            ("churyumov", 1.75, 6.66e-7, 1.6, hours(12.4)),
            ("halley", 4.7, 1.5e-5, 1.7, hours(52.8)),
            ("comet", 30.0, 1.0e-2, 1.2, hours(11.3)),
            ("oumuamua", 0.125, 0.0, 1.7, hours(8.1)),
            ("borisov", 0.4, 0.0, 1.2, hours(10.6)),
            ("3i-atlas", 1.3, 0.0, 1.2, hours(16.16)),
            ("voyager-1", 0.0065, 0.0, 1.0, LOCKED),
        ];
        let orbits: Vec<(&str, &str, Conic)> = include_str!("../data/orbits.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                let f: Vec<&str> = l.split(' ').collect();
                let v: Vec<f64> = f[2..].iter().map(|x| x.parse().expect("orbits.txt")).collect();
                let km = if f[1] == "sun" { AU } else { 1.0 };
                let c = Conic { e: v[0], q: v[1] * km, i: v[2], node: v[3], peri: v[4], tp: v[5], n: v[6] };
                (f[0], f[1], c)
            })
            .collect();
        for (slug, r, gm, bulk, spin) in small {
            let (_, center, conic) = orbits.iter().find(|o| o.0 == slug).expect("orbits.txt ไม่ครบ");
            let parent = s.find(center).expect("ดาวแม่ต้องมาก่อน");
            let kind = if slug == "voyager-1" { Kind::Craft } else { Kind::Planet };
            s.add(Body::new(slug, r, gm, kind), parent, Path::Conic(*conic), spin).bulk = bulk;
        }
        s
    }

    /// ดาวแคระแดงกับดาวเคราะห์ขนาดใกล้โลกเจ็ดดวง (Agol et al. 2021)
    pub fn trappist() -> Self {
        let mut s =
            Self::single(Body::new("exoplanets", 0.1192 * SUN_R, 0.0898 * SUN_GM, Kind::Star(2566.0)), 0.1192 * SUN_R);
        let rows = [
            ("trappist-1b", 0.01154, 1.510_826, 1.116, 1.374),
            ("trappist-1c", 0.01580, 2.421_937, 1.097, 1.308),
            ("trappist-1d", 0.02227, 4.049_219, 0.788, 0.388),
            ("trappist-1e", 0.02925, 6.101_013, 0.920, 0.692),
            ("trappist-1f", 0.03849, 9.207_540, 1.045, 1.039),
            ("trappist-1g", 0.04683, 12.352_446, 1.129, 1.321),
            ("trappist-1h", 0.06189, 18.772_866, 0.755, 0.326),
        ];
        for (k, (slug, a, period, r, m)) in rows.into_iter().enumerate() {
            let c = Conic { e: 0.0, q: a * AU, i: 0.1, node: 0.0, peri: 0.0, tp: k as f64 * 1.7, n: 360.0 / period };
            s.add(Body::new(slug, r * 6371.0, m * 398_600.44, Kind::Planet), 0, Path::Conic(c), LOCKED);
        }
        s
    }

    /// ตำแหน่งเทียบกับดาวแม่
    fn local(&self, i: usize, jd: f64) -> DVec3 {
        match self.bodies[i].path {
            Path::Still => DVec3::ZERO,
            Path::Planet(k) => ecl(PLANETS[k].1.position(jd)) * AU,
            Path::Moon => moon(jd),
            Path::Conic(c) => c.position(jd),
            Path::Lagrange2 => ecl(PLANETS[2].1.position(jd)).normalize() * 1_500_000.0,
        }
    }

    /// ตำแหน่งเทียบกับศูนย์กลางของระบบ
    pub fn pos(&self, i: usize, jd: f64) -> DVec3 {
        self.local(i, jd) + self.bodies[i].parent.map_or(DVec3::ZERO, |p| self.pos(p, jd))
    }

    /// ความเร็ว (กม./วินาที)
    pub fn vel(&self, i: usize, jd: f64) -> DVec3 {
        const H: f64 = 20.0 / 86400.0;
        let own = (self.local(i, jd + H) - self.local(i, jd - H)) / 40.0;
        own + self.bodies[i].parent.map_or(DVec3::ZERO, |p| self.vel(p, jd))
    }

    /// จากพิกัดของดาว (แกน y คือขั้วเหนือ แกน x คือลองจิจูด 0) เป็นพิกัดฉาก
    pub fn rotation(&self, i: usize, jd: f64) -> DQuat {
        let (up, x) = match self.bodies[i].spin {
            Spin::Pole { ra, dec, w, rate } => {
                let up = equatorial(ra, dec);
                let node = equatorial(ra + 90.0, 0.0);
                let a = (w + rate * (jd - 2451545.0)).rem_euclid(360.0).to_radians();
                (up, node * a.cos() + up.cross(node) * a.sin())
            }
            Spin::Locked => {
                let p = self.local(i, jd);
                let step = self.local(i, jd + 0.01);
                let up = p.cross(step).normalize_or(DVec3::Y);
                (up, -p.normalize_or(DVec3::X))
            }
        };
        let x = x.reject_from_normalized(up).normalize_or(up.any_orthonormal_vector());
        DQuat::from_mat3(&DMat3::from_cols(x, up, x.cross(up)))
    }

    /// ดาวแม่ที่กำลังบังดวงอาทิตย์จนวัตถุนี้มืดทั้งดวง
    pub fn shade(&self, i: usize, jd: f64) -> Option<usize> {
        let p = self.bodies[i].parent.filter(|p| *p != 0)?;
        let (sun, star) = (self.pos(p, jd), self.bodies[0].radius);
        let (o, r) = (self.local(i, jd), self.bodies[p].radius);
        let along = o.dot(sun.normalize());
        // เงามืดเป็นกรวยที่แคบลงตามระยะ
        let umbra = r - along * (star - r) / sun.length();
        let miss = o.reject_from(sun).length();
        (along > 0.0 && miss + self.bodies[i].radius < umbra).then_some(p)
    }

    /// ระยะจากผิว (กม.) ที่ใช้คุมความเร็ว ของที่บินทะลุได้มีค่าขั้นต่ำเสมอ
    pub fn clearance(&self, i: usize, offset: DVec3) -> f64 {
        let b = &self.bodies[i];
        let d = offset.length();
        match b.kind {
            Kind::Haze => (d - b.radius * 0.7).max(b.radius * 0.12),
            Kind::Shell => (b.radius - d).max(b.radius * 0.03),
            _ => d - b.radius * b.bulk,
        }
    }
}

/// ทิศที่ตั้งฉากกับสุริยวิถี ใช้เป็น "ด้านบน" ของยาน
pub const NORTH: DVec3 = dvec3(0.0, 1.0, 0.0);
