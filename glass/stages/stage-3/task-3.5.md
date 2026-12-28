# Task 3.5: Measure the speed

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
   - a line for task 3.6 to add its own table below.

   Run it three times and give the spread. A fast card slows its clock down when
   it has little to do, so small times jump around: say which ones cannot be
   trusted. If the PC also has a graphics chip in its processor, say so. It would
   tell more about an ordinary laptop than an RTX 5090, but do not change
   `get_adapter` for it.

6. **A window without glass costs nothing extra.** The scene "Page" must have the
   same number of shader runs as on the commit where `glass/0.3` left GPUI
   0.3.0. If that is hard to run, say why, and show it from the code.

## Out of scope
Making anything faster (task 3.6). Limits (task 3.6). Speed on WARP: it says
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

### Count the work sent to Direct3D

Put five `u64` fields in a thread-local `Cell` in a new
`directx_renderer/glass_backdrop/counts.rs`. Rendering is synchronous on the
calling thread. Each test reads its own frame immediately after `render`.
The benchmark has one window and reads the last frame on that same thread.
This keeps parallel tests separate and avoids adding fields to GPUI or losing
counts when a larger pane replaces `Scratch` mid-frame.

- Reset all five at entry to `release_unused_backdrop`, the first call in
  `D3D11Renderer::render`, before checking whether the scene has backdrops.
- In `DirectXResources::copy_backdrop`, immediately after
  `CopySubresourceRegion`, add one copy and `width × height` copied pixels.
  These dimensions come from the clipped, outward-rounded `D3D11_BOX`.
  An empty intersection returns before this point.
- Inside the `draw` closure in `blur_backdrop`, on each successful
  `draw_range_with_texture`, add one step, the draw viewport's area in
  blurred pixels and that area times `1 + 2 × passes[index].radius` in
  reads. Widen before multiplying. The viewport covers the current copy.
  The shader loads the centre and two samples at each distance through the
  inclusive radius, even at clamped edges. Count each axis separately.
  Zero blur returns before both. The final pane draw contributes no blur work.
- Gate the module declaration and each reset and update with
  `#[cfg(any(test, feature = "bench-support"))]`. Put a documented,
  bench-only associated function on `D3D11HeadlessRenderer` in that module
  returning the five values in table order. A normal build, including a
  dependency built with only `test-support`, has no storage, arithmetic,
  calls or accessor. Check the gates and run the normal locked check below.

### One renderer test with literal answers

Register a test beside `backdrop_texture_lifetime` and keep its fixture in
a new sibling file. Use `offscreen_renderer`, resize once to 3840 × 2160,
insert a full-page solid quad and the panes below into a real `Scene`, call
`finish` and render to the same target. The quad stands in for the page
because text has no effect on these five counts. Use the window as content
mask, double the logical coordinates and strengths, set zero offset and use
`blur_reach` for the actual pane's reach. The old lifetime fixture adds
four extra pixels and a shift, so it would give different areas.

Write the arithmetic in test comments and compare with literal totals.
At 2× the radius r is ceil(6 × logical strength). Add r on each side and
clip to the target. For a nonzero blur of area A the two passes write 2A
pixels and read 2A × (2r + 1). The sharp card only copies.

| Test frame | Copy dimensions in device pixels | Copies | Copied pixels | Steps | Blurred pixels | Reads |
|---|---|---:|---:|---:|---:|---:|
| Page | — | 0 | 0 | 0 | 0 | 0 |
| Sharp card | 800 × 600 | 1 | 480,000 | 0 | 0 | 0 |
| Card 3 | 836 × 636, r 18 | 1 | 531,696 | 2 | 1,063,392 | 39,345,504 |
| Card 10 | 920 × 720, r 60 | 1 | 662,400 | 2 | 1,324,800 | 160,300,800 |
| Card 20 | 1040 × 840, r 120 | 1 | 873,600 | 2 | 1,747,200 | 421,075,200 |
| Bar and bubble | Sum below | 2 | 380,944 | 4 | 761,888 | 86,519,456 |
| Six panes | Sum below | 6 | 1,093,688 | 12 | 2,187,376 | 293,712,176 |
| Clipped 3 | 178 × 118, r 18 | 1 | 21,004 | 2 | 42,008 | 1,554,296 |

| Part | r | Width × height = A | Reads over both passes |
|---|---:|---|---:|
| Bar 10 | 60 | 1400 × 248 = 347,200 | 694,400 × 121 = 84,022,400 |
| Bubble 3 | 18 | 228 × 148 = 33,744 | 67,488 × 37 = 2,497,056 |
| Pane 3 | 18 | 436 × 276 = 120,336 | 240,672 × 37 = 8,904,864 |
| Pane 3.5 | 21 | 442 × 282 = 124,644 | 249,288 × 43 = 10,719,384 |
| Pane 6 | 36 | 472 × 312 = 147,264 | 294,528 × 73 = 21,500,544 |
| Pane 10 | 60 | 520 × 360 = 187,200 | 374,400 × 121 = 45,302,400 |
| Pane 11.8 | 71 | 542 × 382 = 207,044 | 414,088 × 143 = 59,214,584 |
| Pane 20 | 120 | 640 × 480 = 307,200 | 614,400 × 241 = 148,070,400 |

The clipped pane is 100 × 60 at (−20, −10) logical. Its visible 160 × 100
device pixels gain 18 only on the right and bottom. Render Six panes twice
consecutively and check both against the same literals. End with Page again
to prove a glass-free frame clears all counts. Omit both whole-window cases
from the test. Temporarily add one spurious step, record the failure, undo
it and rerun clean.

### Keep the benchmark separate

Add the unpublished workspace member `glass/benches` with package name
`glass-benches`, an empty library and a `blur` bench with `harness = false`
and `required-features = ["bench-support"]`. Default features are empty.
Only the crate's opt-in `bench-support` enables its optional Windows
dependencies (`criterion`, `image`, `gpui`, `gpui_platform_windows`) and
forwards `gpui/bench-support` and `gpui_platform_windows/bench-support`.
Windows' default `d3d11` forwards this to the renderer. No unconditional
dev-dependency enables a feature. An ordinary `--workspace` run therefore
skips the target and activates none of these edges. Use `cfg_select!` for
the Windows entry point and an empty `main` elsewhere, even with the feature.

Add a small PowerShell check in the new crate using
`cargo tree --locked -e normal,build,dev,features`. Check the default workspace
for unwanted GPUI/D3D11 `bench-support` and the selected
`-p glass-benches --features bench-support` graph for D3D11 benchmark support
and zero `test-support` occurrences. Run the benchmark alone.

### Build and measure nine inputs

Use the dashboard's `#[gpui::bench]` inputs, `bench_group!` and `bench_main!`
with ten samples, 500 ms warmup, two seconds measurement and plots off.
Two details need a Windows adapter inside the benchmark crate.

1. The macro resolves `gpui_platform::bench_text_system` and
   `gpui_platform::current_headless_renderer` in the calling module. Import
   the local adapter there as `gpui_platform`. The stock text factory uses
   `current_platform(true)`, which selects `NoopTextSystem` on Windows.
   Supply task 1.2's `gpui_platform_windows::text_system()`, load the bundled
   IBM Plex Sans Regular once before lookup and select grayscale in the app.
2. Wrap the Windows crate's re-exported `D3D11HeadlessRenderer` in a
   forwarding `PlatformHeadlessRenderer`. `BenchReport` prints GPU p50 and
   p95 but omits the minimum. On each `take_gpu_stats`, replace a thread-local
   sample summary with the minimum valid `frame_times` value and frame count
   from the shader vectors, then return the stats unchanged. Read it right
   after `cx.bench_renderer`. Its final drain replaces the discarded setup
   drain. Combine these minima across Criterion calls per named input and
   print once per input with the last frame's five counters, checking those
   counts agree across calls. Keep disjoint timestamps out and report missing
   data explicitly. No extra queries, waits, readbacks or printing inside timing.

Use `add_empty_window`, `simulate_resize` to 1920 × 1080 logical and
`replace_root` with one uncached view. Prepare text outside timing. Draw
36 rows of three 640 × 30 coloured cells with fixed ASCII labels in 14 px
IBM Plex Sans. Paint an absolute full-size canvas last, using
`Window::paint_blurred_backdrop` with zero extra reach. Coordinates below
are logical top-left corners.

- **Page** leaves the canvas empty.
- **Sharp card and Card** put one 400 × 300 pane at (760, 390) over Page,
  in separate runs at 0, 3, 10 and 20.
- **Bar and bubble** paint 640 × 64 at (640, 508) at 10 over Page, then
  96 × 56 at (912, 512) at 3. Its copy sees the finished bar and the
  surrounding page. Add no label between them.
- **Six panes** place 200 × 120 panes at x = 220, 860, 1500 and y = 210, 750,
  in row order at 3, 3.5, 6, 10, 11.8 and 20. Even the expanded rectangles
  are disjoint and inside the window. Each sees only Page.
- **Whole window** covers Page at (0, 0) at 10 or 20. Each copy clips to
  3840 × 2160, giving one copy, 8,294,400 copied pixels, two steps,
  16,588,800 writes and 2,007,244,800 or 3,997,900,800 reads respectively.

Warm the window and glyph atlas with a full refresh and drain setup work.
Check 2× scale, real glyph sprites, quads and the expected panes in
`rendered_scene()`. Call `window.refresh()` and `cx.notify()` every step.
Outside timing check that root renders and submitted frames match the step
count and that the last scene matches a fresh full redraw. Take the counter
snapshot before that extra redraw.

### Verify Page and report

The release and last pre-fork commit is `531fd5df` (`v0.3.0`). Its Windows
`current_headless_renderer` returns `Ok(None)`. In a temporary copy under
`target`, use that release with just the headless and DirectWrite support
from tasks 1.1 and 1.2 (the pre-glass source at `fcb15d0c`). Verify the
diff against the tag. Run the identical Page fixture there, omitting only
references to unavailable glass APIs and counters. Match the build profile,
dependencies, GPU, font, scale, glyphs and quads. Compare vertex and fragment
invocations per frame by hand, including the reported ranges. Record both
pairs and investigate any difference. Page must also have five zero counts.

Show why the comparison applies to the tag. With no backdrops,
`order_bounds` keeps clipped bounds, layer splitting is unchanged and the
empty iterator emits no batch. `opaque_quad_range` gives `0..quads.len()`,
so the reverse draw starts at the same last index with the same count.
The remaining quad and glyph draws, depths and original HLSL are unchanged.
No copy or blur is issued. This checks per-frame GPU work. It makes no
claim about identical CPU timings or the one-time backdrop pipeline setup.

Run `cargo bench --locked -p glass-benches --features bench-support --bench blur`
first with `-- --test`, then `-- --quick`, then three times serially on
hardware, with a five-minute timeout per run. In ≤100 lines of
`glass/docs/performance.md`, give that command, Windows build, actual GPU,
driver and any integrated GPU. Leave `get_adapter` alone. In one table give
the five counts, both shader counts, GPU p50/p95/min, CPU `window draw` p50
and paired differences from Page. Show the median and range across runs,
mention warmup/calibration and absence of vsync, flag clock noise and name
the slow cases against frame budgets. Leave space for 3.6. No timing gates.

Run all checks under **Done when**, including both clippy feature settings
for the new crate. Compare screenshot measurements with 3.2–3.4 and check
the renderer test on local WARP for correctness only. Record GitHub's
separate renderer result when available, untested targets and the zero-context
diff of existing GPUI files in **Result**.

### Existing files to change during implementation

| File | Estimated lines |
|---|---:|
| `Cargo.toml` | +1 member |
| `Cargo.lock` | +10 for one local package |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` (fork) | +10–15 for module declarations, reset, copy count and test registration |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs` (fork) | +5–8 around the draw result |

All other implementation files are new. No edits to `headless.rs`,
`directx_renderer.rs`, GPUI's benchmark machinery, shaders or workflows.

## Plan review
**GO**, with the six points under "While building". They are part of the plan
now and need no new one. Point 1 is a real mistake: the feature check would fail
although nothing is wrong.

I built the planned benchmark in a temporary copy of the repository, with a
simpler page, and ran all nine inputs once on this PC's RTX 5090. I ran the page
without glass on the source from before the glass too. I did not write the
counters, so the "one step too many" check is still yours. I did not run GitHub,
the format check or the workspace tests. Nothing in this repository changed
except this section.

### The five questions

**1. Counted where the work is issued, from the sizes really used: yes.**
- The copied area comes from the same `D3D11_BOX` that Direct3D gets.
- The blurred area comes from the viewport that is set for the draw.
- The reads come from the `radius` that is sent to the shader. Direct3D cannot
  count reads. But `glass_blur.hlsl` reads `1 + 2 × radius` times for every
  pixel, also at the edges, so the number is right.
- A copy outside the window and a blur of 0 both return before they are counted.

**2. The hand-worked counts are right: yes.** I calculated every row, every part
and both whole-window cases again with a script of my own. All are the same,
also the radius of 71 for 11.8.

The graphics card confirms the blurred pixels and the steps. Its extra shader
runs, compared with Page, must be the blurred pixels plus the pixels of the
panes. Its extra vertices must be 4 for each blur step and each pane:

| Scene | Extra fragment runs | Blurred + pane pixels | Extra vertices |
|---|---:|---:|---:|
| Sharp card | 480,000 | 0 + 480,000 | 4 |
| Card 3 | 1,543,392 | 1,063,392 + 480,000 | 12 |
| Card 10 | 1,804,800 | 1,324,800 + 480,000 | 12 |
| Card 20 | 2,227,200 | 1,747,200 + 480,000 | 12 |
| Bar and bubble | 947,232 | 761,888 + 185,344 | 24 |
| Six panes | 2,763,376 | 2,187,376 + 576,000 | 72 |
| Whole window, 10 and 20 | 24,883,200 | 16,588,800 + 8,294,400 | 12 |

**3. Normal builds and `--workspace` runs have no counters and no
`bench-support`: yes for the renderer, not for GPUI itself.**
- With the new crate added, a workspace build gives `gpui_renderer_d3d11` only
  `test-support`, and `glass-benches` no features at all.
- `gpui` already has `bench-support` in a workspace build. It comes from the
  dev-dependencies of `gpui_renderer_wgpu`, not from us. See point 1.
- The renderer's own unit tests do contain the counters, through `cfg(test)`.
  That is what the task asks for.

**4. The scenes match the table: yes.** Sizes, strengths, window and scale are
right. The six areas read do not touch and stay inside the window. The bubble
lies fully on the bar. Every frame was drawn in full.

**5. "A window without glass costs nothing extra" is really shown: yes, for the
work on the graphics card.** I ran the same page on `fcb15d0c` and on this branch:

| Page | Vertex runs | Fragment runs | GPU p50 | CPU `window draw` p50 |
|---|---:|---:|---:|---:|
| Before the glass | 14,256 | 9,059,796 | 0.039 ms | 0.287 ms |
| This branch | 14,256 | 9,059,796 | 0.039 ms | 0.295 ms |

The runs were the same in every frame. Using `fcb15d0c` is fair: compared with
0.3.0 it changes nothing in `crates/gpui` or `shaders.hlsl`. Shader runs do not
show an extra copy, so the five zero counts are needed too. The plan has both.
The CPU times are from one run each, so 0.008 ms says nothing yet. See point 3.

### While building

1. **Correct the feature check.** It has two mistakes:
   - It must not look for `bench-support` on `gpui` in the workspace. Look only at
     `gpui_renderer_d3d11`, `gpui_platform_windows` and `glass-benches`.
   - `cargo tree -e features` never shows `bench-support` on the renderer, even when
     it is on. Print the features of each package instead:
     `cargo tree --locked -e normal,build,dev -f "{p} [{f}]"`, once with
     `--workspace` and once with `-p glass-benches --features bench-support`.

   Leave out the PowerShell script. Nothing would run it. Put the two commands and
   what they show in "Result".
2. **Compare the counts with the graphics card,** as in the table under question 2,
   and put it in "Result". It is the only check of the counters that does not use
   our own numbers. It costs nothing, because the benchmark prints both.
3. **Give the times of Page before and after the glass as well,** next to the
   shader runs, from three runs each. The person wants to know that a window
   without glass is not slower, and you run that page anyway. Do not promise that
   the CPU times are equal.
4. **Prove which graphics card was measured.** This PC also has AMD Radeon
   graphics in the processor. The renderer logs `Using GPU: ...`, but the benchmark
   has no logger. Add `env_logger` to the optional Windows dependencies, and do one
   run with `-- --test` and `RUST_LOG=gpui_renderer_d3d11::directx_devices=info`.
   Leave the log off while measuring.
5. **Also run the renderer tests with the feature on:**
   `cargo nextest run --locked -p gpui_renderer_d3d11 --features bench-support`.
   The checks under "Done when" never run them with both kinds of `cfg` together.
6. **Keep `performance.md` readable.** Five counts, two shader runs, four times,
   the differences and the ranges do not fit in one table. Make two: work and time.
   Write the counts there in millions. The test has the exact numbers.

### What to expect

One run on the RTX 5090, only to compare with. Your page has other text.

| Scene | GPU p50 | GPU p95 |
|---|---:|---:|
| Page | 0.039 ms | 0.042 ms |
| Sharp card | 0.046 ms | 0.050 ms |
| Card 3 | 0.071 ms | 0.076 ms |
| Card 20 | 0.229 ms | 0.424 ms |
| Bar and bubble | 0.108 ms | 0.114 ms |
| Six panes | 0.272 ms | 0.291 ms |
| Whole window 10 | 0.771 ms | 1.255 ms |
| Whole window 20 | 1.491 ms | 2.210 ms |

- **Nothing is too slow on this card.** Say that plainly. Do not call a strength
  slow because it might be slow on a laptop. Say that this was not measured.
- **The 95th percentile can jump:** at Card 20 it is almost twice the median. That
  is the kind of number to mark as not trusted.
- **The benchmark draws faster than the card can follow** in the whole-window
  scenes. I feared that the waiting frames would pass the 30 second limit of the
  queries. They do not: the longest wait was 0.11 seconds.
- One run of all nine inputs takes about 55 seconds.
- **The count test is fast enough for GitHub.** Its ten frames took 0.5 seconds on
  WARP on this PC, which has 32 threads. GitHub has far fewer, but the limit is 60
  seconds.

## Result

### Counters and test

I wrote `backdrop_work_per_frame` first. It renders ten frames on one
3840 × 2160 target and compares all five counters with the hand calculations
in `count_test.rs`. I ran this command four times.

```powershell
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture backdrop_work_per_frame
```

1. Before implementation it failed to compile with E0432, missing `super::counts`.
2. With the counters it passed.
3. I added one extra step on the first blur draw of each frame. Nextest failed
   on Card 3, with only the step count different.
4. I restored `frame.steps += 1` and the test passed again.

```text
assertion `left == right` failed: card 3
  left: [1, 531696, 3, 1063392, 39345504]
 right: [1, 531696, 2, 1063392, 39345504]
```

The counter module and each call compile only under
`any(test, feature = "bench-support")`. The current thread's totals reset
before checking for backdrops. They use the issued copy box, each successful
blur draw's viewport and the radius uploaded for that draw. The benchmark
reads them on the same thread before its final comparison redraw.
No changes to the shaders, saved images, limits or production adapter choice.

### Feature isolation

```powershell
cargo tree --locked -e normal,build,dev -f "{p} [{f}]" --workspace
cargo tree --locked -e normal,build,dev -f "{p} [{f}]" -p glass-benches --features bench-support
```

| Package | Workspace | Benchmark alone |
|---|---|---|
| `glass-benches` | none | bench-support |
| `gpui_platform_windows` | d3d11, default, with and without test-support | bench-support, d3d11, default |
| `gpui_renderer_d3d11` | test-support | bench-support |

The benchmark tree contains zero occurrences of `test-support`. GPUI itself
already gets `bench-support` in the workspace from the wgpu renderer's
dev-dependencies. That feature does not propagate back to D3D11.

### Windows measurements

I ran these commands from the root in Developer PowerShell. The smoke log
identified NVIDIA GeForce RTX 5090 and Direct3D 11.1 for all nine inputs.
I checked the GPU names and Windows build with `Get-CimInstance` and
`Get-ItemProperty`, and the driver with `nvidia-smi`.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo bench --locked -p glass-benches --features bench-support --bench blur -- --test
Remove-Item Env:RUST_LOG
cargo bench --locked -p glass-benches --features bench-support --bench blur -- --quick
cargo bench --locked -p glass-benches --features bench-support --bench blur
```

I used a 295-second process timeout per invocation. Both smoke and quick
runs passed. The adapter in `glass/benches` supplies DirectWrite and the
bundled IBM Plex Sans, and saves the shortest valid GPU time from the
same samples GPUI reports. The benchmark checked 2× scale, 108 quads,
glyph sprites, pane count, a root render and GPU submission per step,
stable work across samples and a final scene equal to a fresh redraw.

**Before glass.** At `531fd5df` (GPUI 0.3.0) Windows has no headless
renderer. I used `git archive` of `fcb15d0c` under `target/glass-35/pre`.
Windows tar could not create the licence and README symlinks, so I copied
their target files into place. `git diff --stat 531fd5df fcb15d0c -- crates`
showed just the platform and renderer changes for tasks 1.1 and 1.2.
There was no diff in `crates/gpui` or the original `shaders.hlsl`.
I added the same benchmark to that copy, replaced the unavailable glass
call with an unreachable branch, omitted the backdrop list and used a
zero placeholder for the unavailable counters. Only the current build's
counters are evidence. The lockfiles differ only by the screenshot package.

I repeated the smoke and quick commands there with the `Page` filter.
The log confirmed the same GPU. With separate build directories and
logging off, I ran the following pair three times in order, one process at
a time. The [performance report](../../docs/performance.md) gives all nine
inputs and run-to-run ranges.

```powershell
# In the pre-glass copy
cargo bench --locked -p glass-benches --features bench-support --bench blur -- Page
# In this checkout
cargo bench --locked -p glass-benches --features bench-support --bench blur
```

Times are milliseconds in run order. Both shader counts were constant
in every frame.

| Page | Vertex | Fragment | GPU p50 | GPU p95 | CPU draw p50 |
|---|---:|---:|---|---|---|
| Before glass | 20,736 | 9,241,776 | 0.043 / 0.043 / 0.043 | 0.046 / 0.046 / 0.046 | 0.412 / 0.411 / 0.410 |
| This branch | 20,736 | 9,241,776 | 0.043 / 0.043 / 0.043 | 0.048 / 0.047 / 0.046 | 0.421 / 0.418 / 0.419 |

**Page follow-up after review.** In the first three pairs I always ran
the pre-glass build first. The second run took 9, 7 and 9 µs longer on
the processor. That fixed order made it impossible to separate a build
difference from a change in conditions between runs.

I repeated Page alone using the two optimized executables in
`target/glass-35/pre-out` and `target`. I alternated which build ran
first in each pair. The first series let Windows choose among all 32
logical processors. For the second I set the benchmark process's
`ProcessorAffinity` to `0xFFFF` at launch and verified the mask, limiting
both builds to logical processors 0–15. I left the rest of the PC alone.

For each series I ran both programs with the following arguments, one at
a time, with the same 295-second timeout. The smoke logs confirmed the
RTX 5090 and Direct3D 11.1. Logging was off for quick and full runs.

```text
--bench Page --discard-baseline --test
--bench Page --discard-baseline --quick
--bench Page --discard-baseline
```

All 32 full runs passed. Each entry below is the median CPU `window draw`
time in microseconds for one full run. Before means `fcb15d0c` and after
means this branch. The first build in each pair was the same in both series.

| Pair | Ran first | All, before | All, after | 0–15, before | 0–15, after |
|---|---|---:|---:|---:|---:|
| 1 | Before | 381 | 386 | 406 | 408 |
| 2 | After | 382 | 383 | 389 | 416 |
| 3 | Before | 378 | 384 | 389 | 400 |
| 4 | After | 380 | 385 | 409 | 395 |
| 5 | Before | 381 | 383 | 390 | 414 |
| 6 | After | 402 | 393 | 390 | 415 |
| 7 | Before | 381 | 384 | 403 | 416 |
| 8 | After | 380 | 384 | 414 | 395 |
| **Median** | | **381** | **384** | **396.5** | **411** |

With normal scheduling the median of the paired differences was +3.5 µs
(−9 to +6). With the restricted set it was +12 µs (−19 to +27). The
architect's [alternating comparisons](#review) found 380 µs before and
379.5 µs after on full runs and 414 µs for both builds on the first
half of the cores. The original 7–9 µs gap is smaller than the 24 µs
spread of the pre-glass build alone with normal scheduling. Core selection
and other changes in load can affect timing. We cannot identify which
affected the first three pairs or isolate a repeatable CPU cost of glass
from these runs. Both builds recorded about 443 allocations per frame.

The architect's second review repeated this with more pairs and found a
repeatable cost of about 4 µs. Its cause was not found. It replaces the
earlier conclusion that there was no difference.

All 32 GPU medians were 43 µs. Every frame had 20,736 vertex and
9,241,776 fragment shader invocations, and the current build always
reported zero for all five glass counters on Page.

With no backdrops, scene ordering keeps the same clipped
bounds and layer splits. The empty iterator adds no batches.
`opaque_quad_range` returns the full range, so the reverse draw starts
at the same last quad with the same length. The remaining quad and
glyph draws and depth assignments are unchanged. This comparison excludes
one-time pipeline setup.

**Integrated graphics.** The [architect's short AMD run](#the-amd-chip)
used a temporary renderer copy on this PC. I used those figures in the
plain-language summary, rounded to milliseconds. The 267 ms estimate
for whole-window blur at 20 comes from only a few frames. The detailed
timing table still reports the three original RTX runs. No laptop was tested.

### Check against Direct3D

Across all three runs (113,425 frames on this branch), each scene
had identical counts in every sample. I compared the actual pipeline
statistics with the counters by subtracting Page. Each draw uses four
vertices, including the final pane draw. Fragment invocations should increase by
the blur writes plus the visible pane areas, counting overlaps twice.
Both comparisons matched exactly in all three runs.

| Input | Vertex | Fragment | Extra vertices | 4 × (steps + panes) | Extra fragments | Writes + pane pixels |
|---|---:|---:|---:|---:|---:|---:|
| Page | 20,736 | 9,241,776 | 0 | 4 × (0 + 0) | 0 | 0 + 0 |
| Sharp card | 20,740 | 9,721,776 | 4 | 4 × (0 + 1) | 480,000 | 0 + 480,000 |
| Card 3 | 20,748 | 10,785,168 | 12 | 4 × (2 + 1) | 1,543,392 | 1,063,392 + 480,000 |
| Card 10 | 20,748 | 11,046,576 | 12 | 4 × (2 + 1) | 1,804,800 | 1,324,800 + 480,000 |
| Card 20 | 20,748 | 11,468,976 | 12 | 4 × (2 + 1) | 2,227,200 | 1,747,200 + 480,000 |
| Bar and bubble | 20,760 | 10,189,008 | 24 | 4 × (4 + 2) | 947,232 | 761,888 + 185,344 |
| Six panes | 20,808 | 12,005,152 | 72 | 4 × (12 + 6) | 2,763,376 | 2,187,376 + 576,000 |
| Whole window 10 | 20,748 | 34,124,976 | 12 | 4 × (2 + 1) | 24,883,200 | 16,588,800 + 8,294,400 |
| Whole window 20 | 20,748 | 34,124,976 | 12 | 4 × (2 + 1) | 24,883,200 | 16,588,800 + 8,294,400 |

This independently checks the steps and blur writes. Direct3D's pipeline
statistics cannot see copy sizes or texture loads. For example, the two
whole-window cases run the same number of shaders but issue 2,007,244,800
and 3,997,900,800 blur reads respectively.

### Other checks

| Command | Result |
|---|---|
| `cargo check --offline -p glass-benches` | Passed and added only the new package to the lock |
| `cargo build --locked --profile bench -p glass-benches --features bench-support --lib` | Passed |
| `cargo check --locked -p gpui_renderer_d3d11` | Passed with no renderer warnings |
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 74 passed, 0 skipped |
| `cargo nextest run --locked -p gpui_renderer_d3d11 --features bench-support` | 16 passed, 0 skipped |
| `cargo fmt --all --check` | Passed |
| `rustfmt --edition 2024 --check glass/benches/benches/windows/mod.rs` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-benches --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-benches --all-targets --features bench-support -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 878 passed, 3 skipped |
| `git diff --check` | Passed |

All 59 screenshot tests matched the earlier RTX results. All 27 exact
comparisons and 11 saved references had zero changed pixels. The Gaussian
maximum stayed at 2 inside the strongest blur and both 2× motion tests,
0 outside and at most 1 inside every other case. Mixed panes in paint
order gave 1, 1, 0, 1, 1, 1 in all four layouts. The wrong-order controls
matched 3.3 and 3.4. Both translucent tests gave alpha 128 and error 0.

For local WARP I copied the renderer into `target/glass-35/warp/renderer`,
reused the temporary workspace manifest from 3.4 and seeded its lock
from the current lock. `git diff --no-index` confirmed only the one-line
adapter filter differed. I ran the renderer tests for correctness only.

```powershell
$env:CARGO_TARGET_DIR = (Resolve-Path target).Path
cargo test --offline --manifest-path target/glass-35/warp/Cargo.toml -p gpui_renderer_d3d11 -- --nocapture --test-threads=1
```

All 15 passed, including the count test. The adapter query confirmed
Microsoft Basic Render Driver. On both devices the debug layer reported
zero messages in both frames. Cargo still warns about the existing unused
`workspace.package.publish` field. I tested Windows only and skipped
GitHub as requested.

### Every changed line in existing GPUI files

The upstream files gained one workspace member and eleven lockfile lines.
The other two existing files belong to the fork.

<details>
<summary>git diff --unified=0 -- Cargo.lock Cargo.toml crates</summary>

```diff
diff --git a/Cargo.lock b/Cargo.lock
index 431efd14..f5851a57 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -2089,0 +2090,11 @@ dependencies = [
+[[package]]
+name = "glass-benches"
+version = "0.1.0"
+dependencies = [
+ "criterion",
+ "env_logger",
+ "gpui",
+ "gpui_platform_windows",
+ "image",
+]
+
diff --git a/Cargo.toml b/Cargo.toml
index 668a7644..acbdb54f 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -22,0 +23 @@ members = [
+    "glass/benches",
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index 77295c1c..02a90bd4 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -1,0 +2,2 @@ pub(super) mod blur;
+#[cfg(any(test, feature = "bench-support"))]
+mod counts;
@@ -132,0 +135,2 @@ impl DirectXResources {
+        #[cfg(any(test, feature = "bench-support"))]
+        counts::copy(width, height);
@@ -192,0 +197,2 @@ impl D3D11Renderer {
+        #[cfg(any(test, feature = "bench-support"))]
+        counts::reset();
@@ -253,0 +260,2 @@ impl D3D11Renderer {
+#[cfg(test)]
+mod count_test;
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
index 957b9e70..6df97309 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
@@ -174 +174 @@ impl D3D11Renderer {
-            pipeline.draw_range_with_texture(
+            let result = pipeline.draw_range_with_texture(
@@ -181 +181,6 @@ impl D3D11Renderer {
-            )
+            );
+            #[cfg(any(test, feature = "bench-support"))]
+            if result.is_ok() {
+                super::counts::blur(&viewport, passes[index as usize].radius);
+            }
+            result
```

</details>

## Review
### Second review

**CHANGES**, but only two pieces of text, given below. The mistake behind them is
mine. Paste them in and this task is **GO**. I do not have to read it again.

#### What is good

| Point of the first review | Result |
|---|---|
| 1. "In plain words", at most ten lines | Done. The three questions of the person can be answered from it |
| 2. "Too slow" was judged only on an RTX 5090 | Done, with the AMD chip, the laptop and task 3.6 directly after it |
| 3. The comparison in alternating order | Done, with 16 pairs. I calculated the medians and differences again and they are right. The conclusion is not, see below |
| 4. At most 100 lines | 99 |

The numbers of the AMD chip are the same as in my review. The other tables did not
change. No code changed since the first review, so its checks still count.

#### What is wrong: the extra processor time is small, but real

My first review said that a window without glass costs nothing extra that can be
measured. **That was wrong.** The implementer's own numbers made me doubt it: with
normal scheduling the version with glass was slower in 7 of the 8 pairs. So I measured
again, with more runs and other builds, always in changing order:

| Processor time for Page, median | Before the glass | With the glass |
|---|---:|---:|
| 14 pairs, the implementer's two builds | 375.5 µs | 379 µs, slower in all 14 pairs |
| 9 rounds, two builds before and four with glass | 375 and 376 µs | 380 to 381 µs |
| 8 rounds | 377.5 µs | 380 µs |

In the 9 rounds the two groups do not even overlap: 373 to 377 against 378 to 383 µs.
So the glass version takes **about 4 µs longer** (3 to 5). The rest of the first 7 to
9 µs was noise. My earlier 14 pairs showed no difference, and I cannot explain why.

**Where it comes from:** not found. I can only say where it does not come from:
- not from the benchmark: the old benchmark file on this branch gives 380 µs too;
- not from adding the glass item to the scene: that commit (`8be54ae0`) gives
  376.5 µs, the same as before the glass;
- not from the drawing order with reach: without it the time stays 380 µs;
- not from code that is only present: extra code that never runs gives 375 µs.

It may only be that the compiler arranges the same code differently. I did not
prove that.

**I accept it.** It is 1% of the page's own processor time and 0.05% of a 120 Hz frame.
The graphics card does exactly the same work, which is what the task asks for. Nobody
can see or feel 4 µs. Look for the cause only if a later measurement shows 10 µs or
more. But `performance.md` must not say that it is not there.

#### The two changes

**1. In `performance.md`, replace the whole paragraph "Page without glass" with:**

```markdown
**Page without glass** had identical shader counts, zero glass work and
the same 0.043 ms median GPU time in both builds. On the processor it takes
about 4 µs longer than before the glass. That is 1% of its own 0.4 ms and
0.05% of a 120 Hz frame: real, but far too small to notice. The cause was
not found. The rest of the 7–9 µs in the first three pairs was noise,
because the older build always ran first. See the
[repeat comparisons](../stages/stage-3/task-3.5.md#result) and the
[second review](../stages/stage-3/task-3.5.md#second-review).
```

**2. In "Result", add this after "about 443 allocations per frame.":**

```markdown
The architect's second review repeated this with more pairs and found a
repeatable cost of about 4 µs. Its cause was not found. It replaces the
earlier conclusion that there was no difference.
```

#### Still open

- The count test must pass on GitHub. That can only be seen in the pull request.
- The decision about the AMD chip must still go into `task-3.6.md`. That is my work.
- I did not find the logs of the 16 pairs under `target`, so I could check the
  calculations but not the raw numbers. My own runs agree with them.

### First review

Point 3 and "The 9 µs: noise, not glass" are corrected by the second review.

**CHANGES**, only in `glass/docs/performance.md` and "Result". The code, the
counters, the test and the benchmark are good. Do not change them.

The person read `performance.md` and could not answer the three questions from it.
I also measured two things that make parts of it wrong or incomplete: the extra
9 µs are noise, and on slower graphics the blur **is** too slow.

### What to change

**1. Add "In plain words" at the top, at most ten lines.** It is for someone
without graphics knowledge, so no "p50", "reads" or "fragment". Use these facts:

- At 120 Hz a frame may take 8.3 ms. The graphics card and the processor work at the
  same time, and each must finish within it.
- The page without glass takes 0.04 ms on the graphics card and about 0.4 ms on
  the processor. Glass adds almost nothing on the processor.
- What glass adds on the graphics card:

  | Glass | RTX 5090 | Part of 8.3 ms | AMD graphics in the processor |
  |---|---:|---:|---:|
  | One card, strength 10 | 0.08 ms | 1% | 11 ms |
  | A bar with a bubble | 0.07 ms | 1% | 7 ms |
  | The whole window, strength 20 | 1.6 ms | 19% | 267 ms |

- The cost grows with area times strength. Twice as strong costs about twice as
  much. The area includes the border that the blur reads around the glass. So for a
  small card it is a bit more than twice.

**2. Say plainly that "too slow" was judged only on an RTX 5090.** "What stands out"
now says "No strength tested was too slow on this RTX 5090", in bold. That is true,
but it leaves the wrong impression. Say directly after it:
- one card at strength 10 does not fit in a 120 Hz frame on the AMD chip;
- an ordinary laptop was not measured. I expect it between the two, because this
  AMD chip is one of the smallest;
- so full-size blur is not good enough for laptops yet. Task 3.6 must solve that.

You may use my numbers from "The AMD chip" below, as "one run, by the architect".
You do not have to measure it again in this task.

**3. Correct the paragraph about the page without glass.** It says that the processor
time "rose". It did not. Repeat the comparison in alternating order (before, after,
after, before, ...), at least five pairs, and give the numbers in "Result". Then
write in `performance.md` that there is no measurable difference, and why the first
three runs showed one. See below.

**4. Keep the whole file within 100 lines.** It has 81 now.

### The 9 µs: noise, not glass

The runs before the glass always came first, and those with the glass second. I ran
the same two programs, your own builds, in alternating order:

| Processor time for Page, median | Before the glass | With the glass |
|---|---:|---:|
| 10 pairs, short runs | 379 µs | 378.5 µs |
| 4 pairs, full length | 380 µs | 379.5 µs |
| 7 pairs, only the first half of the cores | 414 µs | 414 µs |

- **The same program moves by more than 9 µs by itself.** It took about 414 µs on one
  half of this processor's cores, and 377 to 381 µs on the other half. Windows chooses
  the cores. That, or another change on the PC between the runs, explains 9 µs. I
  cannot say which one it was.
- Code that is never called, added to the version from before the glass, already
  moved the median by 4 µs.
- I also took the glass out of the drawing order (`order_bounds`), the only extra step
  for every item on the page. That gave 414 µs too.
- Both versions ask for the same memory: 443 allocations per frame.

So the promise holds: a window without glass costs nothing extra that can be
measured. Differences below about 3 µs cannot be seen this way.

### The AMD chip

I built the benchmark in a temporary copy with one extra line in the renderer that
skips other cards. The log named "AMD Radeon(TM) Graphics". One run, short:

| Scene | GPU p50 | More than Page |
|---|---:|---:|
| Page | 1.32 ms | |
| Sharp card | 2.05 ms | 0.7 ms |
| Card 3 | 4.71 ms | 3.4 ms |
| Card 10 | **12.74 ms** | 11.4 ms |
| Card 20 | **30.02 ms** | 28.7 ms |
| Bar and bubble | 8.28 ms | 7.0 ms |
| Six panes | **24.13 ms** | 22.8 ms |
| Whole window 10 (a few frames) | **136.6 ms** | 135 ms |
| Whole window 20 (a few frames) | **267.9 ms** | 267 ms |

Bold is more than one 120 Hz frame.

**Decision: yes, task 3.6 measures on this chip too.** Limits chosen on an RTX 5090
alone would allow almost anything. On this chip the reads explain nearly all of the
time, so it shows clearly what smaller copies gain.

**How: a temporary copy of the renderer with that one line,** as was done for WARP in
task 3.4 and here. Nothing in the repository changes, also not `get_adapter`. I
looked at the two other ways:
- **Windows' graphics setting per app** belongs to one program file. The benchmark's
  file name contains a code that can change with a build. The setting is then lost
  without a warning. I did not try it.
- **A switch in the benchmark crate only** is not possible.
  `D3D11HeadlessRenderer::new()` takes no graphics card, and `get_adapter` takes the
  first one that works. It would need a change in the renderer.

For task 3.6, not for now:
- measure every scene before and after on both cards. Run the whole-window cases on
  the AMD chip only with `-- --test`;
- check in the log which card was used;
- choose the limits for use and time with the AMD numbers beside the RTX ones;
- still say that a real laptop was not measured.

These points must go into `task-3.6.md`. That is my work, not the implementer's.

### What I checked

| Question | Result |
|---|---|
| The count test fails with one step too many | Yes. I added one in my own copy: `card 3`, 3 steps instead of 2 |
| A normal build has no counters | Yes. I put a line in `counts.rs` that stops the compiler. The renderer, the renderer with `test-support`, `gpui_platform_windows` and `glass-benches` still built. Only `bench-support` stopped |
| The command in `performance.md` works | Yes. All nine scenes |
| `performance.md` matches the measurements | Yes. I calculated both tables again from the raw logs in `target/glass-35`: every number is right, and so are the 113,425 frames. My own run gave the same counts, and GPU medians within 0.01 ms |
| Nothing else changed | Yes. In GPUI's own files only one line in `Cargo.toml` and eleven in `Cargo.lock`. The rest is the fork's own. The task text and my plan review are unchanged |
| Page has the same shader runs as before the glass | Yes: 20,736 and 9,241,776 |

| Command | Result |
|---|---|
| `cargo fmt --all --check`, and `rustfmt --check` on the new files | Passed |
| `cargo check --locked -p gpui_renderer_d3d11` | Passed, no warnings from the renderer |
| Clippy for the renderer, and for `glass-benches` with and without the feature | Passed |
| Renderer and screenshot tests | 74 passed, 0 skipped |
| Renderer tests with `bench-support` | 16 passed, 0 skipped |
| Workspace tests without `test_keyboard_mapper` | 878 passed, 3 skipped |
| `cargo tree`, the two commands from "Result" | As "Result" says |

Not checked by me: WARP, and the crate on Linux or macOS. From the code it is an
empty `main` there. The count test must still pass on GitHub. That can only be seen
in the pull request.

After these changes I only need to read the text again. The checks do not have to
be repeated if no code changes.
