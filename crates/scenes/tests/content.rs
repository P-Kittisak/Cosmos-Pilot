//! ตรวจเนื้อหาทั้งหมดกับฉากจริง: จุดรายละเอียดต้องมีอยู่ และฉากต้องไม่ให้ค่าที่วาดไม่ได้

use std::collections::BTreeSet;
use te_content::{Category, Library};
use te_scenes::*;

fn library() -> Library {
    Library::load().unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn every_topic_is_complete() {
    let lib = library();
    let mut bad = Vec::new();
    for t in &lib.topics {
        if t.sources.len() < 2 {
            bad.push(format!("{}: แหล่งอ้างอิง {} แหล่ง", t.slug, t.sources.len()));
        }
        if t.spots.len() < 2 {
            bad.push(format!("{}: จุดรายละเอียด {} จุด", t.slug, t.spots.len()));
        }
        if t.sections.is_empty() || t.sections.iter().any(|s| s.blocks.is_empty()) {
            bad.push(format!("{}: มีหัวข้อย่อยว่าง", t.slug));
        }
        if t.see.is_empty() || t.group.is_empty() {
            bad.push(format!("{}: ไม่มี see หรือ group", t.slug));
        }
        let mut last = 0.0;
        for l in &t.layers {
            if l.outer <= last || l.outer > 1.0 {
                bad.push(format!("{}: ชั้น {} รัศมี {} ไม่เรียงจากในไปนอก", t.slug, l.name, l.outer));
            }
            last = l.outer;
        }
        if !t.layers.is_empty() && last != 1.0 {
            bad.push(format!("{}: ชั้นนอกสุดต้องเป็น 1", t.slug));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    for c in Category::ALL {
        assert!(lib.in_category(c).count() >= 10, "{} มีหัวข้อน้อยเกินไป", c.title());
    }
}

#[test]
fn every_source_is_used() {
    let lib = library();
    let used: BTreeSet<&str> = lib.topics.iter().flat_map(|t| &t.sources).map(String::as_str).collect();
    let idle: Vec<_> = lib.sources.iter().filter(|s| !used.contains(s.key.as_str())).map(|s| &s.key).collect();
    assert!(idle.is_empty(), "ไม่มีหัวข้อใดใช้: {idle:?}");
}

/// ค่าต่ำสุด ค่าเริ่มต้น และค่าสูงสุดของทุกปุ่ม ทีละปุ่ม และพร้อมกันทั้งหมด
fn settings(params: &[Param]) -> Vec<Vec<f32>> {
    let base: Vec<f32> = params.iter().map(|p| p.default).collect();
    let mut out =
        vec![base.clone(), params.iter().map(|p| p.range().0).collect(), params.iter().map(|p| p.range().1).collect()];
    for (i, p) in params.iter().enumerate() {
        let steps: Vec<f32> = match p.control {
            Control::Choice(o) => (0..o.len()).map(|k| k as f32).collect(),
            _ => vec![p.range().0, p.range().1],
        };
        for v in steps {
            let mut s = base.clone();
            s[i] = v;
            out.push(s);
        }
    }
    out
}

#[test]
fn every_scene_draws_and_has_its_spots() {
    const NOW: f64 = 2461397.5;
    let lib = library();
    let mut bad = Vec::new();
    for t in &lib.topics {
        let Some(mut scene) = build(t) else {
            bad.push(format!("{}: ไม่มีฉาก {}", t.slug, t.scene));
            continue;
        };
        let mut found = BTreeSet::new();
        for p in settings(&scene.params) {
            for time in [0.0, 0.016, 3.7, 41.0, 900.0] {
                let f = scene.frame(&Ctx { t: time, now: NOW, p: &p, eye: glam::vec3(3.0, 2.0, 6.0) });
                if !f.is_finite() {
                    bad.push(format!("{}: ค่าไม่จำกัดที่ t={time} p={p:?}", t.slug));
                }
                for (k, v) in &f.readouts {
                    if v.contains("NaN") || v.contains("inf") || v.is_empty() {
                        bad.push(format!("{}: {k} = {v:?} ที่ p={p:?}", t.slug));
                    }
                }
                for l in f.labels.iter().filter_map(|l| l.link.as_deref()) {
                    if lib.topic(l).is_none() {
                        bad.push(format!("{}: ป้ายลิงก์ไป {l} ที่ไม่มี", t.slug));
                    }
                }
                found.extend(f.anchors.into_iter().map(|a| a.name));
            }
        }
        for s in &t.spots {
            if !found.contains(&s.anchor) {
                bad.push(format!("{}: ไม่มีจุด {} ในฉาก มีแต่ {found:?}", t.slug, s.anchor));
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn search_finds_topics_by_any_name() {
    let lib = library();
    for (query, slug) in [
        ("ดาวเสาร์", "saturn"),
        ("saturn", "saturn"),
        ("M31", "andromeda"),
        ("m 31", "andromeda"),
        ("หลุมดำ", "black-hole"),
        ("JWST", "telescopes"),
        ("aurora", "magnetosphere"),
        ("oumuamua", "oumuamua"),
        ("จันทร์", "moon"),
    ] {
        assert_eq!(lib.search(query).first().map(|t| t.slug.as_str()), Some(slug), "{query}");
    }
    assert!(lib.search("   ").is_empty());
    assert!(lib.search("ไม่มีคำนี้แน่ๆ zzz").is_empty());
}
