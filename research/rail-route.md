# rail-route.md — what Rail Route does, from what its makers and players wrote

Written 2026-11-23 for `PLAN-railroute.md`.
Method: Rail Route (Bitrich.info, Steam app 1124180) is not installed on this machine, and it was not run, decompiled or opened. Rows RR-01 to RR-29 come from text its developer or its players published; section H (RR-30 to RR-43) comes from the developer's press-kit screenshots. The text was fetched on 2026-11-23 with the `obscura` CLI: the 12 itch.io devlog posts (2019 to 2021), the itch.io game page, the official homepage, and 15 pages of the fan wiki through its API. Steam's store and community pages did not answer from this network (timeouts), and steamdb.info answers automated reads with a browser check, so the Steam-era patch notes (2021 to 2025) were not read; the rows that rest on them come from web-search excerpts only and are marked `unconfirmed`. The wiki's two modding pages ("Decompiling and using Harmony", "Making your first mod") were not read: this ledger records what the game does, not how its code is built.

**Nothing here is a railway fact.** These rows describe a game. `PLAN-railroute.md` uses them as design precedent; any rule cabin takes from them still needs its own row in a railway ledger, or an `assumed` tag.

## Sources

| ID | Document | Status |
|---|---|---|
| `DEV-0.6` | itch.io devlog "Rail Route 0.6 Now Available On itch.io", Aug 2019 | Read. `primary`: the developer's own words |
| `DEV-FB` | itch.io devlog "How was your experience with Rail Route?", Aug 2019, with its player comments | Read. Post `primary`; comments `forum` |
| `DEV-0.7` | itch.io devlog "The Level Editor", version 0.7.5, 1 Oct 2019, with changelog | Read. `primary` |
| `DEV-0.8` | itch.io devlog "Rail Route: The Levels Update", version 0.8.3, 16 Dec 2019 | Read. `primary` |
| `DEV-0.9` | itch.io devlog "Rail Route - graphics, tunnels and more", version 0.9.7, 22 Jun 2020, with changelog | Read. `primary` |
| `DEV-0.10` | itch.io devlog "A Train Dispatcher Simulator - Update 0.10", version 0.10.8, 19 Oct 2020 | Read. `primary` |
| `DEV-0.11` | itch.io devlog "DEMO: the last alpha update", 18 Mar 2021, with changelog | Read. `primary` |
| `DEV-0.12` | itch.io devlog "Demo version 0.12", 7 Apr 2021, with changelog | Read. `primary` |
| `DEV-EA` | itch.io devlog announcing Early Access on 23 Jun 2021 | Read. `primary` |
| `ITCH` | itch.io game page, `bitrich.itch.io/railroute` | Read. `primary`. Lists "Made with Unity" |
| `HOME` | Official homepage, `railroute.bitrich.info`, page dated 2025-04-10 | Read. `primary`, marketing copy |
| `W-GUIDE` | Fan wiki, "How to play guide for Rail Route", last edit 2022-08-28 | Read. `secondary` |
| `W-ROUTE` | Fan wiki, "Routing", last edit 2024-03-05 | Read. `secondary` |
| `W-AUTO` | Fan wiki, "Automation", last edit 2022-05-08 | Read. `secondary` |
| `W-CONTRACT` | Fan wiki, "Contracts", last edit 2022-11-26 | Read. `secondary` |
| `W-SCORED` | Fan wiki, "Scored Levels", last edit 2021-01-30 | Read. `secondary`, and older than the 0.12 changelog |
| `W-FREE` | Fan wiki, "Freeplay Levels", last edit 2021-01-30 | Read. `secondary` |
| `SEARCH` | Web-search result excerpts of Steam patch notes, press releases and reviews | **Not opened.** Each row that cites it is `unconfirmed` |

**How to read Conf.** `primary`: the developer wrote it. `secondary`: the fan wiki, which can lag the game; its last-edit date is in the source table. `forum`: a player comment. `unconfirmed`: a search excerpt only.

---

## A. What the game is

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-01 | A 2D dispatching game: "a management & tycoon game based on railroad dispatching", made with Unity, by two developers in 2019. Alpha on itch.io from version 0.6 (Aug 2019), Steam Early Access on 23 Jun 2021. | `ITCH`, `DEV-FB` ("me and Michal, devs"), `DEV-EA` | primary |
| RR-02 | Three modes. **Timetable** (Scored Maps on the itch.io page): "puzzle levels with a pre-set train schedule and track layout. Your one and only goal is to get each train to their destinations all on-time"; "Hand-made timetables – famous and imaginary junctions". **Endless**: build track, accept contracts, unlock upgrades, automate. **Rush Hour**: "wave after wave of intense dispatching challenges". | `ITCH`, `HOME` | primary |
| RR-03 | The Timetable job, in the wiki's words: "accept trains onto the route and then set the switches and signals so that trains enter the map, arrive at the right platform on time and depart on time. This can mean leaving it to the last minute to set a route because a faster train is coming through!" | `W-GUIDE` | secondary |
| RR-04 | Left Early Access with version 1.0 on 22 Feb 2024. | `SEARCH` (gamedeveloper.com press release excerpt) | unconfirmed |

## B. Controls

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-05 | A train waiting at a boundary station shows a round icon over the station name; you click the icon, then the platform. "Only available platforms will be highlighted." A later changelog adds a "Hint over unavailable tracks on the platform select component". | `W-GUIDE`; `DEV-0.11` | secondary; primary |
| RR-06 | Manual signals: set each switch, then clear the signal; "only your focus can avoid collisions"; right-click puts the signal back. Ctrl-click on a section offers FORCE CLEAR, section by section. | `W-ROUTE` | secondary |
| RR-07 | Automatic signals: clicking one marks every reachable "next hop" in orange; the route takes "the shortest clear path"; "you can use the mousewheel to rotate through the possible options". They set only when the whole section is clear, so they cannot collide. | `W-ROUTE` | secondary |
| RR-08 | From 0.12, left button clears a signal and right button puts it back: "signal green with left mouse button, signal red with right mouse button". | `DEV-0.12` | primary |
| RR-09 | Fast-forward exists from the first public alpha: a 2019 player asks for "another level of fast forward", and the wiki's scoring page says "if you speed up time". "Time starts according first train in the timetable" (0.9.7), so a map never opens on an empty wait. From 0.11 the simulation runs at a fixed 50 updates per second. | `DEV-FB`, `W-SCORED`, `DEV-0.9`, `DEV-0.11` | primary |

## C. Scoring

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-10 | Timetable scoring as the wiki gave it in Jan 2021: a train earns up to 10 points at a station; 2 points off for each minute late; 1 point off on a wrong platform; then a time bonus for finishing the level fast, and "if you speed up time, it'll count towards the score". | `W-SCORED` | secondary |
| RR-11 | Three months later the developer changed it: "Penalties for delay halved", "Penalty cap on 10min instead of 60min", and "Final score does not take time score". So one very late train stopped swamping a level, and fast-forward stopped buying score. | `DEV-0.12` | primary |
| RR-12 | "Some trains will deduct points for stopping at a signal" in Timetable maps. | `W-GUIDE` | secondary |
| RR-13 | Endless mode pays in money and points: a completed train gives a research point "unless it was delayed. Wrong platforms do not revoke your research point." InterCity trains are fined per minute late; freight is never fined. | `W-GUIDE`, `W-CONTRACT` | secondary |
| RR-14 | Endless maps gained stars for throughput goals, and the score panel "now shows successfully handled trains per cycle" (Update 16). | `SEARCH` | unconfirmed |

## D. The interface

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-15 | In Endless mode the dispatcher's interface is itself unlocked with points: "Smart sort — sort trains in the overview", "Next station — adds next station to the overview", "Alert highlight and sounds — visual and sound alerts to trains needing attention", "Train focusser — adds a button to jump to train location", "Train Labels — next station, time to departure and coloured labels". | `W-GUIDE` § Research | secondary |
| RR-16 | The 0.11 changelog adds the overview panel, "Highlighting important trains in the overview panel", "Train label colors based on the action required", "Train label with the destination", and "Train name can be clicked to center the camera". | `DEV-0.11` | primary |
| RR-17 | A per-station timeline: "Station timeline opens in full window upon click" (0.9.7); "Improved timeline mouse hover - train is highligted on the board" (0.12). | `DEV-0.9`, `DEV-0.12` | primary |
| RR-18 | Teaching: the 0.8.3 tutorial covers "manual signals, stations, manual switches, reversing and auto signals", in that order; 0.11 adds "Highlight UI items in the tutorial"; 0.12 adds Wakefield, a "Small timetable map for the absolute beginners". | `DEV-0.8`, `DEV-0.11`, `DEV-0.12` | primary |

## E. Automation

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-19 | 0.9.7 added a routing queue on each automatic signal: a request that cannot be set now waits, and "Once one of the routes is possible, it is created automatically"; the count shows on the signal. A "perpetual route" recreates itself whenever possible. | `DEV-0.9` | primary |
| RR-20 | 0.10 rebuilt automation around sensors on the track: "As the train passes, the sensor reads the current destination of the train and instructs the signal accordingly." The wiki lists routing sensors (by next station, with an "Others To" fallback), arrival sensors (any free platform of one station) and departure sensors (which also reverse a train). | `DEV-0.10`; `W-AUTO` | primary; secondary |
| RR-21 | Auto-accept lets trains in whenever their platform is free. The wiki warns it "can easily penalize you", and its advice for a clogged map is to "turn this off at the boundary station, giving you time and space to sort out the trains already on the map". | `W-AUTO` | secondary |
| RR-22 | A developer post of March 2024 discarded the Routing Queue: a working setup ran "until a random conflict causes the automation to misfire"; afterwards automation fires only "if the train heads towards the Signal when the signal is reachable from the sensor". | `SEARCH` | unconfirmed |
| RR-23 | The players' summary of the arc: "Starts manual, but evolves into a smoothly running automated network." | `HOME` (a quoted player review) | forum |

## F. Traffic

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-24 | Each train carries a timetable: entry, booked platform, arrival and departure times, and its next station. Trains "often have specific platform requirements"; routing sensors act on the next scheduled station, "not the ultimate destination". | `W-GUIDE`, `W-AUTO`, `W-CONTRACT` | secondary |
| RR-25 | Train kinds differ by what they cost you: freight "blocking platforms for a long time", InterCity "needs to be fast and on-time", commuter trains stop at every station they are routed through. | `DEV-0.10`, `W-CONTRACT` | primary; secondary |
| RR-26 | Platform and time changes are unlocks: a contract's platform can be changed, and its times shifted by up to 15 minutes a step. | `DEV-0.7`, `W-CONTRACT` | primary; secondary |

## G. What players said

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-27 | The first public alpha's most detailed player report: the text was too small; "There's a lot of waiting around and I'm not quite sure why (Not 'I don't understand' but 'The game doesn't tell me')"; "I'm not entirely sure how many trains I have. Could use a train list"; and, if the waits are for realism, "I could use another level of fast forward". The developer answered that every point would be addressed. | `DEV-FB` comments, 2019 | forum |
| RR-28 | Reviews call the pacing slow and some mechanics poorly explained. | `SEARCH` (gameindustry.com review and a review aggregator) | unconfirmed |
| RR-29 | 1,937 Steam reviews, "Very Positive", and "2000+ Community-Made Maps" on 2025-04-10. | `HOME` | primary, marketing |

## H. The screen, from the press-kit screenshots

Added 2026-11-23, same day. Source `PRESS`: the 20 screenshots on the official press page (`railroute.bitrich.info/press/`, files under `railroute.eu/wp-content/uploads/2024/01/`, 2560 × 1440). One shows build `1.19.2` in its corner. I viewed each at full size, by region. **The pictures are `primary`; what an icon means is my reading of them**, so each row says "seen" for what is on screen and "read as" for a meaning nobody wrote down. The images stay in the session scratchpad and are not copied into this repo.

| ID | Claim | Source | Conf |
|---|---|---|---|
| RR-30 | **Layout.** One full-screen map. Top centre: four plain counters (money, stars, green points, red points). Top right: help and menu. Bottom left: three mode buttons (build, automation, contracts). Bottom centre: the clock. Bottom edge: one context bar that shows either "Upcoming trains" or the selected train or contract. Station timelines float at the left edge. Nothing else is fixed on screen. | `PRESS` s1, s6, s13 | seen |
| RR-31 | **The clock** is a box with large hours:minutes and small seconds, and a row of five buttons under it: pause, play, 3X, 10X, 25X. The active one has a yellow outline. | `PRESS` s1, s14 | seen |
| RR-32 | **A train label** sits under the train and reads, in one line: a direction arrow, the number, the next station, a platform glyph with the platform number, and a time (for example "▶ Com1549 · Bridgeton · 3 · 20:56"). A train that turns round into another working adds a recycle glyph. Label text takes the colour of the next station. | `PRESS` s1, s13, s14 | seen; colour rule read as |
| RR-33 | **Station identity is colour.** Each station's nameplate has its own fill (grey, blue, purple, teal, yellow, red), and a train's cars and label take the colour of the station it goes to next. At a glance you read where each train is heading. This is the "Colour coded stations" interface unlock (RR-15). | `PRESS` s1, s6, s13; `W-GUIDE` | seen; read as |
| RR-34 | **Waiting trains show at the station**, not in a list: beside each boundary nameplate sits a row of small chevron tiles, green or red, single or double. The contracts table uses the same tiles in its Type column. | `PRESS` s1, s7, s13 | seen; "one tile per waiting train, coloured by its point type" is read as |
| RR-35 | **The station timeline** is a floating panel per station: platforms down the side, about 40 minutes across with 10-minute ticks, a white "now" line with the time in a bubble, and each train as a grey pill. The selected train's pill is yellow. Platform rows run in the map's order, not by number (Wilson Station: 7, 5, 3, 1, 2, 4, 6, 8). Each panel has help, settings, close and pin controls. | `PRESS` s13, s18; `DEV-0.9`, `DEV-0.12` | seen |
| RR-36 | **Editing a schedule shows the timeline beside the choice.** For each stop: the station, its platform buttons (1, 2, 3, or a dropdown), a shuffle button, arrival and departure with − and + steppers, and that station's timeline with the train's slot in green and other trains in grey. A clash shows as an orange pill. You choose a platform while you see its occupancy. | `PRESS` s8, s9 | seen; "orange is a clash" read as |
| RR-37 | **A selected train draws its itinerary on the map**: a flag on each stop, tilted so the flags do not overlap, each giving the station, the platform and the time or "passing"; under them a strip of dots for the legs, with the turnaround time ("25 min"). | `PRESS` s14, s18 | seen |
| RR-38 | **The train bar** (bottom, when a train is selected): number and length, speed as "30 / 160 km/h", a status in words ("Waiting for next leg"), buttons for stop, reverse, timetable, focus and coupling, then its stops as station chips with times, and its next working. | `PRESS` s14 | seen |
| RR-39 | **Upcoming trains** (bottom bar, default): one card per train due next, each with the number, the due time, and a chip with the entry station and platform. | `PRESS` s1, s6, s13 | seen |
| RR-40 | **Warnings sit on the item at risk.** In the active-contract bar a stop whose time is at risk gets an orange triangle and an orange time; the contracts table has an "Improvement" column with a red mark. A search excerpt of a patch note says the same: "Active Contracts indicate if schedule should be optimized - either for higher rewards or to prevent delays". | `PRESS` s7, s9; `SEARCH` | seen; patch note unconfirmed |
| RR-41 | **Rules are printed next to the thing they price.** An open contract row reads "Delay penalization: 50 PER MINUTE · Wrong platform penalization: 50 · Reject penalization: 0". The table sorts and filters by number, from, via and to. | `PRESS` s7 | seen |
| RR-42 | **Look.** Dark navy ground with a faint dotted pattern for map edges; track as light grey lines with a soft glow; a set route green; occupied track a red glow behind the train; signals as outlined triangles (automatic) and half-discs (manual); yellow for selection and the active control; condensed capitals for station names; small glyphs on the track for platforms ("="), sensors and reversals. | `PRESS` all | seen |
| RR-43 | **Teaching.** The main menu has four tabs: Rush Hour, Endless, Timetable, Tutorials. Tutorials holds a story campaign and one card per mechanic, each card a single paragraph with its key terms in yellow. | `PRESS` s17 | seen |
