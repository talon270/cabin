"""B6 proof: speed changes game time, never score.

An idle seed-1 Light shift is run to its end at 1x and at 4x, the speed
picked with the real buttons. The loop calls the page's own `frame` with
100 ms steps (its cap) and no player input, so only the speed differs.
The three scored numbers must match. Also: key 2 sets 2x, and at 2x ten
100 ms frames advance the game clock 2.0 s (4.0 s at 4x, 1.0 s at 1x).
Usage: python3 tools/verify_speed.py   (build first). Exits 0 only on pass.
"""
import pathlib, sys
from playwright.sync_api import sync_playwright

PAGE = (pathlib.Path(__file__).resolve().parents[1] / "dist" / "index.html").as_uri()
URL = PAGE + "?station=ndls&mode=light&seed=1"
PAL = ["bg", "fg", "dim", "trk", "route", "occ", "desc", "asp-r", "asp-y", "asp-g"]
# Synchronous, so no animation frame of the page interleaves.
JS = """(pal) => { const a = CABIN.app; a.set_paused(false);
  const cs = getComputedStyle(document.documentElement);
  const col = pal.map(k => cs.getPropertyValue('--' + k).trim());
  const t0 = a.game_s(); for (let i = 0; i < 10; i++) a.frame(100, 1, true, col);
  const dt = a.game_s() - t0; let n = 10;
  while (a.score()[3] !== 1 && n++ < 400000) a.frame(100, 1, true, col);
  return { dt10: dt, frames: n, score: a.score().slice(0, 3), game_s: a.game_s() }; }"""
errs, ok, res = [], True, {}
with sync_playwright() as pw:
    b = pw.chromium.launch(); pg = b.new_page(viewport={"width": 1920, "height": 1080})
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: m.type == "error" and errs.append(m.text))
    for sp in (1, 4):
        pg.goto(URL); pg.wait_for_timeout(900)
        pg.click(f'[data-speed="{sp}"]')
        pg.evaluate("CABIN.app.set_paused(true)")  # the page's own loop stands still
        print(f"{sp}x: speed field {pg.inner_text('#speed')!r}, button pressed",
              pg.get_attribute(f'[data-speed="{sp}"]', "aria-pressed"))
        res[sp] = pg.evaluate(JS, PAL); print(f"{sp}x:", res[sp])
    pg.goto(URL); pg.wait_for_timeout(900)
    pg.keyboard.press("2")
    f2 = pg.inner_text("#speed"); pg.evaluate("CABIN.app.set_paused(true)")
    pr = pg.evaluate("""() => { const a = CABIN.app; a.set_paused(false);
      const t0 = a.game_s(); for (let i = 0; i < 10; i++) a.frame(100, 1, true, ['#000','#fff','#888','#444','#fff','#f00','#fff','#f00','#ff0','#0f0']);
      return a.game_s() - t0; }""")
    print("key 2: speed field", repr(f2), "| 10 x 100 ms at 2x ->", pr, "game s")
    b.close()
checks = [
    (res[1]["score"] == res[4]["score"], "score 1x == 4x"),
    (abs(res[1]["dt10"] - 1.0) < 0.01 and abs(res[4]["dt10"] - 4.0) < 0.01 and abs(pr - 2.0) < 0.01, "clock rate 1x/2x/4x"),
    (f2 == "x2", "key 2 shows x2"),
    (not errs, "no console errors"),
]
for c, w in checks: print("PASS" if c else "FAIL", w); ok &= c
print("errors:", errs); sys.exit(0 if ok else 1)
