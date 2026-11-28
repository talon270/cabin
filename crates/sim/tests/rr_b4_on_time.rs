//! RR-B4 (PLAN-railroute.md B4): on time, the fourth number.
//!
//! A train is on time if it was held ON_TIME_S or less in all, its wait
//! outside included. The count is bounded where delay is not: a train
//! ignored for the whole shift costs one train here, and up to 90 minutes
//! of the delay total. ON_TIME_S is `assumed` (consts.rs).

mod common;

use std::collections::BTreeMap;

use cabin_sim::consts::{ON_TIME_S, SHIFT_LEN_S, TICK_HZ};
use cabin_sim::score::Score;
use cabin_sim::traffic::{Mode, NDLS_TRAFFIC, Profile};
use cabin_sim::yard::{SignalKind, Yard};
use cabin_sim::{Action, Offer, World};
use common::invariant::Checker;
use common::signaller::Signaller;
use common::{portal_of_home, run_until, stopped_at, world};

/// A train as a shift offers it: its portal and the tick it was due.
type Key = (usize, u64);

/// What one worked shift left behind.
struct Played {
    score: Score,
    /// Every train offered, in offer order.
    offered: Vec<Key>,
    /// Each accepted train's held ticks at its last look.
    held: BTreeMap<Key, u64>,
    /// Ticks each train still outside at the end had waited.
    waiting: Vec<u64>,
}

/// A shift worked by the signaller for its whole length. `ignore` names one
/// offered train that the signaller never accepts.
fn play(m: Mode, seed: u64, ignore: Option<Key>) -> Played {
    let mut w = World::shift(Yard::parse(cabin_sim::NDLS).unwrap(), Profile::parse(NDLS_TRAFFIC).unwrap(), m, seed);
    let mut ck = Checker::new(&w);
    let mut sg = Signaller::new(&w);
    let mut key: BTreeMap<usize, Key> = BTreeMap::new();
    let (mut offered, mut held) = (Vec::new(), BTreeMap::new());
    while w.score.over.is_none() {
        let ports: Vec<usize> = w.offers.iter().filter(|(_, q)| !q.is_empty()).map(|(&p, _)| p).collect();
        for p in ports {
            let k = (p, w.offers[&p].front().unwrap().since);
            if !offered.contains(&k) {
                offered.push(k);
            }
            if ignore != Some(k) {
                if let Some(id) = sg.accept(&mut w, p) {
                    key.insert(id, k);
                }
            }
        }
        w.step_ticks(1);
        ck.check(&w);
        sg.step(&mut w);
        for (id, t) in &w.trains {
            held.insert(key[id], t.held);
        }
    }
    let over = w.score.over.unwrap();
    let waiting = w.offers.values().flatten().map(|o| over - o.since + 1).collect();
    Played { score: w.score, offered, held, waiting }
}

/// The counter agrees with the trains. Every train's held time is kept on
/// the train, and a train still outside at the end has waited since it was
/// due, so the number late is the number of those over the limit.
fn late_by_train(p: &Played) -> u32 {
    let limit = u64::from(ON_TIME_S * TICK_HZ);
    (p.held.values().chain(&p.waiting).filter(|&&h| h > limit).count()) as u32
}

/// An ignored train is late and nothing else need change, but it can: with
/// the train gone, a train behind it in the yard may be held less, and one
/// behind it in its portal's queue waits for it. So "exactly one" is tested
/// on a train where nothing else changed: on time in the base shift, offered
/// at least ON_TIME_S + 60 s before the end, with none behind it at its
/// portal, and every other train held exactly as long with it ignored as
/// without. Candidates are tried latest first. A Peak shift is crowded: on
/// seeds 2 and 3 every candidate changes some other train's wait, so those
/// two runs prove the counter only (it agrees with the trains), not the
/// "exactly one". Light and Normal must isolate on every seed, Peak on one.
#[test]
fn one_train_ignored_all_shift_moves_on_time_by_exactly_one() {
    let latest = u64::from((SHIFT_LEN_S - ON_TIME_S - 60) * TICK_HZ);
    let limit = u64::from(ON_TIME_S * TICK_HZ);
    let (mut missing, mut peak_isolated) = (Vec::new(), 0);
    for m in [Mode::Light, Mode::Normal, Mode::Peak] {
        for seed in 1..=3 {
            let base = play(m, seed, None);
            assert_eq!(base.score.late, late_by_train(&base), "{} {seed}: the counter and the trains disagree", m.name());
            let mut candidates: Vec<Key> = base
                .held
                .iter()
                .filter(|&(&(p, t), &h)| h <= limit && t <= latest && !base.offered.iter().any(|&(q, u)| q == p && u > t))
                .map(|(&k, _)| k)
                .collect();
            candidates.sort_by_key(|&(_, t)| std::cmp::Reverse(t));
            let mut found = None;
            for (n, &k) in candidates.iter().enumerate() {
                let ignored = play(m, seed, Some(k));
                assert_eq!(ignored.score.late, late_by_train(&ignored), "{} {seed}: ignoring {k:?}: the counter and the trains disagree", m.name());
                let mut others = base.held.clone();
                others.remove(&k);
                if ignored.held == others {
                    found = Some((n + 1, k, ignored.score));
                    break;
                }
            }
            let Some((n, k, ignored)) = found else {
                println!("{} seed {seed}: {} due, on time {}; no isolated candidate among {}", m.name(), base.score.due, base.score.on_time(), candidates.len());
                missing.push(format!("{} {seed}", m.name()));
                continue;
            };
            peak_isolated += usize::from(m == Mode::Peak);
            println!(
                "{} seed {seed}: {} due, on time {}; ignoring {k:?} (candidate {n} of {}): on time {}, delay {:.1} to {:.1} min",
                m.name(), base.score.due, base.score.on_time(), candidates.len(), ignored.on_time(), base.score.delay_min(), ignored.delay_min()
            );
            assert_eq!(ignored.due, base.score.due, "{} {seed}: the same trains were offered", m.name());
            assert_eq!(ignored.on_time(), base.score.on_time() - 1, "{} {seed}: one train ignored", m.name());
            assert!(ignored.delay_min() > base.score.delay_min() + 4.0, "{} {seed}: the delay total grew by the minutes it waited", m.name());
        }
    }
    assert!(missing.iter().all(|r| r.starts_with("peak")), "no train to isolate in: {missing:?}");
    assert!(peak_isolated >= 1, "no Peak run isolated a train");
}

/// A scored world with no schedule, one offer at a Home's portal. Its
/// `since` is 1, the tick the first step is on, as a shift's offer has it.
fn offered_at_a_home() -> (World, Checker, usize) {
    let mut w = world();
    w.mode = Some(Mode::Normal);
    let ck = Checker::new(&w);
    let home = w.lock.routes().iter().map(|r| r.entry).find(|&e| w.yard.signals[e].kind == SignalKind::Home).unwrap();
    let p = portal_of_home(&w, home);
    w.offers.entry(p).or_default().push_back(Offer { len_m: 264.0, dwell_s: 120, since: 1, train: None, out: None, dep_tick: None });
    w.score.due = 1;
    (w, ck, p)
}

#[test]
fn the_limit_is_on_time_s_of_held_time_and_a_late_train_is_counted_once() {
    let limit = ON_TIME_S * TICK_HZ;
    // Left outside: on time up to the limit, late after it, counted once.
    let (mut w, _, _) = offered_at_a_home();
    w.step_ticks(limit);
    assert_eq!(w.score.late, 0, "held exactly ON_TIME_S is on time");
    w.step_ticks(2);
    assert_eq!(w.score.late, 1, "held past ON_TIME_S is late");
    w.step_ticks(3600 * TICK_HZ);
    assert_eq!((w.score.late, w.score.on_time()), (1, 0), "still one train, however long it waits");
    // Held outside for part of the limit, then at a red Home for the rest:
    // the two waits are one train's, so it crosses once, and not twice.
    let (mut w, mut ck, p) = offered_at_a_home();
    w.step_ticks(limit / 2);
    w.apply(Action::Accept(p)).unwrap();
    let t = *w.trains.keys().next().unwrap();
    let home = w.trains[&t].next_signal.unwrap();
    run_until(&mut w, &mut ck, 900, |w| stopped_at(w, t, home));
    assert_eq!(w.score.late, 0, "{} ticks held so far", w.score.held_ticks);
    w.step_ticks(limit);
    assert_eq!(w.score.late, 1, "outside and at the Home add up to one train late");
    w.step_ticks(limit);
    assert_eq!((w.score.late, w.score.on_time()), (1, 0));
}
