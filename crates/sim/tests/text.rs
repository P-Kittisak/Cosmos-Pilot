use tg_sim::bodies::{AU, LIGHT, LY};
use tg_sim::places::PLACES;
use tg_sim::text::*;
use tg_sim::world::World;

#[test]
fn numbers_read_naturally() {
    assert_eq!(commas(1_234_567.0), "1,234,567");
    assert_eq!(commas(999.6), "1,000");
    assert_eq!(distance(0.045), "45 ม.");
    assert_eq!(distance(15_290.0), "15,290 กม.");
    assert_eq!(distance(9.54 * AU), "9.54 au");
    assert_eq!(distance(2.5e6 * LY), "2.50 ล้านปีแสง");
    assert_eq!(speed(0.25), "250 ม./วินาที");
    assert_eq!(speed(30.0), "30.0 กม./วินาที");
    assert_eq!(speed(12.0 * LIGHT), "12.0 เท่าของแสง");
    assert_eq!(clock(2451545.0), "12:00");
}

#[test]
fn arrival_estimate_is_close() {
    let mut w = World::new(2461397.5);
    w.go("saturn").unwrap();
    let guess = w.eta().unwrap();
    let mut t = 0.0;
    while w.pilot.is_some() && t < 200.0 {
        w.step(0.05, &Default::default());
        t += 0.05;
    }
    assert!((guess - t).abs() < t * 0.4, "คาดว่า {guess:.0} จริง {t:.0} วินาที");
    assert!(w.eta().is_none());
    assert!(PLACES.len() > 80);
}
