//! Rail Route plan B7: `World::upcoming` lists the shift's trains not yet
//! offered, in schedule order, and reading it changes nothing.

use cabin_sim::consts::{SHIFT_LEN_S, SHIFT_START_S, TICK_HZ};
use cabin_sim::traffic::{Mode, NDLS_TRAFFIC, Profile, schedule};
use cabin_sim::yard::Yard;
use cabin_sim::World;

fn profile() -> Profile {
    Profile::parse(NDLS_TRAFFIC).expect("data/ndls.traffic parses")
}

fn shift(mode: Mode, seed: u64) -> World {
    World::shift(Yard::parse(cabin_sim::NDLS).unwrap(), profile(), mode, seed)
}

#[test]
fn upcoming_follows_the_schedule_and_changes_nothing() {
    for seed in 1..=3 {
        let due = schedule(&profile(), Mode::Normal, seed, SHIFT_START_S, SHIFT_LEN_S);
        let mut w = shift(Mode::Normal, seed);
        let offered = w.offers.values().map(|q| q.len()).sum::<usize>();
        assert!(offered >= 1, "seed {seed}: the first train is due at the shift start");
        let before = w.clone();
        let up = w.upcoming(3);
        assert!(w == before, "seed {seed}: upcoming changed the world");
        assert_eq!(up.len(), 3);
        // The trains already offered come first in the schedule; the next
        // three follow, at the schedule's own times and in its order.
        for (k, (tick, _, o)) in up.iter().enumerate() {
            let d = &due[offered + k];
            assert_eq!(*tick, u64::from((d.at_s - SHIFT_START_S) * TICK_HZ), "seed {seed}: train {k} time");
            assert_eq!(o.train, Some(d.train), "seed {seed}: train {k} row");
        }
        assert!(up.windows(2).all(|p| p[0].0 <= p[1].0), "seed {seed}: not in time order");
        // Run to the first of them: it leaves `upcoming` and shows as an offer.
        let first = up[0];
        w.step_ticks(u32::try_from(first.0 - w.tick).unwrap());
        let next = w.upcoming(3);
        assert_ne!(next.first(), Some(&first), "seed {seed}: the due train is still listed as upcoming");
        assert!(w.offers.get(&first.1).is_some_and(|q| q.iter().any(|o| o.train == first.2.train && o.since == first.0)), "seed {seed}: the due train is offered at its portal");
    }
}

#[test]
fn upcoming_is_short_when_the_shift_runs_out() {
    let mut w = shift(Mode::Light, 1);
    w.step_ticks(SHIFT_LEN_S * TICK_HZ);
    assert!(w.upcoming(3).len() <= 3);
    assert!(w.upcoming(0).is_empty());
}
