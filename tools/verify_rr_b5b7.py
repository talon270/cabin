"""Rail Route plan B5 and B7 verification: the rack by urgency, Show and
hover, and the Next due line.

NDLS, seed 1, Normal. Checks, each by a real gesture where one exists:
  B7  the Next due line names three trains with a time and a portal; run
      to the first one's time and it is in the rack as an offer, and the
      line has moved on.
  B5  with a train held at a red signal and an offer both present, the held
      train is the first row; across the whole run the rack never breaks the
      order held, offers, dwells, the rest, nor offers longest-waiting
      first, nor dwells least-left first; hovering a row changes the panel
      and leaving it restores it; Show on an offer brings its portal to the
      centre of the panel; every new button is at least 44 px high.
  Both  no console error, no network request.

Usage: python3 tools/verify_rr_b5b7.py <scratch folder>   (run ./build.sh first)
Exits 0 only if every check passed.
"""
from __future__ import annotations

import pathlib
import re
import sys

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[1]
PAGE = (ROOT / "dist" / "index.html").as_uri()
OUT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
OUT.mkdir(parents=True, exist_ok=True)
results: list[tuple[bool, str]] = []


def check(ok: bool, what: str) -> None:
    results.append((bool(ok), what))
    print(("PASS " if ok else "FAIL ") + what, flush=True)


def app(pg, expr: str):
    return pg.evaluate(f"(() => {{ const a = CABIN.app; return {expr}; }})()")


def frames(pg) -> None:
    pg.evaluate("new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")


def rack(pg) -> list[list[str]]:
    return [r.split("\t") for r in app(pg, "a.rack()")]


def rank(f: list[str]) -> int:
    """The rack's order, read back from a row's text."""
    t = f[3]
    if "needs a route" in t or "route set" in t:
        return 0
    if t.startswith("offered at"):
        return 1
    if "dwell," in t:
        return 2
    return 3


def secs(text: str, pat: str) -> int:
    m = re.search(pat, text)
    return int(m.group(1)) * 60 + int(m.group(2)) if m else 0


def order_problem(rows: list[list[str]]) -> str:
    for a, b in zip(rows, rows[1:]):
        if rank(a) > rank(b):
            return f"{a[2]} ({a[3]}) before {b[2]} ({b[3]})"
        if rank(a) == rank(b) == 1 and secs(a[3], r"waiting (\d+):(\d+)") < secs(b[3], r"waiting (\d+):(\d+)"):
            return f"offer {a[2]} before the longer-waiting {b[2]}"
        if rank(a) == rank(b) == 2 and secs(a[3], r"dwell, (\d+):(\d+) left") > secs(b[3], r"dwell, (\d+):(\d+) left"):
            return f"dwell {a[2]} before the shorter {b[2]}"
    return ""


with sync_playwright() as pw:
    b = pw.chromium.launch()
    ctx = b.new_context(viewport={"width": 1920, "height": 1080})
    pg = ctx.new_page()
    errs: list[str] = []
    reqs: list[str] = []
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: m.type == "error" and errs.append(m.text))
    pg.on("request", lambda r: reqs.append(r.url))
    pg.goto(PAGE + "?mode=normal&seed=1")
    pg.wait_for_timeout(700)
    frames(pg)
    check(pg.text_content("#brand") == "Cabin · NDLS" and app(pg, "a.mode()") == "normal", "NDLS opens in Normal, seed 1")

    # ---- B7: Next due ------------------------------------------------------
    text = pg.text_content("#nextdue")
    items = re.findall(r"(\w+) (\d\d:\d\d) ([NS]\d)", text)
    check(len(items) == 3, f"the Next due line names three trains with a time and a portal: {text!r}")
    check([i[1] for i in items] == sorted(i[1] for i in items), "they are in time order")
    first = app(pg, "a.upcoming(1)[0]").split("\t")
    due_s = int(first[1])
    clock = int(app(pg, "a.clock_s()"))
    app(pg, f"a.skip({due_s - clock + 1})")
    frames(pg)
    names = [r[2] for r in rack(pg)]
    check(first[0] in names, f"{first[0]} falls due and is in the rack: {names}")
    after = pg.text_content("#nextdue")
    check(f"{first[0]} {items[0][1]} " not in after.split("·")[0], f"the line has moved on: {after!r}")

    # ---- B5: urgency order -------------------------------------------------
    bad: list[str] = []
    held_first = False
    saw_both = False
    for step in range(400):
        rows = rack(pg)
        p = order_problem(rows)
        if p:
            bad.append(f"step {step}: {p}")
        held = [r for r in rows if "needs a route" in r[3] and r[0] != "platform"]
        offers = [r for r in rows if r[4] == "accept"]
        if held and offers and not saw_both:
            saw_both = True
            held_first = rows[0] in held and "needs a route" in rows[0][3]
            first_row = rows[0]
            app(pg, "a.set_paused(true)")
            frames(pg)
            break
        if offers and not held:
            pg.locator(f'.bay .row[data-key="{offers[0][1]}"] button:has-text("Accept")').click()
        app(pg, "a.skip(15)")
        frames(pg)
    check(saw_both, "reached a state with a train held at a red signal and an offer waiting")
    check(held_first, f"the held train is the first row, ahead of the offer: {first_row[2] if saw_both else ''} {first_row[3] if saw_both else ''}")
    check(not bad, f"the rack never broke its order across the run: {bad[:2]}")

    # Hover: the panel changes under a row's pointer and returns when it leaves.
    canvas = pg.locator("#map")
    row = pg.locator(f'.bay .row[data-key="{first_row[1]}"]')
    snap = lambda: canvas.evaluate("c => c.toDataURL()")
    # The held train stands at a Home in the throat, off the default view:
    # Show brings it in, then the hover can ring it.
    row.locator("button.show").click()
    pg.wait_for_timeout(1800)
    # The click left the pointer on the row, which already rings its train.
    pg.mouse.move(5, 5)
    frames(pg)
    base = snap()
    row.hover()
    frames(pg)
    lit = snap()
    check(lit != base, "hovering the held train's row rings it on the panel")
    pg.mouse.move(5, 5)
    frames(pg)
    check(snap() == base, "moving off the row clears the ring")

    # Show: an offer's portal comes to the centre of the panel.
    offer = next((r for r in rack(pg) if r[4] == "accept"), None)
    if offer is None:
        app(pg, "a.set_paused(false)")
        for _ in range(60):
            app(pg, "a.skip(30)")
            frames(pg)
            offer = next((r for r in rack(pg) if r[4] == "accept"), None)
            if offer:
                break
        app(pg, "a.set_paused(true)")
    check(offer is not None, "an offer is in the rack to Show")
    portal = re.search(r"offered at (\w+),", offer[3]).group(1)
    box = canvas.bounding_box()
    # Drag the panel off first so the move is not the default view.
    pg.mouse.move(box["x"] + 300, box["y"] + 300)
    pg.mouse.down()
    pg.mouse.move(box["x"] + 100, box["y"] + 300, steps=6)
    pg.mouse.up()
    pg.locator(f'.bay .row[data-key="{offer[1]}"] button.show').click()
    pg.wait_for_timeout(1800)
    frames(pg)
    px, py = app(pg, f"a.portal_screen({portal!r})")
    cx, cy = box["width"] / 2, box["height"] / 2
    check(abs(px - cx) < 3 and abs(py - cy) < 3, f"Show brings portal {portal} to the panel centre: at ({px:.0f}, {py:.0f}), centre ({cx:.0f}, {cy:.0f})")

    # Targets, and the page's own health.
    small = pg.evaluate("[...document.querySelectorAll('.bay .row button')].filter(b => b.getBoundingClientRect().height < 44).length")
    check(small == 0, f"every rack button is at least 44 px high ({small} under)")
    check(not errs, f"no console error: {errs}")
    check(all(r.startswith("file://") or r.startswith("data:") for r in reqs), f"no network request ({len(reqs)} requests)")
    pg.screenshot(path=str(OUT / "rr-b5b7.png"))
    b.close()

failed = [w for ok, w in results if not ok]
print(f"RESULT {len(results) - len(failed)}/{len(results)} passed", flush=True)
sys.exit(1 if failed else 0)
