# Task 4.4: The clear card: shape and bend

**Plan review needed:** yes

## Goal
A new crate `glass/card` draws the clear card: a pane with squircle corners that
bends what is behind its rim and splits the colours there. It has no light and no
shadow yet, so it looks the same on a light and a dark page.

## Context
Read the stage `README.md`, above all "Where the card lives", "The reach", "The
values" and "Notices". Tasks 4.2 and 4.3 made the shader, values and reach work.

The source is `engine.ts` in `../liquid-glass/src/components/liquid-glass/`
(only read it): `tabProfile` (line 1147), `squircleTurn` and `squircle` (1301 to
1331), and the block after `if (faced && faceShare > 0.0` (from 1768).

**All lengths below are logical pixels.** `px` is one device pixel, so `1 / scale`.
`p` is the place measured from the centre of the glass, `h` half its size, `m` the
smaller of the two halves, and `d` the distance to the edge, negative inside.

### Shape
The distance `d(p)`, with corner radius `r`, at most `m`:

1. `q = |p| - h + r` and `edge = max(q.x, q.y) - r`.
2. `s = clamp(h / r - 1, 0, 0.8125)` for each axis. If `|q| < 1e-4`,
   `q.y < -s.y q.x` or `q.x < -s.x q.y`, the distance is `edge`.
3. Otherwise `phi = atan2(q.y, q.x)`. Above 45 degrees use `s.x` and `phi`, else
   `s.y` and `90° - phi`. The function `squircleTurn` in the source gives the
   relative radius `t` and its slope.
4. The distance is `max((|q| - r t) / sqrt(1 + (slope / t)²), edge)`.

### Bend
| Step | Formula |
|---|---|
| Direction outwards, `n` | From `d` at half a pixel to each side, for x and y, normalised |
| Depth | `within = max(-d, 0)` |
| Profile | `profile(w, band) = 1 - sqrt(t (2 - t))` with `t = clamp(w / band)` |
| Shift | `pull = m × pullShare × profile(within, clamp(bezel, 1, m))` |
| Green | `sharp(p - n pull)` |
| Split | `parted = 0.22 × pull / (m × pullShare)` |
| Red and blue | at `p - n pull (1 - parted)` and at `p - n pull (1 + parted)` |
| Edge | `mask = 1 - smoothstep(-0.8 px, 0.8 px, d)` |

The result is `vec4(colour, 1) × mask`.

## Instructions
1. **Create `glass/card`** (package `glass-card`), not published. It uses only the
   public API of `gpui` and `glass-wgsl`. Add a file with the notices of the stage
   `README.md`, and say at the top of each WGSL file what it was ported from.

2. **Edges on whole device pixels.** GPUI rounds the edges of every rectangle it draws
   (`snap_bounds` in `window.rs`, half towards zero). Do the same with the glass, so that it
   lines up with a border or label. At 1.5x, a card of 145 px at 101 px runs from 151.5 to
   369, so it is drawn from 151 to 369. The room around it is a whole number of device
   pixels. The rounding function is not public, so repeat it in `glass/card`. The corners,
   the centre and all other lengths are not rounded.

3. **An API in Rust** that takes the bounds of the glass, the corner radius and the
   kind of card, and paints it. It turns them into bounds, reach, blur and values.
   Task 4.5 adds light and dark. Leave room for that.

4. **The values from the README go in one Rust table**, as constants with names. The
   shader gets the results, such as the bezel in pixels. Do not repeat a number in
   the WGSL, except in a formula of the source, such as `0.8`.

5. **The reach** as described in the README, in one function with its own tests. It
   uses the clip, so it needs `Window::content_mask()`.

6. **The order of the values** is written down once for Rust and WGSL, or a test
   checks that both agree.

7. **The calculation on the CPU** goes in the tests crate. Write it from this file,
   not from your WGSL.

8. **Report the compile time** of the shader in a release build.

## Out of scope
Light, hairline, shadow, and the colour on the rim (task 4.5). A tint, frost, and
anything adaptive. Translucent windows: the card returns alpha 1 inside the glass.

## Done when
- [ ] The card matches the CPU within 2 levels for every pixel, on text, on coloured
      pills and on lines of one pixel. Sizes: 144 × 144 with radius 32, 300 × 120
      with radius 28, 44 × 44 with radius 22, and 145 × 121 with radius 28 at an odd
      place, such as (101, 63). At 1x, 1.5x and 2x. The odd card is there for 1.5x: the
      others have no edge on half a pixel.
- [ ] At 1.5x, the edges of the odd card lie exactly on those of a GPUI rectangle with the same
      bounds. Along each straight side, `mask` is 0.91 in the first pixel inside that rectangle
      and 0.09 in the first one outside, the same on all four sides.
- [ ] Deeper than the bezel plus one pixel, the card is exactly the page.
- [ ] Outside the glass, more than one pixel from its edge, it is exactly the page.
- [ ] A card clipped to its lowest 10 px, and one clipped to a corner, equal the same
      part of the whole card exactly. So does a card half outside the window, but
      only where the whole card reads inside the window.
- [ ] Doubling the reach changes no pixel.
- [ ] The two sizes worked out in the README are a test.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the bend goes outwards;
  - red and blue are swapped;
  - round corners instead of a squircle;
  - the reach ignores the clip;
  - a value in device pixels is used as logical pixels;
  - the edges are not rounded.
- [ ] A search for `card`, `frost` and `hairline` in `crates/` finds nothing new.
- [ ] `cargo nextest run --locked -p glass-card -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP. `.github/workflows/glass.yml` runs `glass-card`
      too.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
