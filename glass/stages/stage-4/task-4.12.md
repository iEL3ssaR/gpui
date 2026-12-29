# Task 4.12: A bar with a bubble, the speed, and the last comparison

**Plan review needed:** yes

## Goal
A second example shows glass on glass with custom shaders. `glass/docs/performance.md` says what the cards cost.
The person has compared everything with the demo, and what is missing is written down.

## Context
Read the stage `README.md`, and `glass/docs/performance.md` completely: how the AMD chip is chosen, how is
measured, and the limits. Task 3.5 and 3.6 describe the method.

The limits are in copied device pixels per frame, on the AMD chip, for 1920 × 1080 at 2x. The aim is 8.3 ms with the
page in normal use, and 16.7 ms in the worst case.

**Three things may not fit.** I worked these out from the sizes. They are not measured.

| Card of 400 × 300 at 2x | Copied device pixels | Limit in normal use |
|---|---:|---:|
| Frosted: 105 px extra on each side | 1,244,400 | 8,294,400 |
| Clear with frost 3 (adaptive over text): 69 px extra | 942,576 | **760,000** |
| Liquid, strength 1: 106 px extra | 1,253,376 | **760,000** |

The limit of 760,000 belongs to blurs that read up to 98 pixels per copied pixel. Strength 1 at 2x reads far fewer, so
liquid may still fit there. But it then reads 128 pixels per pixel of glass in its own shader.

## Phase A: build and measure
1. **The second example:** a frosted bar of 640 × 64, radius 32, with a clear bubble of 96 × 56, radius 28, on it. The
   arrow keys move the bubble along the bar. It has the same pages as the card example. A pill has no other shader than
   the card: **if this needs a change outside `glass/card`, stop and report it.**

2. **Add to the benchmark**, all at 2x: 400 × 300 clear, frosted, hybrid and liquid; clear with frost 3; two cards of
   144 × 144 as on the playground; six frosted cards; the bar with its bubble; and one card with a new reading in every frame.

3. **Measure on the RTX and on the AMD chip**, as in task 3.5: several rounds, medians and ranges, in a temporary copy.
   Split the time where you can: the copy and blur, and the shader. A shader that returns `blurred(position)` gives the
   first part.

4. **Measure an app that did not call `prepare`,** and one that did: how long the glass stays away, and
   the longest frame meanwhile. No frame may wait for the compiler.

5. **If something does not fit, do not make it faster yet.** Write down what it costs, what takes the time, and what you
   propose. Ideas:
   - an app draws the shadow as a separate pane without a copy, so that the area to copy becomes smaller;
   - the direction of the edge is worked out only near the rim;
   - fewer reads where the bend is 0.

Stop here for a review.

## Phase B: improve, and write it down
6. Build only what the review of phase A chose. Every earlier test must give the same result.

7. **`glass/docs/performance.md`:** the measurements, and new rows for the limits. Say what a custom shader adds, and that
   an app should call `prepare` when it starts. The architect proposes the limits, and the person approves them.

8. **`glass/docs/architecture.md`:** a short section on custom shaders: the contract, premultiplied colours, the reach of
   clipped glass, and readings. Add as a trap that compiling takes long.

## The architect, after the person's comparison
- Write under "Review" what still differs from the demo, and where it should be solved: here, in a later stage, or in
  Meniscus.
- Update `glass/docs/visual-target.md` to commit `38ed8b9` and the four cards.
- Note in `glass/roadmap.md` what `glass/card` needs before it can move to Meniscus.

## Out of scope
Keeping copies or blurs between frames (stage 5). Movement of the bubble with springs, and melting.

## For the person
1. Go through frosted and clear once more next to the demo, with adaptive on: 100% and 200%, light and dark. Write down
   everything that you see, also if it is small.
2. Look at the bar with its bubble. The bubble must bend the edge of the bar. The demo's bubble looks different, because
   it does more than a card.
3. Move the card and the bubble. Nothing may flicker or jump.

## Done when
- [ ] The bar and the bubble match the CPU within 2 levels for every pixel, light and dark, at 1x, 1.5x and 2x. The bubble's
      input is a capture with the bar in it.
- [ ] Something painted after the bubble changes nothing outside that thing, in the bar or the bubble.
- [ ] The counts of every new benchmark scene are worked out by hand in `count_test.rs`.
- [ ] `performance.md` has the medians and ranges of both graphics cards, how they were measured, and the times
      of point 4.
- [ ] "Result" says for each scene if it fits in 8.3 ms and in 16.7 ms on the AMD chip.
- [ ] The person approved the limits.
- [ ] All tests pass: `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`, and the screenshot
      tests on WARP. No test takes more than 60 seconds.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] The person has compared everything with the demo, and the architect has written down what is missing.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
