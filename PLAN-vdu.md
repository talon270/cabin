# cabin VDU console — plan

Written 2026-11-28, against `games/cabin/` at commit `3d6aed0` (live on Pages as gh-pages `4edc1e7`).
Method: the live build was run in Playwright at 1920 × 1080 on 2026-11-28 and screenshotted twice (level 1 idle; clock at 2×). `PLAN-look.md`, `PLAN-redesign.md`, `research/control-rooms.md` (IN-01 to IN-10, DR-01 to DR-05), `md/designs.md` and `~/.claude/rules/ui.md` re-read. `web/shell.html` (1249 lines) and `crates/web/src/lib.rs` (`draw`, `draw_heads`, `Palette`) located, not yet re-read line by line.
**Nothing below is implemented — this is the plan.**
**Status: NOT APPROVED (2026-11-28). On hold.** You are building an ML-powered track mapper under `rails`; accurate track maps will come from it once it is done. Do not start V0 to V5 until you approve this plan. The diagram steps (V2) depend on that map data, so re-read this plan against the mapper's output before approving.

**Decided 2026-11-28, in chat:** you said the UI is "plain and badly made" and should "look like a real control room screen"; from three looks you picked the dense railway VDU. This replaces the visual layer of `PLAN-look.md` and `PLAN-redesign.md` A4. It does not touch the sim, the schematic layout or any rule.

## Goal

**The page looks and behaves like an operator's VDU: a full-screen diagram that fills the field, windowed panels with title bars, grey bevelled hardware-style buttons and a message log — not a web page with cards.** Every colour keeps the meaning the sources give it.

## What is wrong now (measured on the screenshots)

| Part | Now | Why it reads as a web app |
|---|---|---|
| Buttons | White 3 px border, 5 px hard shadow, 44 px tall, mono caps | The neobrutalist house look. No console has them |
| Track | 1 to 2 px grey hairlines; the diagram fills about 35% of the field's height | Thin lines read as a drawing, not as lit sections. 560 px of black above and below |
| Signals | 10 px red dots at the line ends | No mast, no aspect, no direction |
| Right column | Three rounded cards ("No train.") and a line of text | Cards are a web idiom; a VDU lists trains in a table |
| Guide and status | Two plain text strips under the diagram | No log, no times, no severity |
| Chrome | Header, then a 1 px rule, then content | No window frame, no menu bar, no status bar |

## Part A — design decisions

### A1 · DESIGN (high): one window system, taken from Indian EI VDUs, with each unsourced treatment tagged

Sourced and kept: clear track unlit, a set route white, occupied red over any route (IN-01, IN-02, PN-01 to PN-03); a dark diagram with horizontal track runs and drop-down menus (IN-05, IN-08, DR-03); the screen shows track layout, line names, section state, signal numbers and aspects, timers, point position (IN-07). **Not sourced, so `authored` in "What is real":** the window chrome, the bevel, the exact greys, the symbols for a signal and a point, the describer box (IN-10 says no source fixes them).

| Element | Treatment | Tag |
|---|---|---|
| Frame | Full viewport, no outer margin. Menu bar (Route, Signal, Points, View, Help) over a toolbar, diagram field, status bar. A menu item opens the same action as Ctrl+K; the menu is a second way in, not a second system | authored; IN-05 for menus |
| Windows | Flat grey title bar (`#3a3f47`) with the window name, a 1 px outer edge, square corners. The right column becomes three docked windows: Trains, Berths, Log | authored |
| Buttons | Raised bevel: 1 px light top-left, 1 px dark bottom-right, face `#c8ccd2`, black label, pressed = inverted bevel and 1 px shift. 28 px drawn, 44 px hit area (`::after`). Replaces the 3 px border and 5 px shadow | authored |
| Diagram field | Near-black navy `#05070a`. The sim's schematic scales to fill the field (fit to width and height with a 24 px margin), not the fixed pixel scale used now | authored |
| Track | 5 px sections with a 2 px gap at each section joint (the insulated joint), unlit `#5d636b`, route white, occupied red `#e5484d` | colours sourced |
| Signal | A mast (stem and head) with a lamp: red at stop, green at proceed, yellow for calling-on (IN-04). Number beside it. Needs the sim to expose each signal's aspect; checked in V0 | lamp colours IN-04 and `assumed` for green |
| Point | A small lit tick on the leg in use; a locked point gets a bar | authored |
| Platform | A filled block under the line with the platform number in it; the number is inverted while a train stands | authored |
| Describer | A boxed label on the train: number, side, booked time (text as built in B1, B3). White when waiting, red when held past its dwell | authored; IN-10 |
| Log | A timestamped message list at the bottom ("06:32 L101 accepted", "06:40 L102 held 5 min"). The guide moves to a Help window that opens beside it; the hide button stays | authored |
| Type | One mono face for numbers, one narrow sans for labels, both embedded as `data:` fonts (rule: published pages carry no remote font). Face chosen in V0 from what is licensed to embed | — |

### A2 · INCONSISTENCY (medium): your 2026-11-15 UI probe preferred a 5 px hard shadow and a 3 px border on controls

`memory.md § Visual taste` records it for the `twr` probe ("one sitting is a lead, not a settled rule"). Your message today overrides it for cabin: this UI is a console, and a raised bevel is the console version of the same idea (visible depth on every control). The 215 ms spring and 5 px press travel shrink to a 1 px press with a 60 ms ease. Say so if you want the hard shadow back.

### A3 · DESIGN RISK (medium): fitting the diagram to the field changes line widths per screen

A diagram scaled to fit is 2 to 3 times larger at 1920 px than at 1280 px, so a fixed 5 px bar would be too thin on a big screen and too fat on a small one. **Fix:** line width and symbol size are fractions of the grid cell (the grid is already the plan's unit, `PLAN-redesign.md` B1), clamped to 3 to 8 px. Checked at 1280, 1500 and 1920 px.

## Part B — the build

Backups first, without asking: `web/shell.backup-YYYYMMDD-HHMMSS.html` and `crates/web/src/lib.backup-YYYYMMDD-HHMMSS.rs`. Each slice ends with a Playwright run and a before/after screenshot pair at 1920 and 1500 px.

| Step | What | Done when |
|---|---|---|
| V0 | **Before shots and checks.** Screenshots of level 1 idle, level 1 mid-run, NDLS Peak mid-run. Read `Palette` and `draw`. Find out whether the sim exposes a signal's aspect (the web crate's `frame`). Choose the two embeddable fonts and record their licences | Six PNGs in the scratchpad; a one-line answer on the aspect; two font files named with licences |
| V1 | **Frame.** Menu bar, toolbar with bevelled buttons, status bar, docked right windows with title bars, full-viewport layout. The header's LED clock and dot-matrix board stay and move into the toolbar. No `overflow: auto`, no inner scroll | `verify_b6` (44 px targets) and `verify_b10` (guide plays level 1) pass with selectors updated; no element has `overflow` auto or scroll; `scrollWidth <= innerWidth` at 360 px |
| V2 | **Diagram.** Fit to field; 5 px sections with joints; signal masts with lamps; point ticks; platform blocks; boxed describers; line labels in the embedded face | The diagram's bounding box fills at least 80% of the field's height at 1920 × 1080 (it fills about 35% now); `verify_b9` colour checks pass; a route set, a train on a section and a held train are three distinct colours at 3:1 or better, measured |
| V3 | **Windows.** Trains as a table (number, state, side, due, held), the rack's rules unchanged (B5 order). Berths chart restyled to the VDU palette. Log window fed by the sim's events; guide moves to Help | `verify_rr_b5b7` and `verify_rr_b8` pass; the log shows one line for each accept, route set, depart and hold in a seeded Light shift, counted against the score's own counters |
| V4 | **Motion and states.** A 60 ms press, a 120 ms lamp change, no blinking except a held train's describer at 1 Hz (a console blink, off under reduced motion). `prefers-reduced-motion` checked | A run under `reduce` shows no blink and no transition longer than 0 ms |
| V5 | **Verify and ship docs.** Every verify script, `cargo test --release --workspace`, console clean in a fresh and a seeded profile, three widths, README screenshots section and "What is real" rows for the authored treatments, `tools/README.md`, `STATE-projects.md` | Every count quoted in the plan's status line. Commit and deploy need your yes again |

## Out of scope

- **The sim, the rules, the traffic and the storage.** No schema bump: nothing stored changes.
- **A light theme.** The console is dark only, as decided in `PLAN-look.md`.
- **Mouse-driven route building on the diagram itself** (click signal to signal is already there; this plan only restyles it).
- **Sound.** A real panel beeps on an alarm; that is a later plan and needs your yes on audio.
- **A photo-real panel** (a 3D desk of knobs). That is a different look from the VDU you picked.

## Open questions

1. **Menu bar:** a real drop-down menu bar (Route, Signal, Points, View, Help) as on the EI screens, or toolbar buttons only? My pick: the menu bar, because IN-05 sources it and it adds a keyboard path with no new code beyond the command list.
2. **Blink:** allow the 1 Hz blink on a held train (console-true, off under reduced motion), or keep everything steady? My pick: blink, off under reduced motion.
