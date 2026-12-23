use tg_sim::places::{PLACES, SOLAR, place};
use tg_sim::ship::Controls;
use tg_sim::world::{Event, World};

const NOW: f64 = 2461398.0;

/// บินจนถึง คืนเวลาที่ใช้
fn fly(w: &mut World, slug: &str, limit: f64) -> f64 {
    w.go(slug).unwrap();
    w.take_events();
    let mut t = 0.0;
    while t < limit {
        w.step(1.0 / 30.0, &Controls::default());
        t += 1.0 / 30.0;
        for e in w.take_events() {
            match e {
                Event::Arrived(s) => {
                    assert_eq!(s, slug);
                    return t;
                }
                Event::Lost(why) => panic!("ไป {slug}: {why}"),
                _ => {}
            }
        }
    }
    panic!("ไป {slug} ไม่ถึงใน {limit} วินาที ห่าง {:?}", w.target.map(|i| w.offset(i).length()));
}

#[test]
fn earth_to_saturn_takes_about_a_minute() {
    let mut w = World::new(NOW);
    let t = fly(&mut w, "saturn", 100.0);
    assert!((40.0..80.0).contains(&t), "{t} วินาที");
    let i = w.target.unwrap();
    assert!(w.ship.off(-w.offset(i)) < 0.05);
    assert!(w.offset(i).length() < 58_232.0 * 6.5);
}

#[test]
fn every_place_can_be_reached_and_scanned() {
    let mut w = World::new(NOW);
    for p in PLACES {
        let t = fly(&mut w, p.slug, 150.0);
        assert!(t < 125.0, "{} ใช้ {t} วินาที", p.slug);
        w.start_scan().unwrap_or_else(|e| panic!("{}: {e}", p.slug));
        for _ in 0..90 {
            w.step(1.0 / 30.0, &Controls::default());
        }
        assert!(w.progress.has(p.slug), "สแกน {} ไม่ได้", p.slug);
        assert!(w.status.hull > 60.0, "{} ตัวถังเหลือ {}", p.slug, w.status.hull);
    }
}

#[test]
fn autopilot_goes_around_the_sun() {
    let mut w = World::new(NOW);
    // ดาวพุธอยู่คนละฝั่งดวงอาทิตย์: วางยานตรงข้ามพอดี
    let m = w.sys.find("mercury").unwrap();
    w.ship.frame = 0;
    w.ship.pos = -w.sys.pos(m, NOW);
    w.go("mercury").unwrap();
    let mut t = 0.0;
    while w.pilot.is_some() && t < 120.0 {
        w.step(1.0 / 30.0, &Controls::default());
        t += 1.0 / 30.0;
        assert!(w.offset(0).length() > 695_700.0 * 5.0, "ผ่านใกล้ดวงอาทิตย์เกินไป");
        assert!(!w.dead());
    }
    assert!(w.pilot.is_none());
}

#[test]
fn choosing_again_while_charging_ends_at_the_last_choice() {
    let mut w = World::new(NOW);
    w.go("andromeda").unwrap();
    for _ in 0..30 {
        w.step(1.0 / 30.0, &Controls::default());
    }
    w.go("black-hole").unwrap();
    let mut arrived = vec![];
    for i in 0..30 * 12 {
        w.step(1.0 / 30.0, &Controls::default());
        if i == 90 {
            assert!(w.go("andromeda").is_err(), "อยู่ในอุโมงค์แล้วต้องเปลี่ยนไม่ได้");
        }
        arrived.extend(w.take_events().into_iter().filter(|e| matches!(e, Event::Arrived(_))));
    }
    assert_eq!(arrived, [Event::Arrived("black-hole")]);
    assert!(w.warp.is_none());
    w.step(0.1, &Controls { yaw: 1.0, ..Controls::default() });
    assert!(w.ship.spin.length() > 0.0, "ต้องบังคับได้หลังวาร์ป");
}

#[test]
fn eclipse_changes_the_date_and_home_brings_it_back() {
    let mut w = World::new(NOW);
    fly(&mut w, "solar-eclipse", 20.0);
    assert!((w.jd - place("solar-eclipse").unwrap().moment.unwrap().jd).abs() < 0.01);
    fly(&mut w, "pulsar", 20.0);
    fly(&mut w, "earth", 20.0);
    assert_eq!(w.at, SOLAR);
    assert!((w.jd - NOW).abs() < 0.01);
}

#[test]
fn steering_by_hand_takes_over_from_autopilot() {
    let mut w = World::new(NOW);
    w.go("mars").unwrap();
    for _ in 0..200 {
        w.step(1.0 / 30.0, &Controls::default());
    }
    w.step(0.1, &Controls { yaw: 1.0, ..Controls::default() });
    assert!(w.pilot.is_none());
}

#[test]
fn going_to_a_target_beside_the_ship_only_turns_towards_it() {
    let mut w = World::new(NOW);
    let from = w.ship.pos;
    w.ship.face(from);
    w.engage().unwrap();
    let mut t = 0.0;
    while w.pilot.is_some() && t < 10.0 {
        w.step(0.02, &Controls::default());
        t += 0.02;
    }
    assert!(t < 8.0, "ใช้เวลา {t:.1} วินาที");
    assert!((w.ship.pos - from).length() < 1.0);
    w.start_scan().unwrap();
}
