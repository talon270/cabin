//! RR-B1 (PLAN-railroute.md B1): every train has a side out, and the
//! interlocking stays blind to it.
//!
//! The side out is the far side at NDLS: every Starter route there leads
//! away from the side its train came in by (228 routes N to S, 228 S to N,
//! 0 back), and no train reverses in this model. The plan's yard rule
//! (P-216) would have stranded every terminating train from the north, so
//! it is not applied (your ruling, 2026-11-26).

mod common;

use std::collections::BTreeMap;

use cabin_sim::consts::{SHIFT_LEN_S, TICK_HZ};
use cabin_sim::interlock::Refusal;
use cabin_sim::level::{LEVELS, level};
use cabin_sim::route::{Exit, Route};
use cabin_sim::traffic::{Mode, NDLS_TRAFFIC, Profile};
use cabin_sim::yard::Yard;
use cabin_sim::{Action, World};
use common::invariant::Checker;
use common::signaller::Signaller;
use common::{portal, refused, run_until, set, sig, stopped_at};

/// Every train a world offers over the whole shift, accepting none:
/// `tick portal number length dwell`, one line each, in offer order.
fn offered(mut w: World) -> String {
    w.step_ticks(SHIFT_LEN_S * TICK_HZ);
    let mut rows: Vec<(u64, String)> = Vec::new();
    for (&p, q) in &w.offers {
        for o in q {
            rows.push((o.since, format!("{} {} {} {:.1} {}", o.since, w.yard.portals[p].name, w.offer_name(o).0, o.len_m, o.dwell_s)));
        }
    }
    rows.sort();
    rows.into_iter().map(|r| r.1 + "\n").collect()
}

/// FNV-1a, 64 bit: a fixed digest of the offer list, so the test can hold
/// the list as it was before B1 in one number per shift.
fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Seeds 1 to 3 of every mode, then each ladder level, as digested on
/// 2026-11-26 from the code before B1 (`ce90eba` plus the other windows'
/// uncommitted edits, none of which touch the schedule).
const BEFORE: [(&str, u64, usize); 15] = [
    ("practice 1", 0x4481222e3815d845, 6),
    ("practice 2", 0x8ad949a8569f3ddf, 3),
    ("practice 3", 0xf912531af74415a7, 5),
    ("light 1", 0xa694bd927d199a47, 14),
    ("light 2", 0x838f50a9dfabdf70, 13),
    ("light 3", 0x08f8124faa2e600e, 13),
    ("normal 1", 0xbb156bf44eb8b28d, 19),
    ("normal 2", 0x8a38fd5eda1310e3, 18),
    ("normal 3", 0xd40dd47ddbfaa8b5, 19),
    ("peak 1", 0xd93f6e1970288bc2, 25),
    ("peak 2", 0x3acda59b61f83fa9, 25),
    ("peak 3", 0x4a9228fb62297e68, 27),
    ("huk", 0x2d2fd4e450e2f7f8, 3),
    ("nur", 0x0f2fa2c40ffc0ea1, 5),
    ("dee", 0x0417d70947b78b86, 6),
];

#[test]
fn seeds_1_to_3_of_every_mode_offer_the_same_trains_times_and_portals_as_before() {
    let profile = Profile::parse(NDLS_TRAFFIC).unwrap();
    let yard = Yard::parse(cabin_sim::NDLS).unwrap();
    let mut got: Vec<(String, u64, usize)> = Vec::new();
    for m in Mode::ALL {
        for seed in 1..=3 {
            let list = offered(World::shift(yard.clone(), profile.clone(), m, seed));
            got.push((format!("{} {seed}", m.name()), fnv(&list), list.lines().count()));
        }
    }
    for l in &LEVELS {
        let list = offered(World::level(l).unwrap());
        got.push((l.code.to_string(), fnv(&list), list.lines().count()));
    }
    for (name, h, n) in &got {
        println!("(\"{name}\", 0x{h:016x}, {n}),");
    }
    assert_eq!(got.len(), BEFORE.len());
    for (g, b) in got.iter().zip(BEFORE.iter()) {
        assert_eq!((g.0.as_str(), g.1, g.2), *b, "{}: the offers changed", g.0);
    }
}

/// DEE is the one yard where a berth leads out on both sides: 20 of its
/// routes run E in and E out. L301 comes in at E1 booked west.
struct Dee {
    w: World,
    ck: Checker,
    arrive: Route,
    /// From the arrival's Starter: out by an E portal, and by a W one.
    east: Route,
    west: Route,
}

fn dee() -> Dee {
    let mut w = World::level(level("dee").unwrap()).unwrap();
    let ck = Checker::new(&w);
    w.step_ticks(30 * TICK_HZ);
    w.apply(Action::Accept(portal(&w, "E1"))).unwrap();
    let home = sig(&w, "HE1");
    let out_of = |w: &World, st: usize, side: char| w.lock.routes().iter().find(|r| r.entry == st && matches!(r.exit, Exit::Portal(p) if w.side(p) == side)).cloned();
    for arrive in w.lock.routes().iter().filter(|r| r.entry == home).cloned().collect::<Vec<_>>() {
        let Exit::Berth { starter, .. } = arrive.exit else { continue };
        if let (Some(east), Some(west)) = (out_of(&w, starter, 'E'), out_of(&w, starter, 'W')) {
            return Dee { w, ck, arrive, east, west };
        }
    }
    panic!("no berth from HE1 leads out both east and west");
}

#[test]
fn a_wrong_line_departure_is_refused_with_its_reason_and_changes_nothing() {
    let Dee { mut w, mut ck, arrive, east, west } = dee();
    let Exit::Berth { starter, .. } = arrive.exit else { unreachable!() };
    set(&mut w, &arrive);
    let t = *w.trains.keys().next().unwrap();
    assert_eq!(w.trains[&t].out, Some('W'), "the offer's side reaches the train");
    run_until(&mut w, &mut ck, 900, |w| stopped_at(w, t, starter));
    let a = Action::SetRoute { entry: east.entry, exit: east.exit };
    assert_eq!(w.check_route(east.entry, east.exit), Err(refused(&mut w, a)), "check and apply agree");
    let e = refused(&mut w, a);
    assert!(matches!(e, Refusal::WrongLine { train, out: 'W', .. } if train == t), "{e:?}");
    let line = w.describe(a, e);
    println!("{line}");
    let Exit::Portal(p) = east.exit else { unreachable!() };
    assert!(line.ends_with(&format!("refused, L301 is booked west; {} is an east line.", w.yard.portals[p].name)), "{line}");
    set(&mut w, &west);
}

#[test]
fn a_departure_set_first_on_the_wrong_side_blocks_the_arrival_instead() {
    let Dee { mut w, arrive, east, .. } = dee();
    // No train stands at the Starter yet, so the interlocking alone decides.
    set(&mut w, &east);
    let e = refused(&mut w, Action::SetRoute { entry: arrive.entry, exit: arrive.exit });
    assert!(matches!(e, Refusal::WrongLine { out: 'W', .. }), "{e:?}");
}

#[test]
fn a_test_train_with_no_side_may_leave_by_any_portal() {
    let mut w = World::new(Yard::parse(level("dee").unwrap().yard).unwrap());
    let d = dee();
    let t = w.spawn(portal(&w, "E1"), 260.0).unwrap();
    assert_eq!(w.trains[&t].out, None);
    let Exit::Berth { starter, .. } = d.arrive.exit else { unreachable!() };
    let mut ck = Checker::new(&w);
    set(&mut w, &d.arrive);
    run_until(&mut w, &mut ck, 900, |w| stopped_at(w, t, starter));
    set(&mut w, &d.east);
}

/// Every scored mode on seeds 1 to 3 at NDLS, worked by the signaller from
/// the shift's own offers until the yard is empty. Prints how many
/// departures crossed the throat: left on another side than they came in.
#[test]
fn every_shift_train_leaves_on_its_side_out() {
    let profile = Profile::parse(NDLS_TRAFFIC).unwrap();
    let yard = Yard::parse(cabin_sim::NDLS).unwrap();
    let (mut all, mut crossed) = (0, 0);
    for m in [Mode::Light, Mode::Normal, Mode::Peak] {
        for seed in 1..=3 {
            let mut w = World::shift(yard.clone(), profile.clone(), m, seed);
            let mut ck = Checker::new(&w);
            let mut sg = Signaller::new(&w);
            let mut leaving: BTreeMap<usize, (char, char, Option<char>)> = BTreeMap::new();
            let (mut left, mut across) = (0, 0);
            let limit = u64::from(3 * SHIFT_LEN_S * TICK_HZ);
            while w.tick < u64::from(SHIFT_LEN_S * TICK_HZ) || !w.trains.is_empty() || w.offers.values().any(|q| !q.is_empty()) {
                assert!(w.tick < limit, "{} {seed}: not drained by 3 shift lengths:{}", m.name(), sg.explain(&w));
                let ports: Vec<usize> = w.offers.iter().filter(|(_, q)| !q.is_empty()).map(|(&p, _)| p).collect();
                for p in ports {
                    sg.accept(&mut w, p);
                }
                for (&id, t) in &w.trains {
                    if let (Some(p), Some(f)) = (t.leaving, t.from) {
                        leaving.insert(id, (w.side(f), w.side(p), t.out));
                    }
                }
                w.step_ticks(1);
                ck.check(&w);
                sg.step(&mut w);
                for (id, (from, to, out)) in leaving.clone() {
                    if !w.trains.contains_key(&id) {
                        leaving.remove(&id);
                        assert_eq!(Some(to), out, "{} {seed}: train {id} left on the wrong side", m.name());
                        left += 1;
                        across += u32::from(from != to);
                    }
                }
            }
            println!("{} seed {seed}: {left} trains left, {across} crossed the throat; refusals {:?}", m.name(), sg.refusals);
            assert_eq!(left as u32, w.score.due, "every train offered was seen leaving");
            assert!(left > 0);
            assert!(!sg.refusals.contains_key("WrongLine"), "the signaller routes by side, so it never asks for a wrong line");
            all += left;
            crossed += across;
        }
    }
    println!("all modes, seeds 1 to 3: {crossed} of {all} departures crossed the throat");
}
