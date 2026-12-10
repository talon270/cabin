# Rail Route lessons for cabin — plan

Written 2026-11-23, against `games/cabin/` at commit `ce90eba` (the ladder and the VDU grid).
Method: Rail Route is not installed here and was not run, decompiled or opened. Its rules are rebuilt from what its developer and players wrote: 12 itch.io devlogs (2019 to 2021), the itch.io page, the homepage and 15 fan-wiki pages, all read on 2026-11-23. Later the same day, the 20 press-kit screenshots (build 1.19.2, 2560 × 1440) were viewed region by region for the screen layout. The 43 rows are in `research/rail-route.md`; RR-30 to RR-43 are the screen. Steam's store did not answer from this network, and steamdb.info refuses automated reads, so the 2021 to 2025 Steam patch notes are known only from search excerpts, marked `unconfirmed`. To map each lesson onto cabin, I read `README.md`, `PLAN-redesign.md`, `crates/sim/src/` (`lib.rs`, `traffic.rs`, `score.rs`, `route.rs`, `level.rs`, `consts.rs`), `crates/web/src/lib.rs` (`frame`, `exits`, `rack`), `web/shell.html` (`renderGuide`, bests), `tests/common/signaller.rs`, `data/ndls.traffic.toml` and `research/traffic-pool.md` § A and E. One script count was run, of the pool trains at NDLS between 06:30 and 08:00. Nothing was built, and the game was not run. **Updated 2026-11-26** with slice B0, a research slice: the 139 RailYatri pages were fetched again and the OpenStreetMap ways beyond the yard box were read; the rows are `research/traffic-pool.md` § G.
**Nothing below is implemented — this is the plan.** (B0 wrote research rows only, no code.)

## What Rail Route is, and what cabin already is

**Rail Route's puzzle comes from the timetable, not the track.** Each train carries an entry, a booked platform, an arrival time, a departure time and a next station (RR-24). The Timetable-mode job is to "arrive at the right platform on time and depart on time", sometimes "leaving it to the last minute to set a route because a faster train is coming through" (RR-03). Fixed times and fixed destinations force moves across each other, and the skill is ordering them. Endless mode adds building, contracts and automation by sensors that read each train's next station (RR-20). Rush Hour adds waves.

**cabin is Rail Route's Timetable mode on a real yard with a real interlocking, but without the timetable.** It has the yard (OpenStreetMap), the safety (one function clears every signal), the teaching ladder (HUK first, as Rail Route put Wakefield first, RR-18) and a researched pace. Its trains have an arrival time and a dwell, and nothing else: no platform to aim for, no time to leave by, no line to leave on. So the lessons worth taking are about traffic and the dispatcher's screen. Building, money and sensors are out of scope; the end of this plan says why.

## Goal

**Every cabin train has somewhere to go and a time to be there, so the throat holds a puzzle; and the screen shows first the train that needs you most.**

## Part A — findings, ranked

### A1 · MODEL GAP (high): a train has no destination, so every route out is right

`traffic::Due` holds `at_s`, `north`, `train` and `dwell_s`. `World::shift` draws a random portal on the train's side (`side[rng.below(side.len())]`). After the dwell any portal will do: the guide says so in words, "Any line out will do." (`web/shell.html`, `renderGuide`), and the test signaller takes "a route out by any portal" (`tests/common/signaller.rs`). A through train from the north can leave by the north again. You always take the nearest free portal, so no move is ever forced across the throat. Rail Route's whole Timetable mode rests on the opposite rule (RR-03, RR-24).
**B0 measured the pool on 2026-11-26** (`traffic-pool.md` § G, P-212 and P-217). Of the 139 pool trains, **19 cross the throat on sourced sides alone**: the through trains, 8 from S to N and 11 from N to S, none reversing. With the yard rule below the count is **107 of 139**, and **11 of the 18** trains in the 06:30 to 08:00 window. The 88 extra crossings rest on the yard end, which is `assumed` (see the Fix). The pool is a draw set, not a shift, so how often a *generated* shift forces a crossing is still unmeasured; B1's soak prints it.
**Fix:** each train gets a side out. A through train leaves on the far side. A terminating train leaves as an empty rake for the coaching yard's side, which B0 puts at the **north** end: 13,142 of the 20,288 m of `yard` edges lie north of y = +600 m (65%, P-214). OpenStreetMap names no coaching yard (P-215), so "north" is a reading of shape and is `assumed` (P-216). A starting train (B3) leaves on its destination's side. `World::apply` refuses a route out to the wrong side and names the reason, for example "12011 is booked north; S3 is a south line". The interlocking stays blind to destinations: this rule is about regulation, not safety, and `Interlocking::request` stays the only function that clears a signal. **Smallest because** it adds one field on `Offer` and `Train`, one check before `lock.request` and one `Refusal` variant. A generated shift draws nothing new, so seed 1 still offers the same trains, at the same times, at the same portals.

### A2 · MODEL GAP (high): the real timetable is in the data file, and the bake drops it

`data/ndls.traffic.toml` holds, for each of the 139 pool trains, `from`, `to`, `stops`, `arr` or `dep`, and `pf`. Example: 12301, HWH→NDLS, terminates, arr 10:05, PF 14. `cabin-osm` bakes `data/ndls.traffic` with the number, class, length, stops and name only (`train 12301 rajdhani 548.6 terminates …`). A shift then draws random times at the 2016 hourly rate.
**18 of the 139 trains arrive or leave from 06:30 up to, not including, 08:00**, counted by script on `traffic-pool.md` § A and again in B0: 10 terminate, 6 start and 2 pass through. A closed window adds 12723 (arr 08:00) and makes 19. That is Normal's load (about 19 trains), made of real trains at their listed minutes. Rail Route's Timetable maps are this exactly: "Trains and track are set in stone", with "hand-made timetables" (RR-02).
The limits go with every use. The times are RailYatri records from 2019 to 2026, so they are `secondary`, and 51902 and 64464 are `unconfirmed`. A PF is "`unconfirmed` as an allotment" (P-202), and a game "must not treat it as a roster" (P-203). Example: 12029 and 12031 are both listed as PF 1, dep 07:20. B0 read the pages' `run_days`: 12029 runs Mon Tue Wed Fri Sat Sun and 12031 runs Thu only, so they never meet (P-220). So a timetable shift is "the 06:30 trains as one aggregator lists them", not "NDLS on a given day", and the page says so.
**Fix:** a Timetable shift (B3).

### A3 · INCONSISTENCY (medium): one ignored train still weighs more than many small delays

This is the README's own open item: "Delay per train still punishes an ignored offer hardest … one left outside all shift adds up to 90 min to the total." Rail Route met the same problem and bounded it. A train scores at most 10 points, loses 2 a minute and never goes below zero (RR-10). The 0.12 changelog then halved the penalties and capped them at 10 minutes instead of 60 (RR-11).
cabin cannot take the points: its score is "three plain numbers, never blended" (`score.rs`, approved 2026-11-18). A bounded measure can still be a plain number: **on time: 16 of 19**, the trains whose held time stayed at 5 minutes or less. One ignored train then costs one train, as the README wants.
**5 minutes is `assumed`.** No ledger row gives an Indian Railways punctuality margin. 5 minutes is where a Rail Route train's score reaches zero (10 − 2 × 5): a game precedent, not a railway rule. The constant's tag says so.
**Fix:** B4, after your answer to Q2.

### A4 · DESIGN RISK (medium): the rack and the guide name trains in portal order, not by urgency

`rack()` walks `w.offers`, a `BTreeMap` keyed by portal id, and then `w.trains` by train id. `renderGuide` names the first row that "needs a route". So the guide can name a train with minutes to spare while another has stood at a red Home for five. On 2026-11-19, before the grid, the NDLS default view showed 0 of the 12 Homes (`PLAN-redesign.md` A1), so a train waiting at a Home showed only in the rack. That count was not taken again after the grid.
Rail Route treats this as the dispatcher's core screen. It sells "Smart sort", "Alert highlight and sounds — … trains needing attention" and a "Train focusser — … jump to train location" as upgrades (RR-15), and it colours train labels "based on the action required" (RR-16). Its first detailed player report asked for exactly this: "I'm not entirely sure how many trains I have. Could use a train list", and "a lot of waiting around … The game doesn't tell me" (RR-27).
**Fix:** sort the rack by urgency, in this order:
1. Trains held at a red signal, longest held first.
2. Offers, longest waiting first.
3. Dwells, least time left first.
Each row gets a Show button that pans the camera to the train's signal or portal; the camera spring already exists. Add no new colour. The order and the existing ring do the work, so the VDU palette stays as sourced (PN-01 to PN-03).

### A5 · DESIGN RISK (medium): the exit list cannot tell you which exits will be refused

`exits()` returns every route from the chosen entry, as `id \t exit \t set`. A refusal comes back only when you click. When Rail Route accepts a train, "Only available platforms will be highlighted", and a hint says why a track is unavailable (RR-05).
**Fix:** add `Interlocking::check(&self, …) -> Result<(), Refusal>`, the read-only first half of `request`. `request` calls `check` before its first write, so one function still decides. `exits()` adds each exit's state, and the page greys a refused exit and prints the reason before the click. The fuzz gains one assertion: `check` and `request` agree on every request it makes.

### A6 · DESIGN RISK (medium): dead time cannot be skipped

`frame` steps the sim at `TIME_SCALE` 4, or not at all when paused. A terminating dwell of 600 to 1200 game seconds is 2.5 to 5 real minutes of watching. Rail Route has had fast-forward since 2019, and its players still asked for "another level of fast forward" (RR-09, RR-27). Reviewers call its pace slow (RR-28, `unconfirmed`). Its scored levels once paid a bonus for finishing fast, speed-up included, and the developer then took time out of the final score (RR-10, RR-11).
**Fix:** 1×, 2× and 4× on top of `TIME_SCALE`, in the shell only, shown beside the LED clock. Every cabin score is in game minutes, so speed cannot buy score, and Rail Route's mistake cannot happen here. The test: an idle seeded shift ends with the same score at 1× and at 4×.

### A7 · DESIGN RISK (medium): the screen makes you remember what Rail Route puts on the map

Rail Route's screen answers four questions without a click. cabin answers one or none.

| Question | Rail Route | cabin now |
|---|---|---|
| Where is this train going, and by when? | The label under every train reads next station, platform and time (RR-32) | The describer holds the number only. There is no destination to show until B1 |
| Who comes next? | An "Upcoming trains" bar of cards: number, due time, entry and platform (RR-39) | A train appears only when it is due. `World::pending` holds the rest of the shift and is private |
| Which platform is free, and when? | A timeline per station, beside every platform choice: platforms in map order, a now line, one pill per train (RR-35, RR-36) | Nothing. You read occupancy off the panel now, and a dwell's end only from the rack text |
| What does this train do next? | Selecting it plants flags on its stops and opens a bar with its status in words (RR-37, RR-38) | The rack row says "at HN3, needs a route"; nothing on the panel follows the row |

The third is the one that matters for Indian Railways. A Rail Route station timeline is a berthing chart: platforms against time. NDLS's own traffic figures come from its berthing chart (V-01), so the chart is the faithful form of Rail Route's best screen, not a borrowed one.
**Fix:**
- B7: a look-ahead line, "Next due".
- B8: a berthing chart.
- B5 grows a hover. Hovering a rack row rings its train and draws its set route.
- B1 and B3 add the side and the booked time to the describer as text ("12011 N 07:40"). This adds no colour: Rail Route colours each train by its next station (RR-33), but cabin's colours are sourced (white route, red occupied, PN-01 to PN-03). No source fixes a describer treatment (IN-10), so text is the honest choice.

### A8 · NOISE (low): where cabin already does what Rail Route learned

| Rail Route lesson | cabin already |
|---|---|
| A tiny map for absolute beginners before the big ones (RR-18) | HUK: 2 platforms, 3 trains |
| Tutorial in skill order, with the UI item highlighted (RR-18) | The guide line rings or outlines the next control |
| "Time starts according first train in the timetable" (RR-09) | `schedule` moves the first train to the shift start |
| Auto-accept clogs a map; turn it off to recover (RR-21) | You accept each train, from the soak where 2 of 3 seeds gridlocked |
| Routes lock, and release behind the train (RR-06) | `release_behind`, proved by the soak and the 1,000,000-action fuzz |
| Plain counters across the top of the screen (RR-30) | The dot-matrix board: handled, delay, put-backs, each with its best |
| Rules printed beside the number they price (RR-41) | "What is real" reads every constant and its tag from the build |

## Part B — the build

| # | Slice | Done when |
|---|---|---|
| B0 | **Measure the sides.** For the 18 window trains, then all 139: the stop before and after NDLS, from the RailYatri pages the P-rows already cite. For each NDLS portal: the line it leads to, from the OpenStreetMap ways beyond the box, toward Sadar Bazar or toward Shivaji Bridge (the sides `north_share` already names). Also which end holds the coaching yard, from the 144 yard edges in `data/ndls.yard`. Record each portal track's `railway:preferred_direction` where OSM tags it, so a later plan can make the lines directional. Rows go in `research/traffic-pool.md` § G | **Done 2026-11-26.** Each window train has a side in and a side out (P-398 and the rest of P-301 to P-439), each with a row id or an `assumed` tag; the portal table is P-221 to P-232. **Counts:** 139 trains = 58 terminating (41 from S, 17 from N), 62 starting (47 to S, 15 to N) and 19 through (8 S to N, 11 N to S, 0 reversing); window 18 = 10 terminating (7 from S), 6 starting (2 to S), 2 through. The pool's side shares are 63.6% of arrivals from S and 71.6% of departures to S, against 66.7% for 2016 (P-213). **Findings:** the yard is at the north end, `assumed` to be the coaching yard (P-214 to P-216). Within a side the portal does not decide the line beyond (P-218). No NDLS line has a direction tag; 15 of 765 ways in the wide box have one, the nearest 3.2 km by track from the S portals (P-219). Four pages omit Shivaji Bridge from the route, so their side in is an inference (P-211) |
| B1 | **Sides in the sim (A1).** Add `out: Side` to `Offer` and `Train`. A generated shift derives it with no new draw. Add `Refusal::WrongLine` with its line in `describe`. The signaller routes by side. Ladder trains get an authored side, with through trains leaving on the far side. The guide names the side. The soak prints how many departures had to cross the throat | `cargo test --release --workspace` passes with new numbered tests: a wrong-line route is refused and leaves the world as it was; seeds 1 to 3 of every mode offer the same trains, times and portals as before. `verify_b10.py` plays level 1 by the guide alone. **Done 2026-11-26, changed by your ruling:** every NDLS Starter route leads to the far side (228 N to S, 228 S to N, 0 back) and no train reverses, so the yard rule would strand each terminating train from N. Every train is booked out on the far side; a WrongLine refusal can only happen at DEE, the one yard with a berth that leads out on both sides. The soak (`rr_b1_sides.rs`): 173 of 173 departures over Light, Normal and Peak, seeds 1 to 3, crossed the throat, 0 WrongLine requests. No best changes meaning, so no schema bump |
| B2 | **Exits before the click (A5).** `Interlocking::check`, `request` through it, `exits()` with each exit's state and reason, the page greys refused exits | The fuzz asserts `check` agrees with `request` on every request; a new verify script clicks a greyed exit and finds the same reason in the status line |
| B3 | **The Timetable shift (A2), after B0.** The bake keeps `arr`, `dep`, `pf`, `from`, `to` and `run_days`. `Mode::Timetable` offers the 06:30 to 08:00 trains at their listed minutes, less a run-in allowance (`assumed`, in `consts.rs`). A starting train's empty rake is offered from the yard side; its dwell ends at its listed departure, not after a fixed time. The rack and the describer show "usual PF 14", and nothing scores it, because P-203 forbids a roster. Two records conflict only when they share a platform, a minute and a running day; none does in the window (P-220), so 12029 and 12031 both stay, each on its own days. "What is real" gains the row | `?mode=timetable` offers exactly the trains a test reads from the TOML window, by number and minute; NDLS's generated shifts on seeds 1 to 3 are unchanged |
| B4 | **On time (A3), after Q2.** Held time is kept per train; a train counts on time if it was held 5 minutes or less (`ON_TIME_S`, `assumed`). The header and the bests show the count | A numbered test: one train ignored all shift moves "on time" by exactly 1; the bests migration is tested by seeding a schema 2 store |
| B5 | **The rack by urgency (A4, A7).** Order as in A4, with Show on each row. Hovering a row rings its train and draws its set route on the panel, as Rail Route highlights a train from its timeline (RR-17). The guide follows the rack's first row | `verify_b10.py` still plays level 1 by the guide; a new check seeds a held train behind an offer and finds the held train first, and finds the ring on hover |
| B6 | **Time control (A6).** A row of buttons under the LED clock, as under Rail Route's (RR-31): pause, 1×, 2×, 4×, with the active one outlined, and keys `1`, `2` and `4`. The board's speed field shows the choice. Reduced motion is unchanged: the speed changes game time, not animation | Playwright: the clock runs 2× at 2×; an idle seed-1 Light shift ends with the same three numbers at 1× and at 4× |
| B7 | **Next due (A7).** One line under the rack: the next three trains not yet offered, each with its due time and side ("12229 07:00 S"). `World` gains a read-only `upcoming(n)`. An offered train is also drawn as a dim describer at its portal end, so a waiting train shows on the panel, where Rail Route shows it at the station (RR-34). That describer treatment is `assumed` (IN-10) | A sim test: `upcoming` matches the shift's schedule order and changes nothing; Playwright finds the three numbers, then finds the first of them in the rack once it falls due |
| B8 | **The berthing chart (A7).** A panel that can be hidden, as the guide can. NDLS's platforms run down the side in the order the panel draws them (Rail Route keeps map order, RR-35), and time runs across: 40 minutes, with a now line. Each berth is a bar: solid for time already berthed; outlined to the end of a berthed train's dwell; dashed for a B3 booking once B3 is built. It uses the VDU palette only: grey bars, white for the selected train, red for a train held past its dwell. Hovering a bar rings the train, and clicking it selects the train's Starter. The berth history is logged in the sim (`World::berths`), not in the page, so tests read the same record | A sim test: the log's intervals never overlap on one platform over a seeded Peak shift. Playwright at 1920 and 1500 px: a berthed train's bar sits on its platform's row, hover rings it, and rows follow panel order |
| B9 | **Docs.** README (controls, score, modes, "What is real" rows, the Rail Route note in "The things most signalling games get wrong"), `tools/README.md`, `GUIDE-games.md` counts, `STATE-projects.md` | Every command in the README runs as written, with its output quoted |

**Order.** B0 is done (2026-11-26; both RailYatri and Overpass answered, so no other network was needed). B1 and B3 can start. B2, B5, B6, B7 and B8 never depended on B0. B8 draws bookings only after B3, and it is built so that B3 adds them without a new data shape. **One storage change:** B1 and B4 each change what a best means, so the first of them to land bumps `cabin.v1` to schema 3, and the migration keeps the old bests under `v2_bests`, as schema 2 kept `v1_delay_totals`.

**Touches.** Sim: `traffic.rs`, `lib.rs` (`upcoming`, `berths`), `interlock.rs`, `level.rs`, `score.rs`, `consts.rs`. Extractor: the traffic bake in `crates/osm`. Web: `rack`, `exits`, `frame`, the describer and portal drawing, the chart, and "What is real" in `crates/web/src/lib.rs`; the guide, the rack buttons and hover, the clock buttons, the next-due line, the chart panel, the bests and the storage migration in `web/shell.html`. Tests: `b3`, `b4`, `b5` (fuzz and soak), `b7`, `b10` and the signaller. Verify scripts: `b6` (44 px targets with the new buttons), `b8` (rack), `b9` (colours), `b10` (guide), and one new script for B2, B6, B7 and B8.

## Questions for you (Gate 1)

1. **A wrong-line departure:** refuse it with a reason (my pick: the score stays three numbers, and no signaller sends a train the wrong way on purpose), or allow it and count it as a fourth number, "misrouted"?
2. **On time:** add it as a fourth number beside delay per train (my pick: the mean still shows how bad, and the count shows how many), or let it replace delay per train? The 5-minute threshold is `assumed` either way.
3. **The Timetable shift:** B0 is done; build B3 now, or stop at sides for the generated shifts?
4. **Old bests:** B1 changes the rules, so a best set before it no longer compares. Archive the old bests under `v2_bests` and start fresh (my pick), or keep them as they are?
5. **The berthing chart:** build it in this plan (my pick: it is the one Rail Route screen with an Indian Railways original), or leave it to a later plan?

## Out of scope, and what not to copy from Rail Route

- **Track building, money, contracts and research points** (Endless mode, RR-13, RR-26). cabin's yard is OpenStreetMap's; building track would end that claim.
- **Collisions under manual routing.** Rail Route lets a manual signal clear into a train (RR-06). cabin's guard is the interlocking, and the guard does not change.
- **A points score.** Rail Route's 10, −2 and −1, plus a time bonus (RR-10), is a blend. cabin keeps plain numbers (`style-profile.md` G13).
- **Queued and perpetual routes** (RR-19). By a 2024 developer post, Rail Route discarded its queue because "a random conflict causes the automation to misfire" (RR-22, `unconfirmed`).
- **A wrong-platform penalty** (RR-10). cabin's PF is a usual platform, not a roster (P-203), so a different platform is not an error.
- **Sensors, automation as progression** (RR-20, RR-23). This is Rail Route's identity, and it is how its big maps stay playable. No source shows an Indian Railways signaller programming route rules. The faithful version, a second operator working one end of a big yard, needs its own sourcing. It is the next plan's candidate, after B1's soak shows how dense NDLS gets with sides.
- **Colour by destination** (RR-32, RR-33). It is Rail Route's fastest cue, and cabin cannot use it: the VDU colours carry sourced meanings, and no source gives a describer a colour (IN-10). The side goes on the describer as text instead.
- **Rail Route's other panels:** the contracts table, the schedule editor with its steppers, the floating panel per station, and the itinerary flags (RR-36 to RR-38, RR-41). cabin has one station and no contracts to edit; B5's hover and B8's chart cover what those panels tell you.
- **A schedule editor with the chart beside it** (RR-36). It is the right pattern if cabin ever lets you move a booking. Not now.
- **Directional lines (Up and Down).** cabin works every portal both ways (README). Rail Route's signals face one way, so its lines are directional in effect. B0 looked for the OSM direction tags and found none on any NDLS line (P-219), so a later plan cannot take directions from OSM here.
- **Cycling alternative paths with the wheel** (RR-07). `build_routes` keeps one shortest path per entry and exit, so there is nothing to cycle.
- **Rush Hour waves** (RR-02). The ladder already grows the station, and waves on a real yard have no railway meaning.
- **Train precedence**, Rail Route's InterCity fined per minute and its trains that lose points at a signal (RR-12, RR-13). No ledger row gives Indian Railways' order of precedence yet.
- **Rail Route's look:** its board, its signal shapes and its coloured stations. cabin keeps the Indian Railways VDU conventions (`PLAN-redesign.md` A4).
