use tg_sim::missions::MISSIONS;
use tg_sim::progress::Progress;
use tg_sim::skins::{SKINS, owned, worn};

fn after(mission: usize) -> Progress {
    let mut p = Progress::default();
    p.mission = mission;
    p
}

#[test]
fn every_mission_gives_exactly_one_skin() {
    assert_eq!(SKINS.len(), MISSIONS.len() + 1);
    for done in 0..=MISSIONS.len() {
        let p = after(done);
        assert_eq!((0..SKINS.len()).filter(|i| owned(*i, &p)).count(), done + 1);
    }
}

#[test]
fn a_skin_not_earned_falls_back_to_the_first() {
    let p = after(3);
    assert_eq!([worn(3, &p), worn(4, &p), worn(999, &p)], [3, 0, 0]);
    assert!(!owned(999, &after(9999)));
}

#[test]
fn skins_are_told_apart() {
    for (i, a) in SKINS.iter().enumerate() {
        assert!(!a.name.is_empty() && !a.about.is_empty());
        assert!(SKINS[..i].iter().all(|b| a.name != b.name && a.look != b.look));
    }
}
