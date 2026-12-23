//! สกินยาน ได้มาทีละแบบเมื่อจบภารกิจแต่ละข้อ

use crate::progress::Progress;
use te_scenes::ship::{Look, Pattern};

pub struct Skin {
    pub name: &'static str,
    pub about: &'static str,
    pub look: Look,
}

const fn hex(c: u32) -> [f32; 3] {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

struct Colors {
    paint: u32,
    dark: u32,
    accent: u32,
    alt: u32,
    light: u32,
    engine: u32,
}

const fn skin(name: &'static str, about: &'static str, c: Colors, metal: f32, pattern: Pattern) -> Skin {
    let look = Look {
        paint: hex(c.paint),
        dark: hex(c.dark),
        accent: hex(c.accent),
        alt: hex(c.alt),
        light: hex(c.light),
        engine: hex(c.engine),
        metal,
        pattern,
    };
    Skin { name, about, look }
}

macro_rules! colors {
    ($p:literal $d:literal $a:literal $b:literal $l:literal $e:literal) => {
        Colors { paint: $p, dark: $d, accent: $a, alt: $b, light: $l, engine: $e }
    };
}

/// แบบแรกมีให้ตั้งแต่ต้น แบบที่ n ได้เมื่อจบภารกิจที่ n
pub static SKINS: [Skin; 14] = [
    skin(
        "รุ่นแรกเริ่ม",
        "สีโรงงาน ขาวเทาคาดส้ม",
        colors!(0xc9ced6 0x23262d 0xf07a22 0xc9ced6 0x8fd4ff 0x4aa8ff),
        0.25,
        Pattern::Plain,
    ),
    skin(
        "ดาวสีน้ำเงิน",
        "สีมหาสมุทรกับเมฆของโลก",
        colors!(0x1d5fae 0x141c2b 0xeef4fa 0xdfeaf4 0x9be4ff 0x58b8ff),
        0.35,
        Pattern::Nebula,
    ),
    skin(
        "ฝุ่นจันทร์",
        "เทาหินดวงจันทร์คาดฟอยล์ทองแบบยานลงจอดอะพอลโล",
        colors!(0x8b8c8f 0x2b2b2e 0xe0a83c 0x8b8c8f 0xfff0c8 0xcfe2ff),
        0.15,
        Pattern::Plain,
    ),
    skin(
        "สนิมอังคาร",
        "แดงสนิมเหล็กปนทราย",
        colors!(0xa8452a 0x2a1a17 0xf0c08a 0xd98a55 0xffc58a 0xff9a4a),
        0.2,
        Pattern::Nebula,
    ),
    skin(
        "พายุยักษ์",
        "แถบเมฆปั่นป่วนของดาวพฤหัสบดี",
        colors!(0xe3cfae 0x33241c 0xb8432a 0x9a5a36 0xffd9a0 0xffb060),
        0.1,
        Pattern::Storm,
    ),
    skin(
        "ริ้ววงแหวน",
        "สีแชมเปญกับริ้ววงแหวนดาวเสาร์",
        colors!(0xdcc698 0x2c2820 0xfff2cf 0x8c7448 0xffe9b0 0xffe0a0),
        0.55,
        Pattern::Rings,
    ),
    skin(
        "เกราะสุริยะ",
        "กระเบื้องขาวที่หัวยานไหม้จากดวงอาทิตย์",
        colors!(0xf2f0ea 0x1a1614 0xff7a1a 0x2a1408 0xffa23c 0xff8a2a),
        0.1,
        Pattern::Scorched,
    ),
    skin(
        "สุริยุปราคา",
        "ดำสนิทล้อมด้วยแสงโคโรนา",
        colors!(0x15161a 0x0b0b0e 0xe9eefc 0xdfe8ff 0xf4f7ff 0xdde8ff),
        0.5,
        Pattern::Seams,
    ),
    skin(
        "แผ่นทองคำ",
        "ทองเดียวกับแผ่นเสียงที่วอยเอเจอร์พกไป",
        colors!(0xe0a63a 0x33240e 0xfff0bd 0xe0a63a 0xffe08a 0x9ad0ff),
        1.0,
        Pattern::Plain,
    ),
    skin(
        "เนบิวลา",
        "ม่วงชมพูกับเขียวอมฟ้าของก๊าซที่ให้กำเนิดดาว",
        colors!(0xb02a78 0x1a1026 0x5ff0dc 0x1f7f9c 0x7ffbe6 0xff62c0),
        0.45,
        Pattern::Nebula,
    ),
    skin(
        "ซูเปอร์โนวา",
        "ถ่านดำที่ยังแดงอยู่ข้างใน",
        colors!(0x241a1a 0x120c0c 0xff4a1c 0xff5a1e 0xff8a3a 0xff4a20),
        0.3,
        Pattern::Seams,
    ),
    skin(
        "ขอบฟ้าเหตุการณ์",
        "ดำกว่าอวกาศ มีแสงจานมวลสารไหลวน",
        colors!(0x08080a 0x050506 0xffb347 0xffa52e 0xffc56a 0xffa030),
        0.85,
        Pattern::Seams,
    ),
    skin(
        "ทางช้างเผือก",
        "ท้องฟ้ากลางคืนทั้งผืนบนตัวยาน",
        colors!(0x0e1638 0x080b18 0xc9b6ff 0xf3dcc0 0xbfd0ff 0xa58aff),
        0.5,
        Pattern::Stars,
    ),
    skin(
        "แสงแรก",
        "เหลือบรุ้งสำหรับคนที่ไปถึงแสงเก่าแก่ที่สุด",
        colors!(0xdfe3ee 0x1c1d2a 0xffffff 0x8a7dff 0xffffff 0xc0a8ff),
        0.95,
        Pattern::Film,
    ),
];

/// มีสกินนี้แล้วหรือยัง
pub fn owned(i: usize, p: &Progress) -> bool {
    i < SKINS.len() && i <= p.mission
}

/// สกินที่ใช้ได้จริง ถ้ายังไม่ได้มาใช้แบบแรก
pub fn worn(i: usize, p: &Progress) -> usize {
    if owned(i, p) { i } else { 0 }
}
