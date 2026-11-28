//! RR-B8 (PLAN-railroute.md B8): the berth log, `World::berths`.
//!
//! The berthing chart reads this record and so do these tests. A stay runs
//! from the tick a train comes to rest at its platform's Starter to the tick
//! it takes the departure route. The interlocking will not clear a route into
//! an occupied platform line, so two stays on one platform must not overlap.

mod common;

use cabin_sim::traffic::{Mode, NDLS_TRAFFIC, Profile};
use cabin_sim::yard::Yard;
use cabin_sim::{Berthing, World};
use common::invariant::Checker;
use common::signaller::Signaller;

/// One shift worked by the signaller for its whole length; the log is read
/// every tick as well as at the end, so a stay is seen standing and then
/// closed.
fn play(m: Mode, seed: u64) -> (World, usize) {
    let mut w = World::shift(Yard::parse(cabin_sim::NDLS).unwrap(), Profile::parse(NDLS_TRAFFIC).unwrap(), m, seed);
    let mut ck = Checker::new(&w);
    let mut sg = Signaller::new(&w);
    let mut open_seen = 0;
    while w.score.over.is_none() {
        let ports: Vec<usize> = w.offers.iter().filter(|(_, q)| !q.is_empty()).map(|(&p, _)| p).collect();
        for p in ports {
            sg.accept(&mut w, p);
        }
        w.step_ticks(1);
        ck.check(&w);
        sg.step(&mut w);
        open_seen = open_seen.max(w.berths.iter().filter(|b| b.to.is_none()).count());
    }
    (w, open_seen)
}

/// Intervals on one platform, [from, to) with an open one ending at `now`.
fn overlaps(b: &[Berthing], now: u64) -> Vec<(Berthing, Berthing)> {
    let end = |x: &Berthing| x.to.unwrap_or(now);
    let mut bad = Vec::new();
    for (i, x) in b.iter().enumerate() {
        for y in &b[i + 1..] {
            if x.platform == y.platform && x.from < end(y) && y.from < end(x) {
                bad.push((*x, *y));
            }
        }
    }
    bad
}

#[test]
fn berth_intervals_never_overlap_on_one_platform_over_a_peak_shift() {
    let mut stays = 0;
    for seed in 1..=3 {
        let (w, open_seen) = play(Mode::Peak, seed);
        assert!(!w.berths.is_empty(), "peak {seed}: nothing was berthed");
        assert!(open_seen > 0, "peak {seed}: no stay was ever seen standing");
        let bad = overlaps(&w.berths, w.tick);
        assert!(bad.is_empty(), "peak {seed}: two stays overlap on one platform: {:?}", bad.first());
        for b in &w.berths {
            assert!(b.to.is_none_or(|t| t > b.from), "peak {seed}: a stay ends before it begins: {b:?}");
            assert!(b.dwell_until >= b.from, "peak {seed}: a dwell ends before its stay begins: {b:?}");
        }
        // A train still on the yard at the end has an open stay or none; one
        // that left has none open.
        for b in w.berths.iter().filter(|b| b.to.is_none()) {
            assert!(w.trains.contains_key(&b.train), "peak {seed}: an open stay for a train that has left: {b:?}");
        }
        stays += w.berths.len();
    }
    println!("peak, seeds 1 to 3: {stays} stays, no overlap");
}

#[test]
fn the_log_is_empty_before_any_train_berths_and_a_stay_is_never_logged_twice() {
    let (w, _) = play(Mode::Normal, 1);
    for b in &w.berths {
        assert!(w.berths.iter().filter(|c| c.train == b.train && c.from == b.from).count() == 1, "a stay is logged twice: {b:?}");
    }
    let fresh = World::shift(Yard::parse(cabin_sim::NDLS).unwrap(), Profile::parse(NDLS_TRAFFIC).unwrap(), Mode::Normal, 1);
    assert!(fresh.berths.is_empty());
}
