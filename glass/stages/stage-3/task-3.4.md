# Task 3.4: Measure the speed

**Plan review needed:** yes

## Goal
We know what a blur costs, in work and in time. `glass/docs/performance.md`
holds the first numbers, and a command repeats them.

## Context
Read "How speed is checked" in `glass/docs/architecture.md` and "What it costs"
in `glass/docs/how-gpui-works.md`.

- **What GPUI already measures.** With the feature `bench-support`,
  `D3D11HeadlessRenderer` (`crates/gpui_renderer_d3d11/src/headless.rs`) puts
  Direct3D queries around each frame. `GpuStats` gives the time on the graphics
  card and how often the vertex and fragment shaders ran. `#[gpui::bench]` with
  `cx.bench_renderer` prints both, and the time the CPU spent.
- **What it does not see:** copies, how many pixels each covers, and how many
  pixels a shader **reads**. A blur runs once per pixel but may read a hundred,
  so counting shader runs alone hides most of its cost.
- **An example to follow:** `crates/gpui_platform/benches/dashboard_table.rs`.
  Benchmark windows have scale 2, so a window of 1920 × 1080 px is a 4K picture.
- **Why a new crate.** The root `AGENTS.md` wants benchmarks on `bench-support`
  and not on `test-support`. `glass-screenshot-tests` turns `test-support` on.
- **A trap in Cargo.** Features of all crates in a workspace build are added
  together. Put `bench-support` behind a feature of the new crate, with
  `required-features` on the benchmark, as `crates/gpui_platform/Cargo.toml`
  does. Otherwise `--workspace` test runs switch it on everywhere.

## What is counted and what is timed

**Counted**, per frame. The same on every run and every machine, so a test
checks them:

| Count | Meaning |
|---|---|
| Copies | Backdrops copied |
| Copied pixels | Their areas read, inside the window |
| Blur steps | Draws into a blur texture |
| Blurred pixels | Pixels written by those draws |
| Pixel reads | For each of those draws: pixels written times reads per pixel |

**Timed**, only compared by hand. A test never checks a time:

| Time | From |
|---|---|
| Graphics card, per frame | `GpuStats::frame_times`: median, 95th percentile and lowest |
| CPU, drawing the window | The report of `#[gpui::bench]` |

Also written down, but not checked: the shader runs from `GpuStats`. Waiting for
the screen is not measured.

## Instructions
1. **Counters** in the fork's own renderer files. Compile them only for
   `any(test, feature = "bench-support")`. Reset them at the start of a frame,
   for example in `release_unused_backdrop`, which `render` already calls first.
   Count where the work is issued, from the sizes that are really used, not from
   a formula beside it.

2. **A test for the counts**, next to `backdrop_texture_lifetime`. Work the
   expected numbers out by hand in the test, with a comment. Use the table of
   step 4, except the whole window. Also:
   - a frame without backdrops counts 0 everywhere;
   - strength 0 counts one copy and no blur step;
   - a pane partly outside the window counts only the part inside;
   - drawing the same scene twice gives the same counts.

3. **The benchmark**: a new crate `glass/benches`, named `glass-benches`, with
   `publish = false`. The root `Cargo.toml` gets one line. On other systems it
   must build and do nothing.

4. **The scenes.** Logical pixels, at scale 2, in a window of 1920 × 1080 px with
   a page of text and coloured rectangles. Every frame is drawn in full.

   | Scene | Glass |
   |---|---|
   | Page | None. The others are compared with this one |
   | Sharp card | 400 × 300, strength 0 |
   | Card | 400 × 300, strengths 3, 10 and 20 |
   | Bar and bubble | A bar of 640 × 64 at 10, and a bubble of 96 × 56 on it at 3 |
   | Six panes | 200 × 120 each, apart, at 3, 3.5, 6, 10, 11.8 and 20 |
   | Whole window | 1920 × 1080, strengths 10 and 20: the worst case |

5. **Write `glass/docs/performance.md`**, at most 100 lines, for the person:
   - the command, the graphics card, the driver and the Windows version;
   - one table with, per scene, the counts and the times, and what the glass adds
     to the page without glass;
   - what stands out, in a few sentences, and which strengths are too slow;
   - a line for task 3.5 to add its own table below.

   Run it three times and give the spread. A fast card slows its clock down when
   it has little to do, so small times jump around: say which ones cannot be
   trusted. If the PC also has a graphics chip in its processor, say so. It would
   tell more about an ordinary laptop than an RTX 5090, but do not change
   `get_adapter` for it.

6. **A window without glass costs nothing extra.** The scene "Page" must have the
   same number of shader runs as on the commit where `glass/0.3` left GPUI
   0.3.0. If that is hard to run, say why, and show it from the code.

## Out of scope
Making anything faster (task 3.5). Limits (task 3.5). Speed on WARP: it says
nothing about a real card. Counting reused copies (stage 5). A check of time on
GitHub.

## For the person
Close games and videos before the measurement. Read `performance.md`: is it
clear what is expensive?

## Done when
- [ ] The test of step 2 passes on this PC and on GitHub, with numbers worked
      out by hand.
- [ ] Counting one blur step too many makes it fail. Undo that change.
- [ ] The benchmark runs with one command, given in `performance.md`.
- [ ] `performance.md` has every scene, measured three times on this PC.
- [ ] A normal build has no counters: `cargo check --locked -p gpui_renderer_d3d11`
      passes without warnings.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, with the same measurements as before.
- [ ] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-benches`, the last one also with its `bench-support` feature.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files. Expect one in
      `Cargo.toml`, and `Cargo.lock`.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
