use te_content::*;

const TOPIC: &str = "
@ mars
th: ดาวอังคาร
en: Mars
aka: ดาวเคราะห์แดง, Red Planet
group: ดาวเคราะห์
accent: #d2693c
scene: body:mars
lead: ดาวเคราะห์ **ลำดับที่ 4** [b] ใกล้ [[moon|ดวงจันทร์]]
fact: รัศมี | 3,389.5 กม. [a]
layer: แกน | 0.5 | #ff8800 | ของเหลว [a]
spot: 18.65,226.2 | โอลิมปัส | ภูเขาไฟ [b]
see: moon
# ok น้ำ
ย่อหน้าแรก [a, b]
- หนึ่ง
- สอง
= F = ma | แรง
# hy สิ่งมีชีวิต
ยังไม่พบ
@ moon
th: ดวงจันทร์
en: Moon
scene: body:moon
lead: บริวารของโลก
";

fn sources() -> Vec<Source> {
    parse_sources("a | เอ | NASA 2024 | https://a.example\nb | บี | ESA | https://b.example").unwrap()
}

#[test]
fn reads_every_part_of_a_topic() {
    let lib = Library::assemble(parse_topics(Category::SolarSystem, TOPIC).unwrap(), sources()).unwrap();
    let t = lib.topic("mars").unwrap();
    assert_eq!((t.th.as_str(), t.en.as_str(), t.group.as_str()), ("ดาวอังคาร", "Mars", "ดาวเคราะห์"));
    assert_eq!(t.sources, ["b", "a"], "เรียงตามลำดับที่อ้างครั้งแรก");
    assert_eq!(plain(&t.lead), "ดาวเคราะห์ ลำดับที่ 4  ใกล้ ดวงจันทร์");
    assert_eq!(t.layers[0].color, [1.0, 136.0 / 255.0, 0.0]);
    assert_eq!(t.spots[0].anchor, "18.65,226.2");
    assert_eq!(t.sections[0].level, Level::Observed);
    assert_eq!(t.sections[1].level, Level::Open);
    let b = &t.sections[0].blocks;
    assert!(matches!(&b[0], Block::Para(r) if r[1..] == [Span::Cite(1), Span::Cite(0)]));
    assert!(matches!(&b[1], Block::List(items) if items.len() == 2));
    assert!(matches!(&b[2], Block::Equation { formula, .. } if formula == "F = ma"));
}

#[test]
fn reports_the_line_that_is_wrong() {
    let err = |s: &str| parse_topics(Category::SolarSystem, s).unwrap_err();
    assert!(err("@ a\nth: ก\nxx: ข").contains("บรรทัด 3"));
    assert!(err("th: ก").contains("บรรทัด 1"));
    assert!(err("@ a\nth: ก\nen: A\nscene: s\nlead: [ไม่ปิด").contains("บรรทัด 5"));
    assert!(err("@ a\nth: ก").contains("ไม่มี en"));
    assert!(parse_sources("a | b | c | http://x").unwrap_err().contains("https"));
}

#[test]
fn rejects_references_to_things_that_do_not_exist() {
    let bad = |from: &str, to: &str| {
        let topics = parse_topics(Category::SolarSystem, &TOPIC.replace(from, to)).unwrap();
        Library::assemble(topics, sources()).err().unwrap()
    };
    assert!(bad("แรก [a, b]", "แรก [zzz]").contains("zzz"));
    assert!(bad("see: moon", "see: vulcan").contains("vulcan"));
    assert!(bad("[[moon|", "[[vulcan|").contains("vulcan"));
    assert!(bad("@ moon", "@ mars").contains("ซ้ำ"));
}
