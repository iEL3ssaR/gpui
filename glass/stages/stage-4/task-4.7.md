# Task 4.7: The frosted card

**Plan review needed:** yes

## Goal
The frosted card, on a light and a dark page, with the tint amount. Clear and frosted
cards can both have a tint colour.

## Context
Read the stage `README.md` and tasks 4.4 to 4.6. In `engine.ts`: `faceGlass` (from line
1483). In `glass-surface.tsx`: `FROSTED`, `labelsOn` and `faceOf`.

The shape, bend, light, shadow and hairline are those of the clear card, with the values of
the frosted columns. These parts differ. Names are as in tasks 4.4 and 4.5.

### Order of the steps
1. **See:** `c = blurred(p - n pull)`. There is no split.
2. **Tone:** with `Y = luma(c)` and `chroma` the largest minus the smallest channel:
   - `sat = saturation × (1 - 0.38 smoothstep(0.12, 0.72, chroma))`
   - `c = clamp(lift + Y (gain - curve × Y) + (c - Y) × sat)`
3. **Outermost pixel,** where `within < 1`:
   - `outer = max(16, m / 2) × profile(within, max(16, 0.4 m))`
   - `c = mix(c, blurred(p + n outer), 0.6 (1 - within))`

   The second colour gets no tone.
4. **Tint colour** with opacity `a`: `c = mix(c, clamp(tint × (0.75 + 0.5 luma(c))), a)`
5. **Light**, as in task 4.5.
6. **Colour on the rim**, as in task 4.5, with these differences:
   - `reach = min(12, 0.6 m)`
   - `far = blurred(e + ray)`
   - `near = max(0.42 blurred(e + 0.33 ray) + 0.34 blurred(e + 0.66 ray) + 0.24 far, 0.62 far)`
   - `delta = max(near - blurred(e), 0)`
   - instead of `0.55`, use `1 / sqrt(0.05 + the largest channel of delta)`

The clear card has steps 4 to 6, and no step 2 or 3.

The demo reads step 6 from a picture that is a little sharper than ours: about 8 px
instead of 10. I expect that nobody sees it on a thin rim. The person judges it.

### Tint amount, frosted only
`more` is the amount minus 0.5, so -0.5 to 0.5.

| Value | Becomes |
|---|---|
| Frost | `10 × (1 + 0.8 more)`: 6 to 14 |
| Lift, light page | `clamp(lift × (1 + 0.5 more))` |
| Lift, dark page | unchanged |
| Gain and curve | `× (1 - 0.5 more)` on light, `× (1 - 0.3 more)` on dark |
| Saturation | `× (1 - 0.4 more)` |

### Which label a tint colour asks for
An opacity below 0.45 asks for nothing. Otherwise, with the luma of the colour: below 0.52
a light label, above 0.78 a dark label, and nothing in between.

## Instructions
1. Add the frosted card to the shader or as a second shader. **Choose by compile time and
   speed**, and give both in the plan. `max` in step 3 and the rim make the reach larger: use
   the table in the README.
2. Add the tint colour and the tint amount to the API of `glass/card`. A function says which
   label the colour asks for.
3. Extend the calculation on the CPU. Its input for the blur is a capture of
   `paint_backdrop_effect` with only the blur, over the whole window.
4. In the example, add the frosted card, the tint amount, and the colours of the playground:
   `#ff3b30`, `#ff9500`, `#34c759`, `#0088ff`, `#af52de`, `#ff2d55` and `#111111`, with
   opacity `40` and `b3` (hexadecimal, so 25% and 70%).
5. **A short check of the speed,** as in task 4.5: add a frosted card of 400 × 300 to the
   benchmark and run it once on the AMD chip. Compare it with "Card 10" and "Card 10, gamma".
   If the page and this one card together take more than 8.3 ms, stop and report it before
   the person compares. Do not make it faster yet.

## Out of scope
Adaptive (task 4.11). Hybrid (task 4.8).

## For the person
As in task 4.5, now for the frosted card, on the grid and on the pills. Also compare the tint
at "Clear" and "Tinted", and the colours blue and ink at both strengths. Look at the general
brightness first, then at how soft the grid is, then at the rim.

## Done when
- [ ] The frosted card matches the CPU within 2 levels for every pixel, at the sizes and scales
      of task 4.4 and at 400 × 300, light and dark, on text, pills and thin lines.
- [ ] The same for tint amounts 0 and 1, and for a tint colour on clear and on frosted.
- [ ] The clipping and "doubling the reach" tests give 0 for the frosted card, or the limit of
      1 from task 4.6. Say which.
- [ ] Painting something after the glass, inside its reach, changes nothing outside that thing.
- [ ] Changing the tint colour changes no copy, blur or drawing order. The tint amount does ask
      for another blur, because it changes the frost.
- [ ] Two saved references, light and dark, that the person has approved.
- [ ] "Result" has the time of the frosted card on the AMD chip, next to the two others.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the tone comes after the light;
  - `curve` has the wrong sign;
  - the outermost pixel reads inwards;
  - the gammas of light and dark are swapped;
  - the outermost pixel is left out of the reach, for a card of 400 × 300.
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
