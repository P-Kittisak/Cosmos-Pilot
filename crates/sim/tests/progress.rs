use te_content::library;
use tg_sim::missions::{Goal, MISSIONS};
use tg_sim::places::{PLACES, place, source_of, system, unlocks};
use tg_sim::progress::Progress;

#[test]
fn every_article_can_be_unlocked_and_nothing_else() {
    let lib = library();
    for t in &lib.topics {
        assert!(source_of(&t.slug).is_some(), "ไม่มีที่ไหนปลดล็อก {}", t.slug);
    }
    for p in PLACES {
        for s in unlocks(p) {
            let extra = p.slug == s && !p.name.is_empty();
            assert!(lib.topic(s).is_some() || extra, "{}: ไม่มีหัวข้อ {s}", p.slug);
        }
    }
}

#[test]
fn every_place_exists_in_its_system() {
    for (i, p) in PLACES.iter().enumerate() {
        let sys = system(p.system).unwrap_or_else(|| panic!("ไม่มีระบบ {}", p.system));
        assert!(p.moment.is_some() || sys.find(p.slug).is_some(), "{}", p.slug);
        assert!(!PLACES[..i].iter().any(|q| q.slug == p.slug), "ซ้ำ {}", p.slug);
        assert!(p.ly == 0.0 || !p.note.is_empty(), "{} ต้องบอกว่าอะไรจำลอง", p.slug);
    }
}

#[test]
fn missions_point_at_real_places() {
    for m in MISSIONS {
        for s in m.steps {
            if let Goal::Scan(p) | Goal::Near(p, _) = s.goal {
                assert!(place(p).is_some(), "{}: {p}", m.title);
            }
        }
    }
}

#[test]
fn save_round_trips() {
    let mut p = Progress::default();
    assert!(p.find("earth") && !p.find("earth"));
    p.find("black-hole");
    (p.mission, p.step, p.at, p.seconds) = (3, 1, "black-hole".into(), 421.0);
    assert_eq!(Progress::load(&p.save()), p);
    assert!(p.topics().contains("time-dilation"));
}

#[test]
fn broken_saves_do_not_break_the_game() {
    for bad in
        ["", "v1", "v0;1;2;earth;3;moon", "v1;x;y;zz;NaN;??", "v1;999;999;earth;-5;moon,ไม่มี", "{\"a\":1}", ";;;;;"]
    {
        let p = Progress::load(bad);
        assert!(p.mission <= MISSIONS.len() && p.seconds >= 0.0, "{bad}");
        let w = tg_sim::world::World::resume(2461398.0, p);
        assert!(w.ship.pos.is_finite());
    }
}
