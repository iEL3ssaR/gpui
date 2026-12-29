# Task 4.11: The cards adapt to the page

**Plan review needed:** no

## Goal
Clear and frosted cards answer what lies behind them, so that a label stays readable. They change at
once: the demo's slow change is animation and is left out.

## Context
Read `glass-adapt.ts` in the source: all numbers come from there. Task 4.10 brings four numbers back to
the app. This is a port from moerat's Liquid Glass. The notice from task 4.4 covers it.

Below, `smooth(a, b, x)` is `smoothstep(a, b, x)`, and all results are limited to 0 to 1.

### The reading
In a grid of 16 × 16 cells over the **glass itself** (not the room for its shadow), take one point in
each cell. `L` is the luma there. Two more points lie 1 and 2 logical pixels to the right, and two
below.

| Number | Formula |
|---|---|
| `luma` | The average of `L` |
| `contrast` | 2 × the standard deviation of `L` |
| `bright` | The share of points with `L >= 0.6` |
| `detail` | 2 × the average of (difference to the right + difference below). A difference is the absolute value of the average of the two extra points minus `L` |

- The points are whole logical pixels: read `sharp` at the middle of one, so at
  `(i + 0.5) × scale`.
- The place in a cell is pseudo-random but fixed, so that the grid does not follow lines of text. The
  source uses `sin(x) × 43758.5453`, which a graphics card calculates differently. Work the 256 places
  out in Rust and write them into the WGSL.
- The source limits the picture to 384 pixels a side. For larger glass, spread the same 384 over it.

### What frosted does with it
`busy = smooth(0.1, 0.4, detail)` and `veil = round(12 busy) / 64`

- `lift = lift × (1 - veil)`, plus `veil` when the labels are dark
- gain, curve and saturation: `× (1 - veil)`
- `flat = luma × (1 - busy) × (1 - smooth(0.1, 0.4, contrast))`
- alpha of the shadow: `× (1 + 1.5 busy) × (1 - 0.5 smooth(0.6, 0.95, flat))`

Labels are dark on a light page and light on a dark one, unless a tint colour asks for one (task 4.7).

### What clear does with it
- **The label.** It starts dark on a light page and light on a dark one.
  - A dark label becomes light if `luma < 0.6` or `contrast > 0.32`.
  - A light label becomes dark if `luma > 0.7` and `contrast < 0.22`.
  - A tint colour that asks for a label wins.
- **A dark layer**, under light labels only:
  `dim = 0.35 smooth(0.3, 0.75, max(luma, 2 bright)) + 0.25 busy × smooth(0.03, 0.2, bright)`.
  The shader does `c = c × (1 - dim)` right after the bend.
- **Frost:** `round(3 busy / 1.5) × 1.5`, so 0, 1.5 or 3, with the gamma of the page. The rim then also
  reads like frosted glass: the source tests `frost > 0`. There is still no tone.

### Before the first reading
The card looks as if adaptive is off, with the label it starts with: dark on a light page, light on a dark
one. The first reading counts at once, without the limits below. After a lost device the card keeps the
numbers it had, and reads again.

### When it reads, and when it acts
The card alone keeps the glass from flickering. The fork reports every change (task 4.10).
- At most once in 200 ms. **When the page stops moving, the last state must still be read,** so set a
  timer for the rest of the 200 ms. Use the timer of `BackgroundExecutor`, not the clock. The timer draws
  one frame, which makes the reading. Set it only after a frame that could not read, so that a still page
  comes to rest.
- It acts on a reading only when that matters. Frosted: one of the four numbers differs by more than 0.03
  from the one in use. Clear: the label changes, `dim` differs by at least 0.06, or the frost before
  rounding by at least 1.

## Instructions
1. Put the formulas in plain functions, separate from drawing.
2. Add `adaptive` to the cards, on by default, as in the demo. A function gives the colour that the label
   should have. Hybrid and liquid do not adapt.
3. In the example, add a key for adaptive, show the four numbers in the title, and add a page with text.

## Out of scope
Changing slowly, or fading the label.

## For the person
Compare with the playground, now with **Adaptive** "On". On the light grid, the shadow of the frosted card
becomes about half as strong. Then move the clear card in our example over text, pills and an empty page, and
check that "Aa" stays readable and does not flicker between two colours. The public page has no text behind the
cards, so that part has nothing to compare with.

## Done when
- [ ] The formulas have tests with numbers worked out by hand, on both sides of every limit.
- [ ] The reading matches a calculation on the CPU within 2/255 for each number: a flat page, half black and
      half white, text, and pills, at 1x, 1.5x and 2x.
- [ ] Before the first reading, the card is exactly the card with adaptive off.
- [ ] A test with the test clock shows: at most one reading in 200 ms, the last state is read, and then no more
      frames are asked for.
- [ ] A label does not change back and forth on a page that stays the same, nor when `luma` moves
      between 0.62 and 0.68. The tone does not change when a number moves by 0.02.
- [ ] Adaptive frosted and clear, on text, match the CPU within 2 levels for every pixel, light and dark.
- [ ] A new reading on frosted glass changes no copy or blur. On clear glass only a new frost does.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - `veil` is added to the lift on a dark page;
  - the reading covers the room for the shadow;
  - there is no timer for the last state.
- [ ] `cargo nextest run --locked -p glass-card -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] The person has compared it with the demo, light and dark.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
