use crate::{Block, Category, Fact, Layer, Level, Rich, Section, Source, Span, Spot, Topic};

/// อ่าน `key | ชื่อเรื่อง | ผู้เขียนหรือหน่วยงาน ปี | https://...` บรรทัดละแหล่ง
pub fn parse_sources(text: &str) -> Result<Vec<Source>, String> {
    let mut out = Vec::new();
    for (n, line) in lines(text) {
        let f = fields(line);
        let [key, title, by, url] = f[..] else {
            return Err(format!("บรรทัด {n}: ต้องมี 4 ช่อง คั่นด้วย |"));
        };
        if !url.starts_with("https://") {
            return Err(format!("บรรทัด {n}: ลิงก์ต้องขึ้นต้นด้วย https://"));
        }
        out.push(Source { key: key.into(), title: title.into(), by: by.into(), url: url.into() });
    }
    Ok(out)
}

/// อ่านไฟล์หัวข้อ แต่ละหัวข้อเริ่มด้วย `@ slug`
pub fn parse_topics(category: Category, text: &str) -> Result<Vec<Topic>, String> {
    let mut out: Vec<Topic> = Vec::new();
    for (n, line) in lines(text) {
        let fail = |msg: &str| format!("บรรทัด {n}: {msg}");
        if let Some(slug) = line.strip_prefix("@ ") {
            out.push(empty(category, slug.trim()));
            continue;
        }
        let t = out.last_mut().ok_or_else(|| fail("ต้องเริ่มหัวข้อด้วย @ slug"))?;
        if let Some(rest) = line.strip_prefix("# ") {
            let (tag, title) = rest.split_once(' ').ok_or_else(|| fail("หัวข้อย่อยต้องมีระดับและชื่อ"))?;
            let level = match tag {
                "ok" => Level::Observed,
                "th" => Level::Supported,
                "hy" => Level::Open,
                _ => return Err(fail("ระดับต้องเป็น ok, th หรือ hy")),
            };
            t.sections.push(Section { level, title: title.trim().into(), blocks: Vec::new() });
        } else if let Some(section) = t.sections.last_mut() {
            if let Some(item) = line.strip_prefix("- ") {
                let item = rich(item, &mut t.sources).map_err(|e| fail(&e))?;
                match section.blocks.last_mut() {
                    Some(Block::List(items)) => items.push(item),
                    _ => section.blocks.push(Block::List(vec![item])),
                }
            } else if let Some(eq) = line.strip_prefix("= ") {
                let (formula, note) = eq.split_once(" | ").unwrap_or((eq, ""));
                let note = rich(note, &mut t.sources).map_err(|e| fail(&e))?;
                section.blocks.push(Block::Equation { formula: formula.trim().into(), note });
            } else {
                section.blocks.push(Block::Para(rich(line, &mut t.sources).map_err(|e| fail(&e))?));
            }
        } else {
            let (key, value) = line.split_once(':').ok_or_else(|| fail("ต้องเป็น ชื่อช่อง: ค่า"))?;
            header(t, key.trim(), value.trim()).map_err(|e| fail(&e))?;
        }
    }
    for t in &out {
        for (name, empty) in [
            ("th", t.th.is_empty()),
            ("en", t.en.is_empty()),
            ("scene", t.scene.is_empty()),
            ("lead", t.lead.is_empty()),
        ] {
            if empty {
                return Err(format!("{}: ไม่มี {name}", t.slug));
            }
        }
    }
    Ok(out)
}

fn header(t: &mut Topic, key: &str, value: &str) -> Result<(), String> {
    let list = |v: &str| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>();
    match key {
        "th" => t.th = value.into(),
        "en" => t.en = value.into(),
        "aka" => t.aka = list(value),
        "group" => t.group = value.into(),
        "accent" => {
            color(value)?;
            t.accent = value.into();
        }
        "scene" => t.scene = value.into(),
        "see" => t.see = list(value),
        "src" => {
            for k in list(value) {
                cite(&k, &mut t.sources);
            }
        }
        "lead" => t.lead = rich(value, &mut t.sources)?,
        "fact" => {
            let (label, v) = value.split_once(" | ").ok_or("fact ต้องเป็น ชื่อ | ค่า")?;
            t.facts.push(Fact { label: label.trim().into(), value: rich(v.trim(), &mut t.sources)? });
        }
        "layer" => {
            let f = fields(value);
            let [name, outer, c, note] = f[..] else { return Err("layer ต้องมี 4 ช่อง".into()) };
            let outer: f32 = outer.parse().map_err(|_| "รัศมีของ layer ต้องเป็นตัวเลข")?;
            t.layers.push(Layer { name: name.into(), outer, color: color(c)?, note: rich(note, &mut t.sources)? });
        }
        "spot" => {
            let f = fields(value);
            let [anchor, title, note] = f[..] else { return Err("spot ต้องมี 3 ช่อง".into()) };
            t.spots.push(Spot { anchor: anchor.into(), title: title.into(), note: rich(note, &mut t.sources)? });
        }
        _ => return Err(format!("ไม่รู้จักช่อง {key}")),
    }
    Ok(())
}

fn empty(category: Category, slug: &str) -> Topic {
    Topic {
        slug: slug.into(),
        th: String::new(),
        en: String::new(),
        aka: Vec::new(),
        category,
        group: String::new(),
        accent: "#ffb454".into(),
        scene: String::new(),
        lead: Vec::new(),
        facts: Vec::new(),
        layers: Vec::new(),
        spots: Vec::new(),
        sections: Vec::new(),
        see: Vec::new(),
        sources: Vec::new(),
    }
}

/// บรรทัดที่มีเนื้อหา พร้อมเลขบรรทัด ข้ามบรรทัดว่างและ `//`
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty() && !l.starts_with("//"))
}

fn fields(line: &str) -> Vec<&str> {
    line.split(" | ").map(str::trim).collect()
}

pub(crate) fn color(hex: &str) -> Result<[f32; 3], String> {
    let v = hex.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
    let v = v.ok_or_else(|| format!("สีไม่ถูกต้อง: {hex}"))?;
    Ok([16, 8, 0].map(|s| ((v >> s) & 255) as f32 / 255.0))
}

fn cite(key: &str, sources: &mut Vec<String>) -> usize {
    sources.iter().position(|k| k == key).unwrap_or_else(|| {
        sources.push(key.into());
        sources.len() - 1
    })
}

/// `**หนา**`, `[แหล่งอ้างอิง]`, `[[หัวข้อ]]` หรือ `[[หัวข้อ|ข้อความ]]`
fn rich(text: &str, sources: &mut Vec<String>) -> Result<Rich, String> {
    let mut out: Rich = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let at = rest.find("**").into_iter().chain(rest.find('[')).min();
        let Some(at) = at else {
            out.push(Span::Text(rest.into()));
            break;
        };
        if at > 0 {
            out.push(Span::Text(rest[..at].into()));
            rest = &rest[at..];
        }
        let (open, close) = if rest.starts_with("**") {
            ("**", "**")
        } else if rest.starts_with("[[") {
            ("[[", "]]")
        } else {
            ("[", "]")
        };
        let body = &rest[open.len()..];
        let end = body.find(close).ok_or_else(|| format!("ไม่มี {close} ปิด"))?;
        let inner = &body[..end];
        match open {
            "**" => out.push(Span::Bold(inner.into())),
            "[[" => {
                let (slug, text) = inner.split_once('|').unwrap_or((inner, ""));
                out.push(Span::Link { slug: slug.into(), text: text.into() });
            }
            _ => {
                for key in inner.split(',') {
                    out.push(Span::Cite(cite(key.trim(), sources)));
                }
            }
        }
        rest = &body[end + close.len()..];
    }
    Ok(out)
}
