# Task 4.5: The clear card: light, shadow, and the example window

**Plan review needed:** yes

## Goal
The clear card is complete, on a light and a dark page: light on its rim, a thin
dark line around it, a shadow, and colours that spill onto the rim. The person
compares it with the demo.

## Context
Read the stage `README.md` and task 4.4. In `engine.ts`: `faceCover` to
`faceHairline` (lines 1151 to 1188), the colour on the rim in `faceGlass` (from the
comment "Colour brighter than what is under the rim"), and the shadow (the block with
`uFaceCast`).

Names are as in task 4.4. `luma(c)` is `0.2126 r + 0.7152 g + 0.0722 b`.

### Helpers
- `cover(d) = 1 - smoothstep(-0.8 px, 0.8 px, d)`
- `line(d, w) = max((7 cover(d - 0.173 w) + 7 cover(d - 0.827 w) + 16 cover(d - 0.5 w)) / 30 - cover(d), 0)`
- `gaussEdge(x)`: 0 far below 0, 1 far above it. Take the formula from `faceEdge`.

### Light, for `d > -18`
With `depth = max(-d, 0)` and `facing = -n.y` (the light comes from straight above):

1. `bump` is `smoothstep(0, 7, depth)` up to a depth of 7, and
   `1 - smoothstep(7, 18, depth)` after that.
2. `c = c × (1 - 0.019 (max(facing, 0) bump + (1 - |facing|)(1 - smoothstep(5, 17, depth))))`
3. `lit = |facing³|`
4. `c = c + (1 - c) × sheen × lit × max(1 - depth / 6, 0)`
5. `c = min(c + shine × lit × line(-d, 1.02) / max(cover(d), 1e-4), 1)`

### Colour on the rim, for clear glass, where `depth < reach`
`reach = min(5, 0.6 m)`, `wash = 1 - depth / reach`, `e = p - n d` (the nearest place on
the edge), `ray = 60 n` and `side = 0.1 × (-ray.y, ray.x)`.

1. `near` is a sum of five sharp reads:

   | Weight | Place |
   |---:|---|
   | 0.24 | `e + 0.24 ray - side` |
   | 0.22 | `e + 0.4 ray + side` |
   | 0.2 | `e + 0.57 ray` |
   | 0.18 | `e + 0.76 ray - side` |
   | 0.16 | `e + 0.98 ray + side` |

2. `hue` is the largest minus the smallest channel of `near`. Stop at 0.008 or less.
3. `delta = max(near - sharp(e), 0)`. Stop if all are 0.
4. `bevel = line(-d, 1.2) / max(cover(d), 1e-4)`
5. `glint = 1 - smoothstep(0, 0.75, |dot(e / h, (-n.y, n.x))|)`
6. `c += (1 - c) × delta × 0.55 × smoothstep(0.008, 0.075, hue) × (0.3 wash² + (0.66 + 0.2 glint) bevel)`

### Outside the glass
1. `shade = alpha × (1 - gaussEdge(d(p - (0, down)) / deviation))`
2. Where `d < 2.5`, add the hairline:
   `shade += (1 - shade) × line(d, 0.85) × min(hairline × mix(cap, 1, 1 - |n.y|) / max(luma(sharp(p)), 0.35), 0.9)`
3. `outside = vec4(0, 0, 0, shade)`

The result is `mix(outside, vec4(clamp(c), 1), mask)`.

## Instructions
1. **Add this to the shader and to the calculation on the CPU.** Light and dark take
   the two columns "Clear" of the README.

2. **The drawn bounds now include the room for the shadow.** The reach changes with
   it, as in the README.

3. **The example window:** `glass/card/examples/card.rs`.
   - The stage of the demo's playground (`src/site/card-playground.tsx`). Page and ink
     are `#ececee` and `#17181a`, or `#121315` and `#f4f4f5`. A grid of 15 × 9 cells of
     40 px has its middle in the middle of the stage. Each cell draws a line of 1 px on
     its top and its left, black or white at 10%, times
     `clamp((1 - hypot((col - 7) / 7.5, (row - 4) / 4.5)) / 0.45)`.
   - One card at a time, 144 × 144, radius 32, padding 16, with "Aa" at its lower left.
     The clear card has its centre 88 px to the right of the middle, as in the demo.
     The frosted one will come 88 px to the left.
   - A second page with the coloured pills of `src/docs/demos/glass-card-basic.tsx`:
     two rows of pills of 96 × 48, 12 px apart, standing still.
   - Keys for the page, light or dark, and showing both cards. The arrow keys move the
     card. The title shows the state.
   - It calls `prepare` for its shaders when it starts (task 4.1).

4. **A first look at the speed.** Add a clear card of 400 × 300 to
   `glass/benches/benches/windows/mod.rs` and run it once on the AMD chip. It is only
   to find out early if something is far too slow. Task 4.12 measures properly.

## Out of scope
A tint colour (task 4.7). Adaptive (task 4.11). Light that follows the pointer (not in
this stage).

## For the person
Follow "How the person compares with the demo" in the stage `README.md`. Look at:
- the bend of the grid lines at the rim, and where it stops;
- the bright line at the top and bottom, and the dark line at the left and right;
- the shadow;
- coloured edges where a grid line meets the rim.

On the page with pills, move the card slowly past a pill. Its rim should take on
colour before the pill is under it.

## Done when
- [ ] The card matches the CPU within 2 levels for every pixel in the drawn bounds, at
      the sizes and scales of task 4.4, light and dark, on text, pills and thin lines.
- [ ] The clipping and "doubling the reach" tests of task 4.4 still give 0.
- [ ] A bright pill 40 px outside the glass changes the rim. The same pill painted
      **after** the glass does not.
- [ ] Outside the drawn bounds the page is exact, and the shadow is at most 1 level at
      the edge of the drawn bounds.
- [ ] Two saved references, light and dark, that the person has approved.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the light comes from below;
  - the light and dark columns are swapped;
  - the shadow is also drawn under the glass;
  - the hairline is as dark at the top as at the sides;
  - the rim reads inwards.
- [ ] "Result" has the time on the AMD chip, compared with "Sharp card" in
      `performance.md`.
- [ ] `cargo nextest run --locked -p glass-card -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] The person has compared it with the demo at 100% and 200%, light and dark.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
