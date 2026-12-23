//! เนื้อหาของเว็บ อ่านจากไฟล์ใน `data/` ซึ่งฝังมากับโปรแกรม
//!
//! รูปแบบไฟล์อธิบายไว้ใน `data/README.md`

mod parse;

use std::collections::HashMap;
use std::sync::OnceLock;

pub use parse::{parse_sources, parse_topics};

/// วันที่ตรวจสอบตัวเลขที่เปลี่ยนบ่อย (จำนวนดวงจันทร์ จำนวนดาวเคราะห์นอกระบบ สถิติต่างๆ)
pub const CHECKED: &str = "23 ธันวาคม 2026";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Category {
    SolarSystem,
    Galaxies,
    Phenomena,
    Knowledge,
}

impl Category {
    pub const ALL: [Category; 4] = [Self::SolarSystem, Self::Galaxies, Self::Phenomena, Self::Knowledge];

    pub fn slug(self) -> &'static str {
        match self {
            Self::SolarSystem => "solar-system",
            Self::Galaxies => "galaxies",
            Self::Phenomena => "phenomena",
            Self::Knowledge => "knowledge",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::SolarSystem => "ระบบสุริยะ",
            Self::Galaxies => "กาแล็กซี",
            Self::Phenomena => "ปรากฏการณ์",
            Self::Knowledge => "ความรู้",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::SolarSystem => "ดวงอาทิตย์ ดาวเคราะห์ ดวงจันทร์ และวัตถุเล็กที่โคจรอยู่ด้วยกัน ผ่าดูชั้นภายในได้",
            Self::Galaxies => "กาแล็กซีแต่ละประเภท ตั้งแต่บ้านของเราไปจนถึงแสงที่เก่าที่สุดเท่าที่เคยวัดได้",
            Self::Phenomena => "สิ่งที่เกิดขึ้นบนฟ้าและทฤษฎีที่อธิบายมัน ปรับค่าแล้วดูผลได้ทันที",
            Self::Knowledge => "สาขาของดาราศาสตร์ และวิธีที่เรารู้สิ่งที่เรารู้",
        }
    }
}

/// ระดับความมั่นใจของวงการวิทยาศาสตร์ต่อเนื้อหาส่วนนั้น
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    /// สังเกตหรือวัดได้โดยตรง
    Observed,
    /// ทฤษฎีหรือแบบจำลองที่มีหลักฐานหนุนแน่น
    Supported,
    /// สมมติฐาน หรือยังถกเถียงกันอยู่
    Open,
}

impl Level {
    pub const ALL: [Level; 3] = [Self::Observed, Self::Supported, Self::Open];

    pub fn label(self) -> &'static str {
        match self {
            Self::Observed => "สังเกตยืนยันแล้ว",
            Self::Supported => "ทฤษฎีที่มีหลักฐานหนุน",
            Self::Open => "ยังไม่มีข้อสรุป",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Observed => "lv-observed",
            Self::Supported => "lv-supported",
            Self::Open => "lv-open",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Span {
    Text(String),
    Bold(String),
    /// ลำดับใน `Topic::sources` เริ่มที่ 0
    Cite(usize),
    Link {
        slug: String,
        text: String,
    },
}

pub type Rich = Vec<Span>;

#[derive(Clone, PartialEq, Debug)]
pub enum Block {
    Para(Rich),
    List(Vec<Rich>),
    Equation { formula: String, note: Rich },
}

#[derive(Clone, Debug)]
pub struct Section {
    pub level: Level,
    pub title: String,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug)]
pub struct Fact {
    pub label: String,
    pub value: Rich,
}

/// ชั้นภายในของดาว `outer` คือรัศมีขอบนอกเทียบกับรัศมีดาว (0 ถึง 1)
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub outer: f32,
    pub color: [f32; 3],
    pub note: Rich,
}

/// จุดรายละเอียดบนแบบจำลอง `anchor` คือ `ละติจูด,ลองจิจูดตะวันออก` สำหรับดาว หรือชื่อจุดในฉาก
#[derive(Clone, Debug)]
pub struct Spot {
    pub anchor: String,
    pub title: String,
    pub note: Rich,
}

#[derive(Clone, Debug)]
pub struct Topic {
    pub slug: String,
    pub th: String,
    pub en: String,
    pub aka: Vec<String>,
    pub category: Category,
    pub group: String,
    pub accent: String,
    pub scene: String,
    pub lead: Rich,
    pub facts: Vec<Fact>,
    pub layers: Vec<Layer>,
    pub spots: Vec<Spot>,
    pub sections: Vec<Section>,
    pub see: Vec<String>,
    /// key ของแหล่งอ้างอิง เรียงตามลำดับที่อ้างครั้งแรก
    pub sources: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Source {
    pub key: String,
    pub title: String,
    pub by: String,
    pub url: String,
}

pub struct Library {
    pub topics: Vec<Topic>,
    pub sources: Vec<Source>,
    by_slug: HashMap<String, usize>,
    by_key: HashMap<String, usize>,
}

const FILES: &[(Category, &str, &str)] = &[
    (Category::SolarSystem, "1-overview.txt", include_str!("../data/solar/1-overview.txt")),
    (Category::SolarSystem, "2-planets.txt", include_str!("../data/solar/2-planets.txt")),
    (Category::SolarSystem, "3-dwarfs.txt", include_str!("../data/solar/3-dwarfs.txt")),
    (Category::SolarSystem, "4-moons.txt", include_str!("../data/solar/4-moons.txt")),
    (Category::SolarSystem, "5-small.txt", include_str!("../data/solar/5-small.txt")),
    (Category::Galaxies, "galaxies.txt", include_str!("../data/galaxies.txt")),
    (Category::Phenomena, "1-sky.txt", include_str!("../data/phenomena/1-sky.txt")),
    (Category::Phenomena, "2-stars.txt", include_str!("../data/phenomena/2-stars.txt")),
    (Category::Phenomena, "3-gravity.txt", include_str!("../data/phenomena/3-gravity.txt")),
    (Category::Phenomena, "4-cosmos.txt", include_str!("../data/phenomena/4-cosmos.txt")),
    (Category::Knowledge, "knowledge.txt", include_str!("../data/knowledge.txt")),
];

impl Library {
    pub fn load() -> Result<Self, String> {
        let sources = parse_sources(include_str!("../data/sources.txt")).map_err(|e| format!("sources.txt: {e}"))?;
        let mut topics = Vec::new();
        for (category, name, text) in FILES {
            topics.extend(parse_topics(*category, text).map_err(|e| format!("{name}: {e}"))?);
        }
        Self::assemble(topics, sources)
    }

    /// รวมเนื้อหากับแหล่งอ้างอิง และตรวจว่าทุกอย่างที่อ้างถึงกันมีอยู่จริง
    pub fn assemble(topics: Vec<Topic>, sources: Vec<Source>) -> Result<Self, String> {
        let mut by_key = HashMap::new();
        for (i, s) in sources.iter().enumerate() {
            if by_key.insert(s.key.clone(), i).is_some() {
                return Err(format!("แหล่งอ้างอิงซ้ำ: {}", s.key));
            }
        }
        let mut by_slug = HashMap::new();
        for (i, t) in topics.iter().enumerate() {
            if by_slug.insert(t.slug.clone(), i).is_some() {
                return Err(format!("หัวข้อซ้ำ: {}", t.slug));
            }
        }
        let mut lib = Self { topics, sources, by_slug, by_key };
        lib.name_links();
        for t in &lib.topics {
            for key in &t.sources {
                if !lib.by_key.contains_key(key) {
                    return Err(format!("{}: ไม่มีแหล่งอ้างอิง [{key}]", t.slug));
                }
            }
            for slug in t.see.iter().map(String::as_str).chain(t.links()) {
                if !lib.by_slug.contains_key(slug) {
                    return Err(format!("{}: ลิงก์ไปหัวข้อที่ไม่มี [[{slug}]]", t.slug));
                }
            }
        }
        Ok(lib)
    }

    /// `[[slug]]` ที่ไม่ได้ระบุข้อความใช้ชื่อไทยของหัวข้อนั้น
    fn name_links(&mut self) {
        let names: HashMap<String, String> = self.topics.iter().map(|t| (t.slug.clone(), t.th.clone())).collect();
        for t in &mut self.topics {
            for rich in t.riches_mut() {
                for span in rich {
                    if let Span::Link { slug, text } = span
                        && text.is_empty()
                    {
                        *text = names.get(slug).cloned().unwrap_or_default();
                    }
                }
            }
        }
    }

    pub fn topic(&self, slug: &str) -> Option<&Topic> {
        self.by_slug.get(slug).map(|&i| &self.topics[i])
    }

    pub fn source(&self, key: &str) -> Option<&Source> {
        self.by_key.get(key).map(|&i| &self.sources[i])
    }

    pub fn in_category(&self, category: Category) -> impl Iterator<Item = &Topic> {
        self.topics.iter().filter(move |t| t.category == category)
    }

    /// หัวข้อในหมวด แบ่งตามกลุ่มและคงลำดับในไฟล์
    pub fn groups(&self, category: Category) -> Vec<(&str, Vec<&Topic>)> {
        let mut out: Vec<(&str, Vec<&Topic>)> = Vec::new();
        for t in self.in_category(category) {
            match out.iter_mut().find(|(g, _)| *g == t.group) {
                Some((_, list)) => list.push(t),
                None => out.push((&t.group, vec![t])),
            }
        }
        out
    }

    /// ค้นหาด้วยชื่อไทย อังกฤษ ชื่ออื่น หรือคำในบทนำ เรียงตามความตรง
    pub fn search(&self, query: &str) -> Vec<&Topic> {
        let q = squash(query);
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(u8, usize)> = Vec::new();
        for (i, t) in self.topics.iter().enumerate() {
            let names: Vec<String> =
                [&t.th, &t.en, &t.slug].into_iter().chain(t.aka.iter()).map(|s| squash(s)).collect();
            let score = if names.contains(&q) {
                0
            } else if names.iter().any(|n| n.starts_with(&q)) {
                1
            } else if names.iter().any(|n| n.contains(&q)) {
                2
            } else if squash(&t.group).contains(&q) || squash(&plain(&t.lead)).contains(&q) {
                3
            } else if t.sections.iter().any(|s| squash(&s.title).contains(&q))
                || t.spots.iter().any(|s| squash(&s.title).contains(&q))
            {
                4
            } else {
                continue;
            };
            hits.push((score, i));
        }
        hits.sort();
        hits.into_iter().map(|(_, i)| &self.topics[i]).collect()
    }
}

impl Topic {
    fn riches(&self) -> impl Iterator<Item = &Rich> {
        let blocks = self.sections.iter().flat_map(|s| &s.blocks).flat_map(|b| match b {
            Block::Para(r) | Block::Equation { note: r, .. } => vec![r],
            Block::List(items) => items.iter().collect(),
        });
        std::iter::once(&self.lead)
            .chain(self.facts.iter().map(|f| &f.value))
            .chain(self.layers.iter().map(|l| &l.note))
            .chain(self.spots.iter().map(|s| &s.note))
            .chain(blocks)
    }

    fn riches_mut(&mut self) -> impl Iterator<Item = &mut Rich> {
        let blocks = self.sections.iter_mut().flat_map(|s| &mut s.blocks).flat_map(|b| match b {
            Block::Para(r) | Block::Equation { note: r, .. } => vec![r],
            Block::List(items) => items.iter_mut().collect(),
        });
        std::iter::once(&mut self.lead)
            .chain(self.facts.iter_mut().map(|f| &mut f.value))
            .chain(self.layers.iter_mut().map(|l| &mut l.note))
            .chain(self.spots.iter_mut().map(|s| &mut s.note))
            .chain(blocks)
    }

    fn links(&self) -> impl Iterator<Item = &str> {
        self.riches().flatten().filter_map(|s| match s {
            Span::Link { slug, .. } => Some(slug.as_str()),
            _ => None,
        })
    }

    /// จำนวนครั้งที่อ้างแหล่งในเนื้อหา
    pub fn citations(&self) -> usize {
        self.riches().flatten().filter(|s| matches!(s, Span::Cite(_))).count()
    }
}

/// ข้อความล้วน ไม่มีเลขอ้างอิง
pub fn plain(rich: &[Span]) -> String {
    rich.iter()
        .map(|s| match s {
            Span::Text(t) | Span::Bold(t) => t.as_str(),
            Span::Link { text, .. } => text.as_str(),
            Span::Cite(_) => "",
        })
        .collect()
}

fn squash(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '/' | '’' | '\'' | '.'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// เนื้อหาทั้งหมดของเว็บ
///
/// # Panics
/// ถ้าไฟล์เนื้อหาผิดรูปแบบ ซึ่งเทสต์ตรวจไว้ก่อน build แล้ว
pub fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| Library::load().unwrap_or_else(|e| panic!("เนื้อหาผิดรูปแบบ: {e}")))
}
