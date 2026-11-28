//! RR-B3 (PLAN-railroute.md B3): the Timetable shift offers the real
//! 06:30 to 08:00 trains at their listed minutes.
//!
//! The expected list is read here from `data/ndls.traffic.toml` with a
//! plain line reader, not from the baked profile, so a fault in the bake or
//! in `traffic::timetable` cannot agree with itself. A PF is a usual
//! platform, not a roster (P-203): no test here scores it.

mod common;

use std::collections::BTreeMap;

use cabin_sim::consts::{RUN_IN_S, SHIFT_LEN_S, SHIFT_START_S, TICK_HZ, TIMETABLE_MIN_DWELL_S};
use cabin_sim::traffic::{Mode, NDLS_TRAFFIC, Profile};
use cabin_sim::yard::Yard;
use cabin_sim::{Offer, World};
use common::invariant::Checker;
use common::signaller::Signaller;

/// One `[[train]]` record as the TOML lists it.
#[derive(Clone, Debug, Default)]
struct Rec {
    number: String,
    arr: Option<u32>,
    dep: Option<u32>,
    pf: String,
    side_in: Option<char>,
    side_out: Option<char>,
    days: Vec<String>,
}

fn hhmm(s: &str) -> u32 {
    let (h, m) = s.split_once(':').expect("HH:MM");
    h.parse::<u32>().unwrap() * 3600 + m.parse::<u32>().unwrap() * 60
}

fn records() -> Vec<Rec> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/ndls.traffic.toml")).unwrap();
    let mut out: Vec<Rec> = Vec::new();
    for line in text.lines() {
        if line == "[[train]]" {
            out.push(Rec::default());
            continue;
        }
        let (Some(r), Some((k, v))) = (out.last_mut(), line.split_once(" = ")) else { continue };
        let v = v.trim_matches('"');
        match k {
            "number" => r.number = v.into(),
            "arr" => r.arr = Some(hhmm(v)),
            "dep" => r.dep = Some(hhmm(v)),
            "pf" => r.pf = v.into(),
            "side_in" => r.side_in = v.chars().next(),
            "side_out" => r.side_out = v.chars().next(),
            "run_days" => {
                r.days = if v == "daily" { ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(String::from).to_vec() } else { v.split(' ').map(String::from).collect() }
            }
            _ => {}
        }
    }
    out
}

/// The window's records: an arrival or a departure from 06:30 up to, not
/// including, 08:00 (research/traffic-pool.md G2).
fn window() -> Vec<Rec> {
    let w = SHIFT_START_S..SHIFT_START_S + SHIFT_LEN_S;
    records().into_iter().filter(|r| r.arr.is_some_and(|t| w.contains(&t)) || r.dep.is_some_and(|t| w.contains(&t))).collect()
}

fn far(c: char) -> char {
    if c == 'N' { 'S' } else { 'N' }
}

fn mmss(s: u32) -> String {
    format!("{:02}:{:02}", s / 3600, s / 60 % 60)
}

/// Every offer a world makes over the whole shift, accepting none:
/// (number, offer second after midnight, portal side, offer).
fn offered(mut w: World) -> Vec<(String, u32, char, Offer)> {
    w.step_ticks(SHIFT_LEN_S * TICK_HZ);
    let mut rows = Vec::new();
    for (&p, q) in &w.offers {
        for o in q {
            rows.push((w.offer_name(o).0, SHIFT_START_S + (o.since / u64::from(TICK_HZ)) as u32, w.side(p), *o));
        }
    }
    rows.sort_by_key(|r| (r.1, r.0.clone()));
    rows
}

fn world(mode: Mode, seed: u64) -> World {
    World::shift(Yard::parse(cabin_sim::NDLS).unwrap(), Profile::parse(NDLS_TRAFFIC).unwrap(), mode, seed)
}

#[test]
fn the_timetable_shift_offers_exactly_the_window_trains_at_their_listed_minutes() {
    let want = window();
    assert_eq!(want.len(), 18, "research/traffic-pool.md G2 counts 18 window trains");
    let p = Profile::parse(NDLS_TRAFFIC).unwrap();
    let mid = (p.terminating.0 + p.terminating.1) / 2;
    let mut first: Option<Vec<(String, u32)>> = None;
    for seed in 1..=3 {
        let got = offered(world(Mode::Timetable, seed));
        let by_number: BTreeMap<&str, &(String, u32, char, Offer)> = got.iter().map(|g| (g.0.as_str(), g)).collect();
        assert_eq!(by_number.len(), got.len(), "seed {seed}: a train is offered twice");
        let mut names: Vec<&str> = by_number.keys().copied().collect();
        let mut listed: Vec<&str> = want.iter().map(|r| r.number.as_str()).collect();
        names.sort();
        listed.sort();
        assert_eq!(names, listed, "seed {seed}: the offered trains are not the window's");
        for r in &want {
            let (_, at, side, o) = by_number[r.number.as_str()];
            // Offered RUN_IN_S before the listed arrival; a starting rake
            // the terminating dwell's midpoint before that; never before
            // the shift starts.
            let expect = match (r.arr, r.dep) {
                (Some(a), _) => a - RUN_IN_S,
                (None, Some(d)) => d - mid - RUN_IN_S,
                (None, None) => unreachable!(),
            }
            .max(SHIFT_START_S);
            assert_eq!(*at, expect, "{}: offered at {}, expected {}", r.number, mmss(*at), mmss(expect));
            let dep_tick = r.dep.map(|d| u64::from((d - SHIFT_START_S) * TICK_HZ));
            assert_eq!(o.dep_tick, dep_tick, "{}: its listed departure", r.number);
            assert_eq!(o.dwell_s, if r.dep.is_some() { TIMETABLE_MIN_DWELL_S } else { mid }, "{}: its dwell", r.number);
            let side_in = r.side_in.or(r.side_out.map(far)).expect("a side");
            assert_eq!(*side, side_in, "{}: offered on the wrong side", r.number);
            assert_eq!(o.out, Some(far(side_in)), "{}: booked out on the far side", r.number);
        }
        let list: Vec<(String, u32)> = got.iter().map(|g| (g.0.clone(), g.1)).collect();
        if seed == 1 {
            for (n, at, side, o) in &got {
                let r = want.iter().find(|r| &r.number == n).unwrap();
                println!("{n:>5} offered {} at {side}, listed {} {}, usual PF {}, out {}", mmss(*at), r.arr.map_or("--:--".into(), mmss), r.dep.map_or("--:--".into(), mmss), r.pf, o.out.unwrap());
            }
        }
        // The seed draws the portal on a side, and nothing else.
        match &first {
            None => first = Some(list),
            Some(f) => assert_eq!(f, &list, "seed {seed}: the trains or minutes differ from seed 1"),
        }
    }
}

#[test]
fn no_two_window_records_share_a_platform_a_minute_and_a_running_day() {
    let w = window();
    let mut pairs = 0;
    for (i, a) in w.iter().enumerate() {
        for b in &w[i + 1..] {
            let same_minute = [a.arr, a.dep].iter().flatten().any(|t| [b.arr, b.dep].contains(&Some(*t)));
            if a.pf == b.pf && same_minute {
                let shared: Vec<&String> = a.days.iter().filter(|d| b.days.contains(d)).collect();
                println!("{} and {}: PF {}, same minute, shared days {shared:?}", a.number, b.number, a.pf);
                assert!(shared.is_empty(), "{} and {} conflict on {shared:?}", a.number, b.number);
                pairs += 1;
            }
        }
    }
    // P-220: 12029 and 12031, 12273 and 12281.
    assert_eq!(pairs, 2);
}

#[test]
fn a_generated_shift_carries_no_listed_time_and_shows_no_booking() {
    for m in Mode::ALL {
        for seed in 1..=3 {
            let w = world(m, seed);
            let all = w.upcoming(usize::MAX).into_iter().map(|u| u.2).chain(w.offers.values().flatten().copied());
            for o in all {
                assert_eq!(o.dep_tick, None, "{} {seed}: a generated train has a listed departure", m.name());
                assert!(o.train.is_none_or(|k| w.booking(k).is_none()), "{} {seed}: a generated train shows a booking", m.name());
            }
        }
    }
    let w = world(Mode::Timetable, 1);
    let o = w.offers.values().flatten().next().expect("a train at 06:30");
    let b = w.booking(o.train.unwrap()).expect("a Timetable train shows its booking");
    assert!(!b.pf.is_empty());
}

/// Played by the test signaller: no train with a listed departure takes
/// its route out before that minute, and every train leaves.
#[test]
fn played_through_no_train_leaves_before_its_listed_departure() {
    let mut w = world(Mode::Timetable, 1);
    let mut ck = Checker::new(&w);
    let mut sg = Signaller::new(&w);
    let limit = u64::from(3 * SHIFT_LEN_S * TICK_HZ);
    let (mut checked, mut late) = (BTreeMap::new(), 0);
    while w.tick < u64::from(SHIFT_LEN_S * TICK_HZ) || !w.trains.is_empty() || w.offers.values().any(|q| !q.is_empty()) {
        assert!(w.tick < limit, "not drained by 3 shift lengths:{}", sg.explain(&w));
        let ports: Vec<usize> = w.offers.iter().filter(|(_, q)| !q.is_empty()).map(|(&p, _)| p).collect();
        for p in ports {
            sg.accept(&mut w, p);
        }
        w.step_ticks(1);
        ck.check(&w);
        sg.step(&mut w);
        for (&id, t) in &w.trains {
            if let (Some(_), Some(d)) = (t.leaving, t.dep_tick) {
                if checked.insert(id, w.tick).is_none() {
                    assert!(w.tick >= d, "{} left at tick {}, listed {d}", w.train_name(id), w.tick);
                    late += u32::from(w.tick > d + u64::from(5 * 60 * TICK_HZ));
                }
            }
        }
    }
    println!(
        "timetable seed 1: handled {}, delay per train {:.1} min, put-backs {}, {} departures checked against their listed minute, {late} of them more than 5 min after it",
        w.score.handled,
        w.score.delay_per_train(),
        w.score.put_backs,
        checked.len()
    );
    // All 18 fall due inside the shift; the loop above drained every one.
    // `handled` counts those gone by 08:00: 12309 (arr 07:55) is not.
    assert_eq!(w.score.due as usize, window().len());
    // 6 starting and 2 through trains have a listed departure (G2).
    assert_eq!(checked.len(), 8);
}
