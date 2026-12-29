# Task 4.9: The liquid card, also the dark hybrid card

**Plan review needed:** yes

## Goal
The liquid card, light and dark. A hybrid card on a dark page is this card. After this
task all four cards exist.

## Context
Read the stage `README.md`, "Liquid" and "Why liquid blurs in its own shader". In
`engine.ts`: `radialRatio` to `frostedRadial` (lines 1425 to 1452), the branch "Radial
bend, then frost" (1892), and the two lines at the edge (2096 to 2099). The values are in
`glass-card.tsx`, lines 55 to 81.

Names are as in task 4.4. The corners are round, as in task 4.8. `W` and `H` are the size
of the **window**, in logical pixels.

1. **Bend** of a place `q` from the centre, with distance `d`:
   - `k = clamp(1 - |d| / (0.7 m))^12 × (1 - smoothstep(-0.5, 1.5, d))`
   - `bend(q) = -q / max(|q|, 1e-4) × k × (0.065 W, 0.065 H)`, for each axis
2. **Frost of 3 px after the bend.** The copy is blurred with **strength 1**, a third of 3,
   and gamma 1. Then 32 points, `i` from 0 to 31, with `f = i + 0.5`:
   - `r = sqrt(f / 32) × 7.5` and `angle = 2.39996323 f`
   - `t = p + r (cos angle, sin angle)`, with weight `exp(-r² / 18)`
   - leave out points outside the glass, where `d(t) > 0`
   - read `blurred(t + bend(t))`, and divide the sum by the sum of the weights
   - if every point was outside, use `blurred(p + bend(p))`
3. **Saturation:** `c = max(luma + (c - luma) × 1.5, 0)`
4. **Tint:** `c = mix(c, tint, cover)`
5. **Lines,** dark only, with `aa = px × (|n.x| + |n.y|)`:
   - white: `mix(c, 1, 0.45 smoothstep(-1.05 - aa, -1.05 + aa, d))`. The width is 0.95 + 0.1,
     because the black line covers 0.1 of it;
   - black, over it: `mix(c, 0, 0.17 smoothstep(-0.1 - aa, -0.1 + aa, d))`
6. **Edge:** `mask = 1 - smoothstep(-aa, aa, d)`
7. **Shadow,** outside only: two shadows as in task 4.5, without a hairline, together
   `1 - (1 - a1)(1 - a2)`. Deviations 18 and 27.95.

The demo draws this shadow with CSS, which blurs the real shape. `gaussEdge` is a little
different at the corners. Report the largest difference from a true Gaussian of the shape, on
the CPU. I expect it to be too small to see at alpha 0.08.

### Reach
The bend goes through the centre and out on the other side when the window is wide and the
card small. Outside the glass it reads at most `max(0, 0.065 W - m - hx)` to the left and
right, and `max(0, 0.065 H - m - hy)` up and down. Here `hx` and `hy` are half the width and
height. From its own pixel it reads at most `0.065 W + 7.5` and `0.065 H + 7.5`.

Example: 144 × 144 reads nothing outside in a window 1920 wide, and 22.4 px at 2560.

## Instructions
1. Add the liquid card, light and dark, to `glass/card`. Make it a shader of its own: it shares
   little with the others.
2. Hybrid on a dark page uses it.
3. The room for the shadow is 103 px on each side: `ceil(2.6 × 27.95 + 26.4 + 3)`.
4. Add it to the example and to the calculation on the CPU.
5. **Keep 32 points.** Report the compile time, and the time for a card of 400 × 300 on the AMD
   chip. Each point reads 4 pixels, so 128 reads per pixel of glass.

## Out of scope
The drops, light and mirror of other liquid components. Making this faster (task 4.12).

## For the person
Use the copy of the demo from task 4.8. The address ends in `/card-lab` for liquid, light and
dark. `/surface-lab` shows hybrid. If you did not make that copy, there is no public page to
compare with. Then compare with the pictures and values in `card-lab.tsx`, and say so.

**Make both windows the same size.** The bend depends on the size of the window.
Look at the bend at the rim over thin lines, the white line of the dark card, and the shadow.

## Done when
- [ ] The card matches the CPU within 2 levels for every pixel, light and dark, 144 × 144 and
      300 × 120, and the odd card of task 4.4, at 1x, 1.5x and 2x, on text, pills and thin lines.
- [ ] The same with a low tint, 0.2, because the light tint of 0.85 hides most mistakes.
- [ ] The same in a window so wide that the bend leaves the glass on the other side. If a real
      window is too large for the tests, pass a larger `W` as a value.
- [ ] A clipped card equals the same part of the whole card, and doubling the reach changes no
      pixel. The limit is 0, or the one that task 4.6 gave.
- [ ] Hybrid on a dark page is exactly the dark liquid card.
- [ ] Two saved references, light and dark, that the person has approved.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the blurred copy is read once at the bent place, without the 32 points;
  - points outside the glass count too;
  - the bend uses the size of the card instead of the window;
  - the saturation comes after the tint.
- [ ] `glass/card` has Glisse's full MIT notice, taken from its repository. If you cannot read it
      there, ask the person for it. Do not write it from memory.
- [ ] The compile time and the time on the AMD chip are in "Result".
- [ ] `cargo nextest run --locked -p glass-card -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] The person has compared it at 100% and 200%, light and dark.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
