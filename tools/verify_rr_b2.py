"""Rail Route slice B2 (PLAN-railroute.md): exits greyed before the click.

Accepts a train on seed 1, routes it to its Home, sets one route by a click
on an exit button, chooses the Home again from the rack and checks that:
- every other exit whose route the interlocking would refuse is greyed
  (class `refused`) and prints its reason in `data-why`;
- the greyed button is still enabled, and a click on it puts the same
  reason in the status line (the same function decided both);
- the set route is not greyed, and a greyed exit is not shown for an
  exit that a click would set.

Usage: python3 tools/verify_rr_b2.py <scratch folder>
Exits 0 only if every check passed.
"""
from __future__ import annotations

import pathlib
import sys

from playwright.sync_api import sync_playwright

PAGE = (pathlib.Path(__file__).resolve().parents[1] / "dist" / "index.html").as_uri()
OUT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
OUT.mkdir(parents=True, exist_ok=True)
results: list[tuple[bool, str]] = []


def check(ok, what):
    results.append((bool(ok), what))
    print(("PASS " if ok else "FAIL ") + what, flush=True)


def app(pg, expr):
    return pg.evaluate(f"(() => {{ const a = CABIN.app; return {expr}; }})()")


def frames(pg, n=3):
    pg.evaluate(f"new Promise(r => {{ let k = {n}; const f = () => --k ? requestAnimationFrame(f) : r(); requestAnimationFrame(f); }})")


def rack(pg):
    return [r.split("\t") for r in app(pg, "a.rack()")]


def main():
    with sync_playwright() as pw:
        b = pw.chromium.launch()
        pg = b.new_context(viewport={"width": 1920, "height": 1080}, color_scheme="dark").new_page()
        errs = []
        pg.on("pageerror", lambda e: errs.append("PAGEERROR " + str(e)))
        pg.on("console", lambda m: m.type == "error" and errs.append(m.text))
        pg.goto(PAGE + "?seed=1")
        pg.wait_for_timeout(600)
        pg.keyboard.press("Space")
        offer = next(r for r in rack(pg) if r[4] == "accept")
        pg.locator(f'.bay .row[data-key="{offer[1]}"] button:not(.show)').click()
        tid = next(r[1] for r in rack(pg) if r[1].startswith("t"))
        t = 0
        while t < 600 and "needs a route" not in next((r[3] for r in rack(pg) if r[1] == tid), ""):
            app(pg, "a.skip(5)")
            t += 5
        frames(pg)
        pg.locator(f'.bay .row[data-key="{tid}"] button:not(.show)').click()
        frames(pg)
        before = pg.locator("#exits button")
        n = before.count()
        check(n >= 2, f"the Home offers {n} exits")
        check(pg.locator("#exits button.refused").count() == 0, "with nothing set, no exit is greyed")
        first = pg.locator("#exits button").first
        name0 = first.inner_text()
        first.click()
        frames(pg)
        # Choose the Home again: the set route stays, the rest conflict with it.
        pg.locator(f'.bay .row[data-key="{tid}"] button:not(.show)').click()
        frames(pg)
        rows = [r.split("\t") for r in app(pg, "a.exits()")]
        btns = pg.locator("#exits button")
        check(any(r[2] == "1" for r in rows), f"{name0} is set and shown as set")
        grey = pg.locator("#exits button.refused")
        check(grey.count() == sum(1 for r in rows if r[3]) and grey.count() >= 1,
              f"{grey.count()} of {len(rows)} exits greyed, matching the rows the sim marked refused")
        setb = pg.locator("#exits button.set")
        check(setb.count() == 1 and "refused" not in (setb.get_attribute("class") or ""), "the set route is not greyed")
        g = grey.first
        why = g.get_attribute("data-why")
        check(bool(why), f"a greyed exit prints its reason before the click: '{why}'")
        check(g.is_enabled(), "a greyed exit is still enabled")
        pg.screenshot(path=str(OUT / "rr_b2_greyed.png"))
        g.click()
        frames(pg)
        msg = pg.locator("#msg").inner_text()
        cls = pg.locator("#msg").get_attribute("class") or ""
        check("refused" in cls and why in msg, f"clicking it gives the same reason in the status line: '{msg}'")
        check(not errs, f"no console error {errs[:3]}")
        b.close()
    bad = [w for ok, w in results if not ok]
    print(f"\n{len(results) - len(bad)} passed, {len(bad)} failed")
    sys.exit(1 if bad else 0)


main()
