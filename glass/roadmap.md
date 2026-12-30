# Roadmap

This is the **only** place that records status. Task files never do.

Status: `TODO`, `IN PROGRESS`, `DONE`, `BLOCKED` (say why).

## Stages

| Stage | Result | Status |
|---|---|---|
| 0. Setup | GPUI builds on the PC, and checks run on GitHub | TODO |
| 1. Screenshot tests | A test can draw a window to an image and compare it | TODO |
| 2. Backdrop | GPUI can copy what is behind an element | TODO |
| 3. Blur | That copy can be blurred quickly | TODO |
| 4. Custom shader | A glass rectangle bends the text behind it | TODO |
| 5. Caching | Unchanged backgrounds are not blurred again | TODO |
| 6. Version 0.1 | Clean API, docs, and a trial update to a newer GPUI | TODO |

All seven stages together are project 1. Meniscus starts once stage 6 is done.
Work found later, while building Meniscus, becomes a new stage here.

## Tasks that are ready

| Task | Status |
|---|---|
| [0.1 Build and test GPUI](stages/stage-0/task-0.1.md) | DONE |
| [0.2 Study the visual target](stages/stage-0/task-0.2.md) | TODO |
| [0.3 Checks on GitHub](stages/stage-0/task-0.3.md) | DONE |
| [1.1 Windows screenshot renderer](stages/stage-1/task-1.1.md) | DONE |
| [1.2 Real text in tests](stages/stage-1/task-1.2.md) | DONE |
| [1.3 Compare screenshots](stages/stage-1/task-1.3.md) | DONE |
| [1.4 Screenshots on GitHub](stages/stage-1/task-1.4.md) | DONE |
| [2.1 A backdrop in the scene](stages/stage-2/task-2.1.md) | DONE |
| [2.2 Copy and draw back on Windows](stages/stage-2/task-2.2.md) | DONE |
| [2.3 Edges, safety and the example window](stages/stage-2/task-2.3.md) | DONE |
| [2.4 The drawing order includes the reach and layers](stages/stage-2/task-2.4.md) | DONE |
| [2.5 Solid rectangles on top, and the proof that nothing changes](stages/stage-2/task-2.5.md) | DONE |
| [2.6 Glass on glass](stages/stage-2/task-2.6.md) | DONE |
| [3.1 The strength in the scene, and the tools to check a blur](stages/stage-3/task-3.1.md) | DONE |
| [3.2 A correct blur at full size on Windows](stages/stage-3/task-3.2.md) | DONE |
| [3.3 Nothing later shows up, and trap 5](stages/stage-3/task-3.3.md) | DONE |
| [3.4 Several strengths, glass on glass, and the example window](stages/stage-3/task-3.4.md) | DONE |
| [3.5 Measure the speed](stages/stage-3/task-3.5.md) | DONE |
| [3.6 Smaller copies for strong blurs, and the limits](stages/stage-3/task-3.6.md) | DONE |
| [4.1 Check and translate a WGSL shader](stages/stage-4/task-4.1.md) | DONE |
| [4.2 Draw glass with that shader](stages/stage-4/task-4.2.md) | TODO |
| [4.3 Values per element, both copies, and the reach](stages/stage-4/task-4.3.md) | TODO |
| [4.4 The clear card: shape and bend](stages/stage-4/task-4.4.md) | TODO |
| [4.5 The clear card: light, shadow, and the example window](stages/stage-4/task-4.5.md) | TODO |
| [4.6 A blur that averages with a gamma](stages/stage-4/task-4.6.md) | TODO |
| [4.7 The frosted card](stages/stage-4/task-4.7.md) | TODO |
| [4.8 The hybrid card on a light page](stages/stage-4/task-4.8.md) | TODO |
| [4.9 The liquid card, also the dark hybrid card](stages/stage-4/task-4.9.md) | TODO |
| [4.10 Read four numbers about the page behind the glass](stages/stage-4/task-4.10.md) | TODO |
| [4.11 The cards adapt to the page](stages/stage-4/task-4.11.md) | TODO |
| [4.12 A bar with a bubble, the speed, and the last comparison](stages/stage-4/task-4.12.md) | TODO |

## Outline of the later stages

This shows the size of the work. It is not an instruction yet. The architect
turns a stage into full task files when the stage before it is nearly done, and
may change this outline using what we learned.

**Stage 2: Backdrop** has task files now. Copying moved before the order fixes,
because the drawing-order traps only show once a copy is drawn shifted. See
[stages/stage-2/README.md](stages/stage-2/README.md).

**Stage 3: Blur** has task files now. The smaller copies moved to the end. They
only make the blur faster, so a correct blur and its tests come first. See
[stages/stage-3/README.md](stages/stage-3/README.md).

**Stage 4: Custom shader** has task files now. It targets the four cards of today's
Liquid Glass UI, clear first, instead of the older light card. Two things were not
in the outline: a blur with a gamma, and four numbers about the page that go back to
the app. See [stages/stage-4/README.md](stages/stage-4/README.md).

**Stage 5: Caching**
- 5.1 Extend the counters from task 3.5 with copies and blurs that were reused.
- 5.2 Detect whether anything behind an element changed.
- 5.3 Reuse the blur when nothing did.
- 5.4 Reuse the blur while glass moves over something that did not change, such
  as a bubble sliding along a bar. One blur for the whole slide.
- 5.5 Share one copy between elements where that is safe.
- 5.6 Test hard cases: scrolling, video, many elements, a 4K window.

**Stage 6: Version 0.1**
- 6.1 Review the public API as if you were writing Meniscus.
- 6.2 Test resizing, several windows, changed scaling and a lost graphics device.
- 6.3 Write the documentation for users of the fork.
- 6.4 Try moving to a newer GPUI with `docs/updating-gpui.md`.
- 6.5 Publish 0.1.

## Notes for later stages

- **Meniscus:** `glass/card` (stage 4) holds the card's shaders, values and notices only
  until Meniscus takes them over. Then delete it here.
- **Not in stage 4:** the springs, morphing, the slow changes of adaptive glass, and the
  light of the hybrid card that follows the pointer.
- **Stage 5:** a shader's values never decide whether a copy or blur can be reused. The
  copy, the strength and the gamma do. A reading (task 4.10) needs a new copy only if
  something behind the glass changed.
- **Stage 5:** stage 2 copies every backdrop in every frame. The copy step is
  the one place to return a kept copy. Backdrops in one batch never overlap
  each other's area read (task 2.6), so they may be copied together.
- **Stage 5, weak blur over large areas:** version 0.1 allows weak glass (below
  strength 4 at 2x) only on small areas. On the AMD chip the whole window at 3.5
  takes 52 ms, and a 60 Hz frame is 16.7 ms. See
  [the known limit](docs/performance.md#known-limit-in-version-01-weak-glass-only-on-small-areas).
  Look at it again in two ways, and measure both on the AMD chip:
  - Reuse the blur when the background does not change (5.3). This does not help
    while the background moves.
  - A faster method that stays exact, such as a compute shader that keeps pixels
    in shared memory, so that neighbours do not read them again. Not tried yet.
- **Stage 6:** GPUI's renderer code changed a lot right after 0.3.0, so expect
  conflicts. Consider proposing the backdrop to GPUI.
