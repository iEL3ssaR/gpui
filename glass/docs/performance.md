# What a blur costs on Windows

## In plain words
At 120 Hz, the processor and graphics card work in parallel. Each has 8.3 ms to finish a frame.
Without glass, the page takes 0.04 ms on the RTX 5090 and about 0.4 ms on the processor. Glass adds almost no processor time.
Cost grows with blurred area × strength. Twice the strength costs about twice as much, a little more on a small card because the border around it grows too.

| What glass adds | RTX 5090 | Share of 8.3 ms on RTX | AMD graphics in the processor |
|---|---:|---:|---:|
| One card, strength 10 | 0.08 ms | 1% | 11 ms |
| Bar and bubble | 0.07 ms | 1% | 7 ms |
| Whole window, strength 20 | 1.6 ms | 19% | 267 ms |

## Known limit in version 0.1: weak glass only on small areas

**Weak glass over a large area is too slow on a small graphics chip, so version 0.1
does not support it as live glass.** Weak means below 8 device pixels: below strength
4 at scale 2, or below 8 at scale 1. The smaller copies of task 3.6 do not help here,
because such a weak blur stays at full size. The person accepted this limit.

| Weak glass at scale 2 | AMD chip, page included | Fits in a 60 Hz frame (16.7 ms)? | RTX 5090 |
|---|---:|---|---:|
| Input 400 × 44, strength 3.5 | 2.6 ms | Yes | 0.06 ms |
| Card 400 × 300, strength 3.5 | 5.2 ms | Yes | 0.08 ms |
| Whole window, strength 3 | **45 ms** | **No** | 0.34 ms |
| Whole window, strength 3.5 | **52 ms**, about 20 frames per second | **No** | 0.37 ms |

Guide: at most 0.8 million copied device pixels of weak glass per frame, borders
included. That is about one card and two inputs. Task 3.6 must confirm or correct
this number. The architect measured these times in a [temporary copy](../stages/stage-3/task-3.6.md#the-amd-chip),
the whole window in one single frame. The AMD chip is a pessimistic floor; no laptop
was measured. Stage 5 [looks at this again](../roadmap.md#notes-for-later-stages).

## Full-size blur · task 3.5

Run from the root in Developer PowerShell, with games and videos closed.

```powershell
cargo bench --locked -p glass-benches --features bench-support --bench blur
```

The detailed tables cover three runs on 28 December 2026 with an NVIDIA
GeForce RTX 5090, driver 621.14, Direct3D 11.1 and Windows 11 Pro 26H2
build 26300.10251. The AMD figures above come from [one short run by the
architect](../stages/stage-3/task-3.5.md#the-amd-chip) on the same PC.
The whole-window AMD estimate uses only a few frames.

Each frame redraws 108 coloured cells and their labels at 1920 × 1080 logical
pixels, scale 2 (3840 × 2160 on the GPU). Strengths are logical pixels.
The glyph atlas is warm. The offscreen renderer never waits for the display.

The card is 400 × 300. The bubble (96 × 56 at strength 3) samples the
finished bar (640 × 64 at 10). The six separate panes are 200 × 120 each,
at strengths 3, 3.5, 6, 10, 11.8 and 20.

### Work per frame

Pixel counts and shader invocations are in **millions**. Copies and blur
steps are whole counts. Writes include both blur directions. Reads count
the blur shader's texture loads, including repeated samples at the edges.

| Scene | Copies | Copied | Steps | Writes | Reads | Vertex | Fragment |
|---|---:|---:|---:|---:|---:|---:|---:|
| Page | 0 | 0 | 0 | 0 | 0 | 0.020736 | 9.242 |
| Sharp card | 1 | 0.480 | 0 | 0 | 0 | 0.020740 | 9.722 |
| Card 3 | 1 | 0.532 | 2 | 1.063 | 39.346 | 0.020748 | 10.785 |
| Card 10 | 1 | 0.662 | 2 | 1.325 | 160.301 | 0.020748 | 11.047 |
| Card 20 | 1 | 0.874 | 2 | 1.747 | 421.075 | 0.020748 | 11.469 |
| Bar and bubble | 2 | 0.381 | 4 | 0.762 | 86.519 | 0.020760 | 10.189 |
| Six panes | 6 | 1.094 | 12 | 2.187 | 293.712 | 0.020808 | 12.005 |
| Whole window 10 | 1 | 8.294 | 2 | 16.589 | 2,007.245 | 0.020748 | 34.125 |
| Whole window 20 | 1 | 8.294 | 2 | 16.589 | 3,997.901 | 0.020748 | 34.125 |

### Milliseconds per frame

Each cell gives the median of three runs with the low–high range underneath
when it varies at this precision. Δ is the change in p50 from Page in the
same run, then summarized across runs. CPU is GPUI's `window draw`.
GPU times come from Direct3D timestamps. The two can overlap.
The reports include Criterion warmup and calibration.

| Scene | GPU p50 | GPU p95 | GPU min | GPU Δ | CPU p50 | CPU Δ |
|---|---:|---:|---:|---:|---:|---:|
| Page | 0.043 | 0.047<br>0.046–0.048 | 0.032 | — | 0.419<br>0.418–0.421 | — |
| Sharp card | 0.051 | 0.055 | 0.039 | 0.008 | 0.417<br>0.415–0.418 | −0.004<br>−0.004–0.000 |
| Card 3 | 0.075 | 0.079<br>0.078–0.080 | 0.063<br>0.063–0.064 | 0.032 | 0.422<br>0.420–0.423 | 0.002<br>0.001–0.004 |
| Card 10 | 0.123 | 0.127<br>0.127–0.129 | 0.110<br>0.110–0.111 | 0.080 | 0.418<br>0.415–0.419 | −0.002<br>−0.004–0.000 |
| Card 20 | 0.232<br>0.231–0.232 | 0.236<br>0.236–0.238 | 0.219<br>0.219–0.220 | 0.189<br>0.188–0.189 | 0.417<br>0.415–0.418 | −0.001<br>−0.006–−0.001 |
| Bar and bubble | 0.112 | 0.116<br>0.116–0.119 | 0.099 | 0.069 | 0.420<br>0.419–0.422 | 0.001 |
| Six panes | 0.276<br>0.276–0.277 | 0.284<br>0.283–0.286 | 0.263 | 0.233<br>0.233–0.234 | 0.415<br>0.413–0.419 | −0.006<br>−0.006–0.001 |
| Whole window 10 | 0.836<br>0.835–0.840 | 0.865<br>0.862–0.866 | 0.757 | 0.793<br>0.792–0.797 | 0.425<br>0.423–0.427 | 0.004<br>0.004–0.009 |
| Whole window 20 | 1.644<br>1.642–1.644 | 1.693<br>1.686–1.696 | 1.386<br>1.382–1.386 | 1.601<br>1.599–1.601 | 0.433<br>0.430–0.435 | 0.014<br>0.011–0.015 |

### What stands out

**No strength tested was too slow on this RTX 5090.** On the integrated AMD
chip, one card at strength 10 took 12.74 ms including the page, already over
the 8.3 ms budget. Read the AMD numbers as a **pessimistic floor**. The chip
is one of the smallest, so we expect an ordinary laptop to be faster, but we
haven't measured one. Full-size blur isn't ready for laptops yet. Task 3.6 uses
smaller copies and [proposes limits](../stages/stage-3/task-3.6.md#proposed-limits) from a 60 Hz frame (16.7 ms) on this chip.

On the RTX, doubling whole-window strength from 10 to 20 nearly doubles
the reads and GPU time with identical shader counts. Even at 20 the GPU
p95 stayed below 1.70 ms. Six panes took longer than one card at 20
despite reading fewer pixels.

GPU clock speeds vary with load. Treat the sharp card's 8 µs, small CPU
differences and the fastest frame cautiously. The p95 can also vary.

**Page without glass** had identical shader counts, zero glass work and
the same 0.043 ms median GPU time in both builds. On the processor it takes
about 4 µs longer than before the glass. That is 1% of its own 0.4 ms and
0.05% of a 120 Hz frame: real, but far too small to notice. The cause was
not found. The rest of the 7–9 µs in the first three pairs was noise,
because the older build always ran first. See the
[repeat comparisons](../stages/stage-3/task-3.5.md#result) and the
[second review](../stages/stage-3/task-3.5.md#second-review).

Task 3.6 will add its measurements with smaller copies below.
