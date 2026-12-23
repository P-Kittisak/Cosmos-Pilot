//! จุดหมายทั้งหมดของเกม และหัวข้อความรู้ที่ปลดล็อกเมื่อสแกน

use crate::bodies::{AU, Body, Kind, LY, SUN_GM, SUN_R, System};

pub const SOLAR: &str = "solar";
/// รัศมีชวาร์ซชิลด์ต่อหนึ่งเท่ามวลดวงอาทิตย์ (กม.)
pub const RS: f64 = 2.953_25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Planets,
    Moons,
    Small,
    Craft,
    Events,
    Stars,
    Extreme,
    Galaxies,
    Universe,
}

impl Group {
    pub const ALL: [Self; 9] = [
        Self::Planets,
        Self::Moons,
        Self::Small,
        Self::Craft,
        Self::Events,
        Self::Stars,
        Self::Extreme,
        Self::Galaxies,
        Self::Universe,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Planets => "ดวงอาทิตย์และดาวเคราะห์",
            Self::Moons => "ดวงจันทร์",
            Self::Small => "วัตถุเล็กและผู้มาเยือน",
            Self::Craft => "ยานของมนุษย์",
            Self::Events => "เหตุการณ์ตามวันจริง",
            Self::Stars => "ดาวฤกษ์และเนบิวลา",
            Self::Extreme => "การระเบิดและแรงโน้มถ่วงสุดขั้ว",
            Self::Galaxies => "กาแล็กซี",
            Self::Universe => "ขอบเอกภพ",
        }
    }
}

/// ข้ามเวลาไปยังเหตุการณ์จริงในระบบสุริยะ
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub jd: f64,
    /// วัตถุที่มองจากใกล้ๆ
    pub near: &'static str,
    /// ระยะจากวัตถุนั้น (กม.) และมุมเบนจากทิศดวงอาทิตย์ (องศา)
    pub dist: f64,
    pub angle: f64,
    pub look: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub slug: &'static str,
    /// ชื่อที่แสดง ว่างคือใช้ชื่อหัวข้อ
    pub name: &'static str,
    pub group: Group,
    /// ระบบที่วัตถุนี้อยู่
    pub system: &'static str,
    pub moment: Option<Moment>,
    /// ปีแสงจากโลก 0 คืออยู่ในระบบสุริยะ
    pub ly: f64,
    /// ระยะจอดเทียบกับรัศมีวัตถุ
    pub stop: f64,
    /// หัวข้อที่ปลดล็อก นอกจากหัวข้อชื่อเดียวกัน
    pub also: &'static [&'static str],
    /// จุดที่จำลองหรือสมมติ
    pub note: &'static str,
}

const NONE: Place = Place {
    slug: "",
    name: "",
    group: Group::Planets,
    system: SOLAR,
    moment: None,
    ly: 0.0,
    stop: 3.6,
    also: &[],
    note: "",
};

const fn planet(slug: &'static str, stop: f64, also: &'static [&'static str]) -> Place {
    Place { slug, stop, also, ..NONE }
}
const fn lune(slug: &'static str, also: &'static [&'static str]) -> Place {
    Place { slug, group: Group::Moons, also, ..NONE }
}
const fn small(slug: &'static str, also: &'static [&'static str]) -> Place {
    Place { slug, group: Group::Small, stop: 5.0, also, ..NONE }
}
const fn site(
    slug: &'static str,
    name: &'static str,
    group: Group,
    ly: f64,
    stop: f64,
    also: &'static [&'static str],
    note: &'static str,
) -> Place {
    Place { slug, name, group, system: slug, moment: None, ly, stop, also, note }
}
const fn galaxy(slug: &'static str, ly: f64, stop: f64, also: &'static [&'static str]) -> Place {
    site(slug, "", Group::Galaxies, ly, stop, also, GALAXY)
}

const GALAXY: &str = "ดาวแต่ละดวงเป็นจุดจำลองตามรูปร่างที่สังเกตได้ ไม่ใช่ตำแหน่งดาวจริง";
const HAZE: &str = "เนบิวลาจริงจางมาก ตาเปล่าจะเห็นเป็นสีเทาจางๆ ภาพนี้เร่งแสงและสีแบบภาพถ่ายจากกล้อง";
const DRAMA: &str = "เป็นเหตุการณ์จำลอง และย่อเวลาจากหลายวันเหลือไม่กี่วินาที";

pub static PLACES: &[Place] = &[
    planet("sun", 12.0, &["solar-activity", "stellar-fusion", "hr-diagram", "light-spectrum"]),
    planet("mercury", 3.6, &["kepler-laws"]),
    planet("venus", 3.6, &["phases"]),
    planet("earth", 3.4, &["solar-system", "seasons", "magnetosphere", "celestial-sphere"]),
    planet("mars", 3.6, &["retrograde"]),
    planet("jupiter", 7.4, &["compare-planets"]),
    planet("saturn", 5.6, &["roche-limit"]),
    planet("uranus", 4.4, &[]),
    planet("neptune", 4.4, &["planet-nine"]),
    lune("moon", &["tides", "tidal-locking", "giant-impact", "precession"]),
    lune("phobos", &[]),
    lune("deimos", &[]),
    lune("io", &["resonance"]),
    lune("europa", &[]),
    lune("ganymede", &[]),
    lune("callisto", &[]),
    lune("mimas", &[]),
    lune("enceladus", &[]),
    lune("tethys", &[]),
    lune("dione", &[]),
    lune("rhea", &[]),
    lune("titan", &[]),
    lune("iapetus", &[]),
    lune("miranda", &[]),
    lune("ariel", &[]),
    lune("umbriel", &[]),
    lune("titania", &[]),
    lune("oberon", &[]),
    lune("triton", &[]),
    lune("charon", &[]),
    small("pluto", &["dwarf-planets", "kuiper-belt"]),
    small("ceres", &["asteroid-belt"]),
    small("haumea", &[]),
    small("makemake", &[]),
    small("eris", &[]),
    small("sedna", &["oort-cloud"]),
    small("vesta", &[]),
    small("psyche", &[]),
    small("bennu", &[]),
    small("ryugu", &[]),
    small("eros", &[]),
    small("apophis", &[]),
    small("didymos", &[]),
    small("arrokoth", &[]),
    small("churyumov", &[]),
    Place { name: "ดาวหางเฮล-บอปป์", ..small("comet", &["meteor-shower"]) },
    small("halley", &[]),
    small("oumuamua", &[]),
    small("borisov", &[]),
    small("3i-atlas", &[]),
    Place {
        slug: "voyager-1",
        name: "ยานวอยเอเจอร์ 1",
        group: Group::Craft,
        stop: 6.0,
        also: &["exploration", "heliosphere", "history"],
        note: "ตำแหน่งจริงจาก JPL ตัวยานเป็นแบบจำลองอย่างย่อ",
        ..NONE
    },
    Place {
        slug: "jwst",
        name: "กล้องเจมส์ เวบบ์ (จุด L2)",
        group: Group::Craft,
        stop: 6.0,
        also: &["telescopes", "lagrange", "spectroscopy", "branches"],
        note: "ของจริงโคจรเป็นวงรอบจุด L2 ในเกมวางไว้ตรงจุด L2 ตัวกล้องเป็นแบบจำลองอย่างย่อ",
        ..NONE
    },
    Place {
        slug: "solar-eclipse",
        name: "สุริยุปราคาเต็มดวง 2 ส.ค. 2027",
        group: Group::Events,
        moment: Some(Moment { jd: 2461619.9, near: "earth", dist: 23_000.0, angle: 24.0, look: "earth" }),
        note: "ตำแหน่งเงาคำนวณจากวงโคจรจริง คลาดเคลื่อนได้ไม่กี่ร้อยกิโลเมตร",
        ..NONE
    },
    Place {
        slug: "lunar-eclipse",
        name: "จันทรุปราคาเต็มดวง 31 ธ.ค. 2028",
        group: Group::Events,
        moment: Some(Moment { jd: 2462137.19, near: "moon", dist: 6_600.0, angle: 22.0, look: "moon" }),
        note: "เวลาเข้าเงาคำนวณจากวงโคจรจริง ความเข้มของสีแดงเป็นค่าประมาณ",
        ..NONE
    },
    Place {
        slug: "halley-2061",
        name: "ดาวหางฮัลเลย์กลับมา 28 ก.ค. 2061",
        group: Group::Events,
        moment: Some(Moment { jd: 2474033.0, near: "halley", dist: 2_600_000.0, angle: 75.0, look: "halley" }),
        also: &["halley", "meteor-shower"],
        note: "วงโคจรจาก JPL รูปร่างของหางเป็นแบบจำลอง",
        ..NONE
    },
    site(
        "exoplanets",
        "ระบบดาว TRAPPIST-1",
        Group::Stars,
        40.7,
        9.0,
        &[],
        "ขนาดและวงโคจรเป็นค่าที่วัดได้ พื้นผิวดาวเคราะห์ยังไม่มีใครเคยเห็น จึงเป็นภาพสมมติ",
    ),
    Place {
        slug: "trappist-1e",
        name: "TRAPPIST-1e ดาวเคราะห์ในเขตเอื้ออาศัย",
        group: Group::Stars,
        system: "exoplanets",
        ly: 40.7,
        also: &["habitable-zone"],
        note: "ยังไม่รู้ว่ามีบรรยากาศหรือน้ำหรือไม่ พื้นผิวที่เห็นเป็นภาพสมมติ",
        ..NONE
    },
    site("planet-formation", "จานก่อกำเนิดดาวเคราะห์ HL Tauri", Group::Stars, 450.0, 2.6, &[], HAZE),
    site("star-formation", "เนบิวลานายพราน", Group::Stars, 1_344.0, 2.3, &[], HAZE),
    site("red-giant", "ดาวยักษ์อัลดีบารัน", Group::Stars, 65.0, 5.0, &[], "ผิวดาวเป็นภาพจำลอง ขนาดและอุณหภูมิเป็นค่าที่วัดได้"),
    site(
        "cepheid",
        "ดาวเดลตาเซเฟอัส",
        Group::Stars,
        887.0,
        9.0,
        &["distance-ladder"],
        "ดาวเต้นรอบละ 5.37 วัน เกมเร่งให้เหลือ 11 วินาที",
    ),
    site("planetary-nebula", "เนบิวลาเฮลิกซ์", Group::Stars, 650.0, 2.5, &[], HAZE),
    site("white-dwarf", "ดาวแวนมาเนน", Group::Stars, 14.0, 8.5, &[], "ผิวดาวเป็นภาพจำลอง ขนาดและอุณหภูมิเป็นค่าที่วัดได้"),
    site(
        "pulsar",
        "PSR B1919+21 พัลซาร์ดวงแรก",
        Group::Extreme,
        1_000.0,
        14.0,
        &[],
        "คาบ 1.337 วินาทีเป็นของจริง ลำคลื่นวิทยุจริงมองไม่เห็น และยานจริงเข้าใกล้ขนาดนี้ไม่ได้",
    ),
    site(
        "magnetar",
        "SGR 1806-20 แมกนีทาร์",
        Group::Extreme,
        30_000.0,
        14.0,
        &[],
        "เส้นสนามแม่เหล็กจริงมองไม่เห็น และยานจริงเข้าใกล้ขนาดนี้ไม่ได้",
    ),
    site("supernova-cc", "ดาวยักษ์ก่อนระเบิด (จำลอง)", Group::Extreme, 0.0, 4.6, &["elements"], DRAMA),
    site("supernova-ia", "ดาวแคระขาวดูดมวล (จำลอง)", Group::Extreme, 0.0, 6.0, &["dark-energy", "expansion"], DRAMA),
    site(
        "kilonova",
        "ดาวนิวตรอนชนกัน (GW170817)",
        Group::Extreme,
        130.0e6,
        11.0,
        &["gravitational-waves", "multi-messenger"],
        DRAMA,
    ),
    site(
        "black-hole",
        "หลุมดำคนยิงธนู A*",
        Group::Extreme,
        26_700.0,
        14.0,
        &[
            "time-dilation",
            "gravity-relativity",
            "spaghettification",
            "hawking-radiation",
            "gravitational-lensing",
            "wormhole",
        ],
        "ทางเดินแสงคำนวณตามสัมพัทธภาพทั่วไป จานก๊าซเร่งให้สว่างกว่าจริง และเครื่องยนต์ที่ต้านแรงดึงไว้ได้เป็นเรื่องสมมติ",
    ),
    site(
        "quasar",
        "ควอซาร์ 3C 273",
        Group::Extreme,
        2.4e9,
        26.0,
        &[],
        "ทางเดินแสงคำนวณตามสัมพัทธภาพทั่วไป รายละเอียดของจานและลำพุ่งเป็นภาพจำลอง",
    ),
    Place {
        name: "ทางช้างเผือกจากด้านนอก", ..galaxy("milky-way", 60_000.0, 2.3, &["galaxy-types", "dark-matter"])
    },
    galaxy("lmc", 162_000.0, 2.4, &[]),
    galaxy("andromeda", 2.5e6, 2.4, &["local-group"]),
    galaxy("triangulum", 3.0e6, 2.4, &[]),
    galaxy("cigar", 12.0e6, 2.6, &[]),
    galaxy("centaurus-a", 12.0e6, 2.8, &[]),
    galaxy("pinwheel", 25.0e6, 2.4, &[]),
    galaxy("sombrero", 28.0e6, 2.4, &[]),
    galaxy("whirlpool", 31.0e6, 2.6, &[]),
    galaxy("spindle", 44.0e6, 2.4, &[]),
    galaxy("m87", 54.0e6, 2.6, &[]),
    galaxy("df2", 65.0e6, 2.4, &[]),
    galaxy("antennae", 65.0e6, 2.6, &[]),
    galaxy("ngc-1300", 70.0e6, 2.4, &[]),
    galaxy("cartwheel", 500.0e6, 2.6, &[]),
    galaxy("hoag", 600.0e6, 2.6, &[]),
    galaxy("ic-1101", 1.0e9, 2.4, &[]),
    galaxy("malin-1", 1.2e9, 2.4, &[]),
    galaxy("mom-z14", 13.5e9, 2.6, &[]),
    Place {
        name: "กาแล็กซีชนกัน (จำลอง)",
        note: "จำลองด้วยแรงโน้มถ่วงระหว่างกาแล็กซี และย่อเวลาหลายร้อยล้านปีเหลือครึ่งนาที",
        ..galaxy("galaxy-collision", 0.0, 2.8, &[])
    },
    site(
        "cosmic-web",
        "ใยเอกภพ",
        Group::Universe,
        0.0,
        2.0,
        &["laniakea", "scale-of-universe"],
        "สร้างจากจุดจำลองตามรูปแบบที่การสำรวจกาแล็กซีพบ ไม่ใช่แผนที่จริง",
    ),
    site(
        "cmb",
        "แสงแรกของเอกภพ",
        Group::Universe,
        13.8e9,
        0.15,
        &["big-bang", "inflation", "fate-of-universe"],
        "เป็นแสงที่มาจากทุกทิศ ไม่ใช่กำแพงที่บินไปถึงได้ ลายที่เห็นเป็นแบบจำลองและเร่งสีให้ต่างกันมากกว่าจริงราวแสนเท่า",
    ),
];

pub fn place(slug: &str) -> Option<&'static Place> {
    PLACES.iter().find(|p| p.slug == slug)
}

/// หัวข้อทั้งหมดที่ได้จากการสแกนสถานที่นี้
pub fn unlocks(p: &'static Place) -> impl Iterator<Item = &'static str> {
    std::iter::once(p.slug).chain(p.also.iter().copied())
}

/// สถานที่ที่ปลดล็อกหัวข้อนี้
pub fn source_of(topic: &str) -> Option<&'static Place> {
    PLACES.iter().find(|p| p.slug == topic).or_else(|| PLACES.iter().find(|p| p.also.contains(&topic)))
}

/// สร้างระบบของสถานที่ `unit` คือขนาดจริงของหนึ่งหน่วยในฉาก
pub fn system(slug: &str) -> Option<System> {
    let one =
        |slug: &'static str, r: f64, gm: f64, kind: Kind, unit: f64| System::single(Body::new(slug, r, gm, kind), unit);
    // กาแล็กซีในฉากมีรัศมี 2.4 หน่วย
    let gal = |slug: &'static str, r_ly: f64| one(slug, r_ly * LY, 0.0, Kind::Haze, r_ly * LY / 2.4);
    let hole = |slug: &'static str, suns: f64| one(slug, RS * suns, SUN_GM * suns, Kind::Hole, RS * suns);
    Some(match slug {
        SOLAR => System::solar(),
        "exoplanets" => System::trappist(),
        "planet-formation" => one("planet-formation", 100.0 * AU, 0.0, Kind::Haze, 100.0 * AU),
        "star-formation" => one("star-formation", 12.0 * LY, 0.0, Kind::Haze, 12.0 * LY),
        "planetary-nebula" => one("planetary-nebula", 1.43 * LY, 0.0, Kind::Haze, 1.43 * LY),
        "red-giant" => one("red-giant", 45.0 * SUN_R, 1.16 * SUN_GM, Kind::Star(3900.0), 45.0 * SUN_R),
        "cepheid" => one("cepheid", 44.0 * SUN_R, 4.8 * SUN_GM, Kind::Star(5960.0), 44.0 * SUN_R),
        "white-dwarf" => one("white-dwarf", 7_860.0, 0.67 * SUN_GM, Kind::Star(6130.0), 7_860.0),
        "pulsar" => one("pulsar", 10.0, 1.4 * SUN_GM, Kind::Pulsar(1.3373), 10.0),
        "magnetar" => one("magnetar", 10.0, 1.4 * SUN_GM, Kind::Pulsar(7.55), 10.0),
        "supernova-cc" => one("supernova-cc", 700.0 * SUN_R, 18.0 * SUN_GM, Kind::Star(3500.0), 700.0 * SUN_R),
        "supernova-ia" => one("supernova-ia", 60.0 * SUN_R, 2.0 * SUN_GM, Kind::Star(3600.0), 60.0 * SUN_R),
        "kilonova" => one("kilonova", 40.0, 2.7 * SUN_GM, Kind::Pulsar(0.0), 40.0),
        "black-hole" => hole("black-hole", 4.3e6),
        "quasar" => hole("quasar", 8.9e8),
        "milky-way" => gal("milky-way", 50_000.0),
        "andromeda" => gal("andromeda", 76_000.0),
        "triangulum" => gal("triangulum", 30_000.0),
        "lmc" => gal("lmc", 16_000.0),
        "whirlpool" => gal("whirlpool", 38_000.0),
        "pinwheel" => gal("pinwheel", 85_000.0),
        "ngc-1300" => gal("ngc-1300", 55_000.0),
        "sombrero" => gal("sombrero", 25_000.0),
        "spindle" => gal("spindle", 32_000.0),
        "m87" => gal("m87", 60_000.0),
        "ic-1101" => gal("ic-1101", 300_000.0),
        "cigar" => gal("cigar", 19_000.0),
        "centaurus-a" => gal("centaurus-a", 30_000.0),
        "cartwheel" => gal("cartwheel", 72_000.0),
        "hoag" => gal("hoag", 60_000.0),
        "df2" => gal("df2", 11_000.0),
        "malin-1" => gal("malin-1", 325_000.0),
        "mom-z14" => gal("mom-z14", 240.0),
        "antennae" => gal("antennae", 60_000.0),
        "galaxy-collision" => gal("galaxy-collision", 100_000.0),
        "cosmic-web" => gal("cosmic-web", 250.0e6),
        "cmb" => one("cmb", 46.0e9 * LY, 0.0, Kind::Shell, 46.0e9 * LY),
        _ => return None,
    })
}
