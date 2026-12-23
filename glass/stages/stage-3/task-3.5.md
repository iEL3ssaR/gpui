# Task 3.5: Smaller copies for strong blurs, and the limits

**Plan review needed:** yes

## Goal
A strong blur costs less than a weak one and looks the same as before, still and
moving. `performance.md` gives the limits that later stages must keep.

## Context
Read "How the blur works" in the stage `README.md`, the "Result" of tasks 3.2 to
3.4, and `glass/docs/performance.md`.

**Why.** At full size, a blur reads `2 * (2 * ceil(3 * strength) + 1)` pixels for
every pixel. After halving a picture `n` times, it has `4^n` times fewer pixels,
and the strength in it is `2^n` times lower. My count for the design below,
without borders:

| Strength in device pixels | Halvings | Reads per pixel, full size | Reads per pixel, smaller copies |
|---:|---:|---:|---:|
| 3 | 0 | 38 | 38 |
| 6 | 0 | 74 | 74 |
| 10.25 | 1 | 126 | 19 |
| 20.5 | 2 | 250 | 9 |
| 40 | 3 | 482 | 6 |

**The design.** `f` is `2^n`, the size of one small pixel in device pixels.
1. Halve `n` times. Each small pixel is the average of the 2 × 2 below it.
2. Blur sideways, then up and down, as in task 3.2.
3. Draw back at full size, mixing the 2 × 2 nearest small pixels.

Steps 1 and 3 blur a little too. So step 2 must blur less, or the result is too
strong:

    small strength² = strength² / f² - (1 - 1 / f²) / 12 - 1 / 6

Step 2 reads `floor(3 * strength / f - 1.5)` small pixels to each side. All steps
together then stay within `ceil(3 * strength)` device pixels, so the reach from
task 3.1 does not change.

**Trap: the glass moves, and the blur swims.** If the small pixels start at the
corner of the glass, they cover other device pixels each time the glass moves.
They must lie on a fixed grid in the **window**: small pixel `i` covers device
pixels `i * f` to `i * f + f - 1`, counted from the window's corner. The first
halving therefore starts up to `f - 1` pixels before `Captured::origin`.

**Trap: the edge of the window.** Beyond the window, the edge pixels must repeat.
A small pixel at the edge is an average of several device pixels, so repeating
**that** one is wrong: up to 58 levels in my test. Make the small copies larger
than the copy, by what step 2 and step 3 read, and repeat edge pixels only while
reading the full-size copy in the first halving.

## Instructions
1. **See the tests fail first.** Add the new tests of step 3. Set the limits
   below. Then build the simplest version, with small pixels starting at the
   glass and edges repeated in the small copy. "Result" shows which tests fail.

2. **Build the design above** in `glass_backdrop/blur.rs` and `glass_blur.hlsl`.
   - Halve while at least 4 pixels of strength remain. So below 8 device pixels
     nothing changes, and task 3.2's path stays.
   - Keep the small copies in `DXGI_FORMAT_R16G16B16A16_FLOAT`, and read with
     `Load`. Do not use Direct3D's `GenerateMips`: a driver may choose its own
     filter, and the grid would start at the texture's corner.
   - Reuse the textures between panes and frames, as the copy is reused.
   - The result is still a full-size `Captured`. The copy step, the draw step and
     the sharp copy do not change.

3. **Tests.** All tests of tasks 3.2 and 3.3 stay. Only these limits may change:

   | Test | Limit |
   |---|---|
   | Inside the glass, against the Gaussian, below 8 device pixels | 2, as it is |
   | The same, from 8 device pixels | 4 |
   | The page moves behind a still pane (task 3.3, step 3), from 8 device pixels | 3. Below that it stays 0 |

   Every other limit stays 0: flat colours, strength 0, later items, the place of
   the glass, and a pane alone or together with others.

   New:
   - The place of the glass, with the two panes 1 to 7 pixels apart, and at the
     left, right, top and bottom edge of the window. The window's size is **not**
     a multiple of 8. 0 levels.
   - The page moves by 1, 3, 4 and 7 device pixels, at strengths 8, 16, 20.5, 32
     and 40.
   - **No jump where the number of halvings changes:** strengths just below and
     just above 8, 16 and 32 differ by at most 4 levels.
   - A very small pane (4 × 4), and one that is a single pixel wide, at strength
     40.

4. **Safety.** Add a pane with two or more halvings to `setup` in `safety.rs`,
   after a stronger one and before a weaker one. Each small copy is read right
   after it was drawn: the most likely place for trap 5. The checks of task 3.2
   cover all new textures.

5. **Counters and speed.** Update the numbers in the test of task 3.4, again
   worked out by hand. Run the benchmark again, and add the new table to
   `performance.md` below the old one.

6. **Try "at least 3 pixels" too**, only as a measurement: the largest difference,
   the flicker, the reads and the time. It costs less for strengths from 6 to 8,
   16 to 24 and so on, but in my test it flickered by up to 5 levels. Report both,
   and keep 4 unless the plan review or the person says otherwise.

7. **Choose the limits**, in `performance.md`. The architect checks them and the
   person approves them.
   - **Work**, checked by the test: the most pixel reads per copied pixel, for
     weak blurs (below 8 device pixels) and for strong ones. I expect about 100
     and 40, borders included, for the card.
   - **Use:** the largest area and strength for live glass, and what the second
     layer costs. Decision 7 asks for two fast layers.
   - **Time:** what one card, and a bar with a bubble, may add to a frame on this
     PC. This is a guide and not a test.
   - Say what follows for a slower computer, and that it was not measured.

## Out of scope
Reusing a blur between frames or panes (stage 5). Another kind of blur. Using
samplers instead of `Load`: if the times say it is needed, write that in
"Result".

## For the person
Run the example again. Do the four steps of task 3.3 and compare with your notes.

- Press M and watch the strongest blur. Nothing may tremble or crawl.
- Change the strength slowly past 4, 8 and 16 px (at 2x). There is no jump. At 1x
  these places are 8 and 16 px.
- Move the bubble along the edge of the window's page.

This is also the check for the whole of stage 3 (see the stage `README.md`).
Approve the limits in `performance.md`.

## Done when
- [ ] "Result" shows which tests fail for the simplest version of step 1, and
      that all pass for the design.
- [ ] Each of these mistakes makes a test fail. "Result" names it. Undo each.
  - small pixels start at the glass and not at the window's corner;
  - the edge is repeated in the small copies;
  - the small strength is not reduced for steps 1 and 3;
  - one halving too few or too many for the strength that is used.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes on this PC and on WARP on this PC. "Result" gives the largest
      difference of every blur test on both.
- [ ] The same tests pass on GitHub. "Result" gives those numbers.
- [ ] The debug-layer test ran with the debug layer, with 0 messages.
- [ ] Saved references still pass within their limit. If one does not, stop and
      show both pictures to the person. Only the person approves a new one.
- [ ] `performance.md` has the numbers before and after, and the limits.
- [ ] `cargo fmt --all --check`, and clippy for the crates that changed.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
