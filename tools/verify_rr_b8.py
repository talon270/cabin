"""Rail Route plan B8 verification: the berthing chart.

NDLS, seed 1, Normal, at 1920 x 1080 and at 1500 x 900. Checks, each by a
real gesture where one exists:
  rows    the chart has one row per platform, in the order the panel draws
          them (top of the panel first), and the rows run down the page
  bar     a train berthed by the player (Accept, Route, an exit) has a bar
          whose centre is on its platform's row, and whose outline runs to
          the end of its dwell
  hover   moving the pointer onto the bar changes the panel (the ring) and
          moving off restores it
  click   clicking the bar selects the train's Starter
  held    left past its dwell, the bar turns red and says held
  colours every bar is drawn in the VDU palette only: grey, white, red
  hide    Hide hides it, the choice survives a reload, and the command menu
          brings it back
  booked  in a Timetable shift a listed time is a dashed bar
  Both    no console error, no network request, no sideways scroll

Usage: python3 tools/verify_rr_b8.py <scratch folder>   (run ./build.sh first)
Exits 0 only if every check passed.
"""
from __future__ import annotations

import pathlib
import sys

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[1]
PAGE = (ROOT / "dist" / "index.html").as_uri()
OUT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
OUT.mkdir(parents=True, exist_ok=True)
results: list[tuple[bool, str]] = []

GREY, WHITE, RED = "rgb(106, 106, 112)", "rgb(255, 255, 255)", "rgb(229, 72, 77)"


def check(ok: bool, what: str) -> None:
    results.append((bool(ok), what))
    print(("PASS " if ok else "FAIL ") + what, flush=True)


def app(pg, expr: str):
    return pg.evaluate(f"(() => {{ const a = CABIN.app; return {expr}; }})()")


def frames(pg) -> None:
    pg.evaluate("new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")


def rack(pg) -> list[list[str]]:
    return [r.split("\t") for r in app(pg, "a.rack()")]


def berth_a_train(pg) -> str:
    """Accept the first offer, route it to a platform by clicking, and run
    until it stands at the platform. Returns the train's rack key."""
    offer = next(r for r in rack(pg) if r[4] == "accept")
    pg.locator(f'.bay .row[data-key="{offer[1]}"] button:has-text("Accept")').click()
    tid = next(r[1] for r in rack(pg) if r[1].startswith("t"))
    for _ in range(200):
        if "needs a route" in next((r[3] for r in rack(pg) if r[1] == tid), ""):
            break
        app(pg, "a.skip(5)")
    frames(pg)
    pg.locator(f'.bay .row[data-key="{tid}"] button:has-text("Route")').click()
    frames(pg)
    exits = pg.locator("#exits button:not(.refused)")
    target = next(exits.nth(i) for i in range(exits.count()) if exits.nth(i).inner_text().strip().startswith("P"))
    target.click()
    for _ in range(200):
        if any(r[1] == tid and r[0] == "platform" for r in rack(pg)):
            break
        app(pg, "a.skip(5)")
    frames(pg)
    return tid


def run(b, w: int, h: int) -> None:
    tag = f"{w}px"
    ctx = b.new_context(viewport={"width": w, "height": h})
    pg = ctx.new_page()
    errs: list[str] = []
    reqs: list[str] = []
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: m.type == "error" and errs.append(m.text))
    pg.on("request", lambda r: reqs.append(r.url))
    pg.goto(PAGE + "?mode=normal&seed=1")
    pg.wait_for_timeout(700)
    pg.keyboard.press("Space")
    frames(pg)

    # ---- rows ----------------------------------------------------------------
    order = app(pg, "a.berth_platforms()")
    labels = pg.locator("#chartsvg .plat")
    shown = [labels.nth(i).get_attribute("data-plat") for i in range(labels.count())]
    check(pg.locator("#chart").is_visible(), f"{tag}: the chart is shown")
    check(shown == order and len(order) == app(pg, "a.platform_count()"), f"{tag}: one row per platform, in the sim's panel order: {order}")
    ys = [labels.nth(i).bounding_box()["y"] for i in range(labels.count())]
    check(all(a < b for a, b in zip(ys, ys[1:])), f"{tag}: the rows run down the page")
    names = app(pg, "a.platform_names()")
    panel_y = {names[i]: app(pg, f"a.platform_screen({i})")[1] for i in range(len(names))}
    py = [panel_y[n] for n in order]
    check(all(a <= b + 0.5 for a, b in zip(py, py[1:])), f"{tag}: the chart's order is the panel's, top to bottom (panel y {[round(v) for v in py]})")

    # ---- a berthed train -----------------------------------------------------
    tid = berth_a_train(pg)
    app(pg, "a.set_paused(true)")
    frames(pg)
    bar = pg.locator(f'#chartsvg .bar[data-key="{tid}"]')
    check(bar.count() == 1, f"{tag}: the berthed train {tid} has one bar")
    plat = bar.get_attribute("data-plat")
    state = bar.get_attribute("data-state")
    row = pg.locator(f'#chartsvg .plat[data-plat="{plat}"]').bounding_box()
    box = bar.bounding_box()
    dy = (box["y"] + box["height"] / 2) - (row["y"] + row["height"] / 2)
    check(abs(dy) < 6, f"{tag}: its bar sits on the row of P{plat} (centre {dy:+.1f} px from the label's)")
    sv = pg.locator(f'#chartsvg .bar[data-key="{tid}"] .solid').bounding_box()
    dw = pg.locator(f'#chartsvg .bar[data-key="{tid}"] .dwell')
    nowx = pg.locator("#chartsvg .now").bounding_box()["x"]
    check(state == "berthed" and sv["x"] + sv["width"] <= nowx + 3, f"{tag}: state {state}; the solid part ends at the now line")
    check(dw.evaluate("e => e.style.display") != "none" and dw.bounding_box()["x"] >= nowx - 3, f"{tag}: the outline runs on from the now line to the end of the dwell")
    pg.screenshot(path=str(OUT / f"rr-b8-{tag}-berthed.png"))

    # ---- hover and click -------------------------------------------------------
    canvas = pg.locator("#map")
    # The panel blinks something even when paused, so one snapshot is not a
    # state: take 12 frames and compare the sets. The ring is present when
    # no hovered frame matches any unhovered one, and gone when every frame
    # after leaving does.
    def frames_seen(n: int = 12) -> set[str]:
        out = set()
        for _ in range(n):
            frames(pg)
            out.add(canvas.evaluate("c => c.toDataURL()"))
        return out

    pg.mouse.move(5, 5)
    base = frames_seen()
    cx, cy = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
    pg.mouse.move(cx, cy)
    check(not (frames_seen() & base), f"{tag}: hovering the bar rings the train on the panel")
    pg.mouse.move(5, 5)
    check(frames_seen() <= base, f"{tag}: moving off the bar clears the ring")
    pg.mouse.move(cx, cy)
    pg.mouse.down()
    pg.mouse.up()
    frames(pg)
    starter = bar.get_attribute("data-starter")
    check(app(pg, "a.selected()") == starter and starter != "", f"{tag}: clicking the bar selects the train's Starter ({starter})")
    check("sel" in (bar.get_attribute("class") or "") and pg.locator(f'#chartsvg .bar[data-key="{tid}"] .solid').evaluate("e => getComputedStyle(e).fill") == WHITE,
          f"{tag}: the selected train's bar is white")

    # ---- held past its dwell ---------------------------------------------------
    for _ in range(400):
        if pg.locator(f'#chartsvg .bar[data-key="{tid}"]').get_attribute("data-state") == "held":
            break
        app(pg, "a.skip(10)")
        frames(pg)
    pg.keyboard.press("Escape")
    frames(pg)
    hb = pg.locator(f'#chartsvg .bar[data-key="{tid}"]')
    over = hb.locator(".over")
    check(hb.get_attribute("data-state") == "held" and over.evaluate("e => getComputedStyle(e).fill") == RED and over.evaluate("e => e.style.display") != "none",
          f"{tag}: left past its dwell, the bar turns red")
    pg.screenshot(path=str(OUT / f"rr-b8-{tag}-held.png"))

    # ---- palette ---------------------------------------------------------------
    paints = pg.evaluate("""[...document.querySelectorAll('#chartsvg .bar rect')].filter(e => e.style.display !== 'none').flatMap(e => {
        const c = getComputedStyle(e); return [c.fill, c.stroke].filter(v => v !== 'none'); })""")
    odd = sorted({p for p in paints if p not in (GREY, WHITE, RED)})
    check(not odd, f"{tag}: every bar paint is VDU grey, white or red; others: {odd}")

    # ---- layout ----------------------------------------------------------------
    wide = pg.evaluate("document.documentElement.scrollWidth - innerWidth")
    svg = pg.locator("#chartsvg").bounding_box()
    rackbox = pg.locator("aside.rack").bounding_box()
    check(wide <= 0 and svg["x"] + svg["width"] <= rackbox["x"] + rackbox["width"] + 1, f"{tag}: no sideways scroll; the chart is {svg['width']:.0f} px wide inside the rack")
    small = pg.evaluate("[...document.querySelectorAll('#chart button')].filter(b => b.getBoundingClientRect().height < 32).length")
    check(small == 0, f"{tag}: the chart's button is at least 32 px high")

    # ---- hide, keep, bring back --------------------------------------------------
    pg.locator("#charthide").click()
    frames(pg)
    check(not pg.locator("#chart").is_visible(), f"{tag}: Hide hides the chart")
    pg.reload()
    pg.wait_for_timeout(700)
    check(not pg.locator("#chart").is_visible(), f"{tag}: the choice survives a reload")
    pg.keyboard.press("Control+k")
    pg.keyboard.type("berthing")
    pg.keyboard.press("Enter")
    frames(pg)
    check(pg.locator("#chart").is_visible(), f"{tag}: the command menu brings it back")

    # ---- a Timetable booking ---------------------------------------------------
    pg.goto(PAGE + "?mode=timetable&seed=1")
    pg.wait_for_timeout(700)
    frames(pg)
    booked = pg.locator("#chartsvg .bar.booked")
    n = booked.count()
    dash = booked.first.locator(".dwell").evaluate("e => getComputedStyle(e).strokeDasharray") if n else ""
    check(n >= 1 and dash not in ("", "none"), f"{tag}: Timetable shows {n} booked bar(s), dashed ({dash})")
    pg.screenshot(path=str(OUT / f"rr-b8-{tag}-booked.png"))
    check(not errs, f"{tag}: no console error: {errs[:2]}")
    check(all(r.startswith("file://") or r.startswith("data:") for r in reqs), f"{tag}: no network request ({len(reqs)} requests)")
    ctx.close()


with sync_playwright() as pw:
    b = pw.chromium.launch()
    run(b, 1920, 1080)
    run(b, 1500, 900)
    b.close()

failed = [w for ok, w in results if not ok]
print(f"RESULT {len(results) - len(failed)}/{len(results)} passed", flush=True)
sys.exit(1 if failed else 0)
