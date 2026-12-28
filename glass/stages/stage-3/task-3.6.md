# Task 3.6: Smaller copies for strong blurs, and the limits

**Plan review needed:** yes

## Goal
A strong blur costs less than a weak one and looks the same as before, still and
moving. `performance.md` gives the limits that later stages must keep.

## Context
Read "How the blur works" in the stage `README.md`, the "Result" of tasks 3.2 to
3.5, and `glass/docs/performance.md`.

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

### The AMD chip

Task 3.5 judged "too slow" on an RTX 5090. That says little about a laptop. This PC
also has a small AMD Radeon chip in its processor (Ryzen 9 9950X3D). It is one of the
smallest, so take it as a **pessimistic floor**: I expect an ordinary laptop to be
faster. No laptop was measured.

I measured both cards on 28 December 2026, in a temporary copy. "Planned" is a quick
version of the design above, made only to measure it. On the existing tests it stayed
within 4 levels of the Gaussian, and the place of the glass gave 0. The new tests of
step 3 did not exist yet. Milliseconds on the graphics card per frame, **including
1.3 ms for the page** on the AMD chip and 0.04 ms on the RTX:

| Scene, at 2x | AMD, full size | AMD, planned | RTX, full size | RTX, planned |
|---|---:|---:|---:|---:|
| Page | 1.3 | 1.3 | 0.043 | 0.043 |
| Sharp card | 2.1 | 2.1 | 0.051 | 0.051 |
| Input 3.5 | 2.6 | 2.6 | 0.062 | 0.062 |
| Card 3 | 4.7 | 4.7 | 0.075 | 0.075 |
| Card 3.5 | 5.2 | 5.2 | 0.078 | 0.078 |
| Card 3.9 | 5.7 | 5.7 | 0.081 | 0.081 |
| Card 10 | **12.7** | 2.5 | 0.124 | 0.074 |
| Card 20 | **30.0** | 2.5 | 0.232 | 0.079 |
| Bar and bubble | 8.3 | 2.9 | 0.113 | 0.089 |
| Six panes | **24.2** | 6.7 | 0.279 | 0.189 |
| Whole window 3 * | **45** | **45** | 0.34 | 0.34 |
| Whole window 3.5 * | **52** | **52** | 0.37 | 0.37 |
| Whole window 10 * | **137** | **8.5** | 0.78 | 0.16 |
| Whole window 20 * | **268** | 7.1 | 2.0 | 0.16 |

Bold is more than 8.3 ms, one frame at 120 Hz. A frame at 60 Hz is 16.7 ms.
Scenes with * were measured in one single frame. The others are medians. Input is
400 × 44, the other sizes are those of task 3.5.

I checked that the AMD chip did the work, and not the processor. While Card 10 ran,
the chip was 99 to 100% busy with the benchmark, and the benchmark used 0.3 of the 32
processor threads.

### Where this design is not enough

**Strong blurs: enough.** From 8 device pixels, a card costs 1.2 ms more than the
page, and even the whole window fits in a 60 Hz frame on the AMD chip.

**Weak blurs: not enough for large glass.** Below 8 device pixels nothing is halved,
so nothing gets faster. At 2x that is every strength below 4, also the 3 and 3.5 that
Liquid Glass UI uses for cards and inputs.
- One card or some inputs fit. But a card at 3 now costs almost three times as much
  extra as a card at 20.
- The whole window at 3 or 3.5 takes 45 to 52 ms. That is about 20 frames per second.
- A popup that opens goes through these strengths too. At the size of the card it fits.

**What I tried for weak blurs:**

| Idea | Card 3.5 | Whole window 3.5 | Problem |
|---|---:|---:|---|
| Halve while at least 3 pixels remain | 2.6 ms | 12 ms | Up to 5 levels from the Gaussian. The limits are 2 below 8 device pixels and 4 above |
| Read two pixels at once with a sampler | 4.4 ms | 40 ms | Still too slow. The place of the glass changed a pixel by 1 level, and must give 0 |

**My choice:** keep 4 pixels, and limit the **area** of weak glass. Large weak glass
is not in the list of strengths in the stage `README.md`. If the person wants it, the
first idea is the way, and the person must then accept the looser limits. That is a
decision for the person, not for the implementer. Reusing a blur (stage 5) helps only
when nothing behind the glass changes.

### Proposed limits

All for the AMD chip, at 2x in a window of 1920 × 1080. They become real only when
step 7 confirms them and the person approves them.

| What | Limit | Planned design |
|---|---|---|
| Page and all live glass together, in normal use | 8.3 ms: half a frame at 60 Hz. The other half is for the app itself | Card, bar and bubble, and six panes fit |
| The worst case: the whole window, from strength 4 | 16.7 ms: one frame at 60 Hz | 8.5 ms at 10, 7.1 ms at 20 |
| Strong glass, from 8 device pixels | One layer over the whole window, or the scenes above | Fits |
| Weak glass, below 8 device pixels | At most 0.8 million copied device pixels per frame, borders included | One card and two inputs at 3.5 are 0.76 million: about 7.8 ms with the page, added up from separate scenes |
| Weak glass over the whole window | **Not supported as live glass** | 45 to 52 ms |
| A second layer | Only small, like the bubble. Two layers over the whole window would take about 16 ms | Bar and bubble: 2.9 ms |

At 120 Hz the same scenes just fit on this chip, but leave nothing for the app.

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

3. **Tests.** All tests of tasks 3.2 to 3.4 stay. Only these limits may change:

   | Test | Limit |
   |---|---|
   | Inside the glass, against the Gaussian, below 8 device pixels | 2, as it is |
   | The same, from 8 device pixels | 4 |
   | The page moves behind a still pane (task 3.4, step 3), from 8 device pixels | 3. Below that it stays 0 |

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
   after it was drawn: the most likely place for trap 5. The checks of task 3.3
   cover all new textures.

5. **Counters and speed.** Update the numbers in the test of task 3.5, again
   worked out by hand. Add these scenes to the benchmark: a card at 3.5 and at 3.9,
   an input of 400 × 44 at 3.5, and the whole window at 3 and 3.5.

   **Measure every scene on both cards**, the RTX 5090 and the AMD chip, before and
   after the change. Add the new tables to `performance.md` below the old one.
   - **Do not change `get_adapter` in the repository.** Make a temporary copy under
     `target`, as for WARP. Only in that copy, add this to `get_adapter` in
     `directx_devices.rs`, first inside `if let Ok(desc)`:

         if desc.VendorId != 0x1002 { continue; }

   - Give the copy its own `CARGO_TARGET_DIR`. With a shared one, Cargo took the old
     build of another copy for the new one, without a warning.
   - **Prove which card was used.** Run once with
     `RUST_LOG=gpui_renderer_d3d11::directx_devices=info` and give the name in "Result".
     Also look in Task Manager, under Performance, at the graph of "AMD Radeon(TM)
     Graphics". It must be close to 100% during the run. The normal benchmark uses
     only the RTX, so then this graph stays flat.
   - Run the whole-window scenes on the AMD chip with `-- --test` as long as they
     take more than a frame at 60 Hz. The other scenes run three times.

6. **Try "at least 3 pixels" too**, only as a measurement: the largest difference,
   the flicker, the reads and the time. It costs less for strengths from 6 to 8,
   16 to 24 and so on, but in my test it flickered by up to 5 levels. Report both,
   and keep 4 unless the plan review or the person says otherwise. Do this on the AMD
   chip too, with the weak scenes: there it matters most (see "Where this design is
   not enough").

7. **Choose the limits**, in `performance.md`. Start from "Proposed limits" and
   correct them with your own measurements on the AMD chip. The architect checks them
   and the person approves them.
   - **Work**, checked by the test: the most pixel reads per copied pixel, for
     weak blurs (below 8 device pixels) and for strong ones. I expect about 100
     and 40, borders included, for the card. My quick version needed 98 for the card
     at 3.9, and 10 for the card at 10.
   - **Use:** the largest area and strength for live glass, and what the second
     layer costs. Decision 7 asks for two fast layers.
   - **Time:** what one card, and a bar with a bubble, may add to a frame on both
     cards. This is a guide and not a test.
   - Describe the AMD chip as a pessimistic floor. Say what follows for an ordinary
     laptop, and that no laptop was measured.
   - **Say plainly what does not fit,** also if it is this design that fails. Do not
     leave a slow scene out of the table, and do not judge it on the RTX.

## Out of scope
Changing `get_adapter`, or a setting to choose the graphics card.
Reusing a blur between frames or panes (stage 5). Another kind of blur. Using
samplers instead of `Load`: if the times say it is needed, write that in
"Result".

## For the person
Run the example again. Do the four steps of task 3.4 and compare with your notes.

- Press M and watch the strongest blur. Nothing may tremble or crawl.
- Change the strength slowly past 4, 8 and 16 px (at 2x). There is no jump. At 1x
  these places are 8 and 16 px.
- Move the bubble along the edge of the window's page.

This is also the check for the whole of stage 3 (see the stage `README.md`).
Approve the limits in `performance.md`.

Decided in task 3.5: weak glass below strength 4 at 2x stays on small areas in
version 0.1. See glass/docs/performance.md.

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
- [ ] `performance.md` has the numbers before and after for every scene, on the
      RTX 5090 and on the AMD chip, and the limits. It says what does not fit.
- [ ] "Result" proves that the AMD chip was used, and `get_adapter` has no changes.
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
