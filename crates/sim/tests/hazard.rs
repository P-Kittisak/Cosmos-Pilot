use glam::DVec3;
use tg_sim::bodies::AU;
use tg_sim::hazard::{Alarm, jupiter_dose};
use tg_sim::ship::Controls;
use tg_sim::world::{Event, World};

const NOW: f64 = 2461398.0;

fn wait(w: &mut World, secs: f64) {
    for _ in 0..(secs * 30.0) as usize {
        w.step(1.0 / 30.0, &Controls::default());
    }
}

fn at_sun(d: f64) -> World {
    let mut w = World::new(NOW);
    w.ship.frame = 0;
    w.ship.pos = DVec3::new(0.3, 0.9, 0.3).normalize() * d;
    w
}

#[test]
fn heat_follows_distance_from_the_sun() {
    let mut w = at_sun(AU);
    wait(&mut w, 20.0);
    assert!((270.0..290.0).contains(&w.status.temp_k), "{} K ที่ 1 au", w.status.temp_k);
    let mut w = at_sun(0.05 * AU);
    wait(&mut w, 20.0);
    assert_eq!(w.status.hull, 100.0, "{} K ที่ 0.05 au", w.status.temp_k);
    let mut w = at_sun(3.0 * 695_700.0);
    wait(&mut w, 4.0);
    assert!(w.status.hull < 100.0 && w.status.alarm == Alarm::Heat);
}

#[test]
fn radiation_matches_the_moons_of_jupiter() {
    assert!((jupiter_dose(5.9) - 36.0).abs() < 0.1);
    assert!((jupiter_dose(9.4) - 5.4).abs() < 0.1);
    assert!((jupiter_dose(15.0) - 0.08).abs() < 0.01);
    assert_eq!(jupiter_dose(80.0), 0.0);
    assert!(jupiter_dose(1.5).is_finite());
}

fn at_hole(x: f64) -> World {
    let mut w = World::new(NOW);
    w.go("black-hole").unwrap();
    wait(&mut w, 7.0);
    w.take_events();
    w.ship.pos = w.ship.pos.normalize() * x * w.sys.bodies[0].radius;
    w
}

#[test]
fn clocks_slow_near_the_black_hole() {
    let mut w = at_hole(2.0);
    w.step(1e-4, &Controls::default());
    assert!((w.status.clock_rate - 0.5f64.sqrt()).abs() < 0.01, "{}", w.status.clock_rate);
}

#[test]
fn three_radii_can_escape_but_two_cannot() {
    for (x, escapes) in [(3.0, true), (1.9, false)] {
        let mut w = at_hole(x);
        w.ship.face(w.ship.pos);
        w.set_cruise(true);
        w.ship.throttle = 1.0;
        let mut lost = false;
        for _ in 0..30 * 15 {
            w.step(1.0 / 30.0, &Controls::default());
            lost |= w.take_events().iter().any(|e| matches!(e, Event::Lost(_)));
        }
        assert_eq!(!lost, escapes, "เริ่มที่ {x} rs");
        wait(&mut w, 5.0);
        assert!(!w.dead());
        if lost {
            assert_eq!(w.at, "black-hole");
            assert!(w.status.hull > 99.0 && w.ship.pos.length() > 10.0 * w.sys.bodies[0].radius);
        }
    }
}

#[test]
fn losing_the_ship_while_charging_a_warp_leaves_it_controllable() {
    let mut w = at_sun(1.2 * 695_700.0);
    w.status.hull = 5.0;
    w.go("andromeda").unwrap();
    let mut lost = false;
    for _ in 0..30 * 8 {
        w.step(1.0 / 30.0, &Controls::default());
        lost |= w.take_events().iter().any(|e| matches!(e, Event::Lost(_)));
    }
    assert!(lost && !w.dead() && w.warp.is_none());
    assert_eq!(w.at, "solar");
    w.go("andromeda").unwrap();
    wait(&mut w, 7.0);
    assert_eq!(w.at, "andromeda");
}

#[test]
fn a_supernova_catches_those_who_stay_and_spares_those_who_run() {
    for run in [false, true] {
        let mut w = World::new(NOW);
        w.go("supernova-cc").unwrap();
        wait(&mut w, 6.5);
        w.take_events();
        let mut lost = false;
        for i in 0..30 * 48 {
            if run && i == 30 * 28 {
                w.ship.face(w.ship.pos);
                w.set_cruise(true);
                w.ship.throttle = 1.0;
            }
            w.step(1.0 / 30.0, &Controls::default());
            lost |= w.take_events().iter().any(|e| matches!(e, Event::Lost(_)));
        }
        assert_eq!(lost, !run);
    }
}
