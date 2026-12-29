# Task 4.6: A blur that averages with a gamma

**Plan review needed:** yes

## Goal
A blur can be asked to average colours with a gamma, as the demo's frosted glass does.
Without one, every blur stays exactly as it was.

## Context
Read the stage `README.md`, "Why the blur needs a gamma", and in the stage 3
`README.md` "How the blur works". The code is in
`directx_renderer/glass_backdrop/blur.rs` and `glass_blur.hlsl`.

**The gamma is a setting of the blur, like the strength. It is not a shader value.** It
belongs next to the strength in the scene item. Two elements with different gammas need
two blurs, also when they lie at the same place and have the same strength. A changed
gamma means a new blur. The demo's values are 1.4 on a light page and 0.8 on a dark one.

### The method
"Strength" is the standard deviation, as everywhere in our files. The first part gets **a
third of the strength**, so a ninth of the variance. The second part gets the other eight
ninths, because variances add up and strengths do not.

For a strength `S` in device pixels and a gamma `g`:

1. Halve the copy as today.
2. Blur plainly with strength `S / 3`.
3. Raise every channel to the power `g`, and blur with strength `S × sqrt(8/9)`.
4. Raise to the power `1/g`, then draw back at full size.

Together, steps 2 and 3 have strength `S`. When the copy was halved, correct both
strengths for it: the halving counts in step 2, and drawing back in step 3. With `f` the
number of times smaller, in small pixels:

- step 2: variance `(S/3)² / f² - (1 - 1/f²) / 12`
- step 3: variance `(8/9) S² / f² - 1/6`

I tried exactly this on the CPU, for strengths 6 to 28 device pixels, gamma 1.4 and 0.8,
on text, pills, a black and white edge, and harsh random rectangles. Compared with the
same method at full size it was at most **2 levels** off. It has not run on a graphics
card.

## Instructions
1. **A gamma next to the strength**, in the scene item and in the struct of task 4.2.
   The default is 1. Allow 0.25 to 4. NaN and anything outside that range counts as 1.

2. **With gamma 1 nothing changes:** the same steps, the same reads, the same pixels.

3. **With another gamma, use the method above.** The two raises to a power belong in
   existing steps, not in steps of their own. The pictures between the steps are already
   `R16G16B16A16_FLOAT`, on small copies. At full size (below 8 device pixels) you need
   that precision too. Say in the plan which texture you use.

4. **Where alpha is below 1**, as in a translucent window, the gamma works on the colour
   itself, not on the premultiplied one. Alpha never gets a gamma. With `c` the
   premultiplied colour and `a` its alpha:
   - before the second part: `c' = (c / a)^g × a`, and 0 where `a` is 0;
   - average `c'` and `a` plainly;
   - after it: `c = (c' / a)^(1/g) × a`, and again 0 where `a` is 0.

   For opaque pixels this is the method above. So a transparent pixel gives no colour, and
   the edge of something translucent does not turn darker or lighter. The demo has no
   answer here: its pages are always opaque.

5. **The reach does not change.** The two parts read up to `S + 2.83 S` pixels away if
   each reads 3 deviations. That is more than `ceil(3 S)`. Beyond the reach the weight is
   tiny, so clamp to the copy as today, but show with a test that a place in the window
   does not depend on where the glass lies by more than 1 level. If it does, report it:
   do not make the reach larger on your own.

6. **Count and measure.** The extra steps read more than the budget of 30 reads per
   copied pixel in `performance.md`. Work out the new number by hand for `count_test.rs`,
   add the scene "Card 10, gamma" to the benchmark, and measure it once on the RTX and once
   on the AMD chip.

## Out of scope
The tone of the card (task 4.7). Other ways to average.

## Done when
- [ ] With gamma 1, all tests and counts of stage 3 give the same numbers as before, and
      the pictures are exactly equal.
- [ ] A second reference on the CPU, `gaussian` extended with both parts and the gamma.
      It works at full size and shares no code with the renderer.
- [ ] The blur matches it for every pixel, within 2 levels at full size and 4 on smaller
      copies: gamma 1.4 and 0.8, strengths 3, 6, 10 and 14, at 1x, 1.5x and 2x.
- [ ] A flat opaque colour stays exactly the same, and a flat translucent one within 1 level,
      alpha included.
- [ ] The translucent edge of task 3.3, now with gamma 1.4 and 0.8: red still equals alpha in
      every pixel, within 1 level. Alpha itself matches the reference on the CPU.
- [ ] Two panes at the same place, with the same strength and another gamma, give two blurs in
      the counts.
- [ ] Panes with different gammas in one batch each look the same as they do alone.
- [ ] Painting something after the glass changes nothing outside that thing.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - `g` and `1/g` are swapped;
  - the gamma is used in both parts;
  - the gamma works on the premultiplied colour;
  - the first part is left out;
  - the correction for the halving is left out.
- [ ] The debug layer gives 0 messages.
- [ ] The reads per copied pixel and both times are in "Result", next to those of
      "Card 10".
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] "Result" lists every line changed in GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
