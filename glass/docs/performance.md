# What a blur costs on Windows

## In plain words

**A card, a bar with a bubble and six separate panes each fit the 8.3 ms
budget on the integrated AMD chip.** This leaves the other half of a 60 Hz
frame for the app. At 120 Hz the entire frame takes 8.3 ms. CPU and GPU
work can overlap and each must finish in time.

A stronger blur can now cost less. Each time the renderer halves the
picture it has about a quarter as many pixels to blur, with a shorter
kernel. Between halvings the cost rises again. At scale 2 the first
halving comes at strength 4, the next at 8 and the third at 16.

| What the glass adds to the page | AMD | RTX 5090 |
|---|---:|---:|
| One card at 3.9 | 4.361 ms | 0.035 ms |
| One card at 10 | 1.198 ms | 0.030 ms |
| Bar and bubble | 1.601 ms | 0.043 ms |
| Whole window at 20 | 6.154 ms | 0.096 ms |

**A whole-window blur can still miss 60 Hz.** The AMD chip misses at
3, 3.5 and even 7.99, just before the second halving. A whole-window
animation that passes through those strengths has the same problem.
See the [comparison](#smaller-copies--task-36) and the
[proposed limits](#proposed-limits).

## Known limit in version 0.1: weak glass only on small areas

**Weak glass over a large area is too slow on a small graphics chip, so version 0.1
does not support it as live glass.** Weak means below 8 device pixels: below strength
4 at scale 2, or below 8 at scale 1. The smaller copies of task 3.6 do not help here,
because such a weak blur stays at full size. The person accepted this limit.

| Weak glass at scale 2 | AMD chip, page included | Fits in a 60 Hz frame (16.7 ms)? | RTX 5090 |
|---|---:|---|---:|
| Input 400 × 44, strength 3.5 | 2.6 ms | Yes | 0.06 ms |
| Card 400 × 300, strength 3.5 | 5.2 ms | Yes | 0.08 ms |
| Whole window, strength 3 | **45 ms** | **No** | 0.31 ms |
| Whole window, strength 3.5 | **52 ms**, about 20 frames per second | **No** | 0.34 ms |

These are task 3.6 medians. The two slow AMD rows use three single frames
each. Count the borders and every pane when applying the
[area limits](#proposed-limits). Stage 5 [looks at this again](../roadmap.md#notes-for-later-stages).

## Full-size blur · task 3.5

Run from the root in Developer PowerShell, with games and videos closed.

```powershell
cargo bench --locked -p glass-benches --features bench-support --bench blur
```

The detailed tables cover three runs on 28 December 2026 with an NVIDIA
GeForce RTX 5090, driver 621.14, Direct3D 11.1 and Windows 11 Pro 26H2
build 26300.10251. The AMD figures in task 3.5 came from [one short run by the
architect](../stages/stage-3/task-3.5.md#the-amd-chip) on the same PC.
The whole-window AMD estimate in task 3.5 used only a few frames.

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
haven't measured one. These full-size measurements led to the
[smaller copies](#smaller-copies--task-36) in task 3.6.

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

## Smaller copies · task 3.6

On 29 December 2026 I ran the same 14 scenes with the full-size renderer
from `76ea451a3914` and with Phase A including the corrected work counters.
Both GPUs used Direct3D 11.1 on Windows 11 Pro 26H2 build 26300.10251.
The Ryzen 9 9950X3D's Radeon used driver 32.0.21036.18 and the RTX 5090
used 32.0.16.2114. The page, 2× scale, redraw and sizes are as in task 3.5.
The new input is 400 × 44. See the [run log](../stages/stage-3/task-3.6.md#phase-b-1)
for adapter checks, filters and the restart between rounds.

### What the numbers mean

- Each arrow goes from before to after. A single value is the same at the
  precision shown. Counts are **individual pixels or invocations**, including
  borders. Writes include all halving, Gaussian and expansion draws. Reads
  count shader loads, including four per halving or expansion pixel.
- The two GPUs agreed on every work count and fragment count. Vertex
  invocations were 20,736 on RTX and 21,068 on AMD for Page. Add four for
  each copy and each blur step. The benchmark checked redraws, submissions
  and constant work, and I checked the hardware counts across runs.
- GPU times are **ms including the page**, from D3D timestamps. Before
  and After give the median of three run medians with their range in
  parentheses. Change uses those medians. I subtracted Page within each
  run before taking the median extra time. The p95 and minimum columns
  give the median of the three corresponding statistics.
- **†** marks three separate one-frame `--test` runs on AMD. The table
  gives their median and range, with Page from the corresponding round.
  These comparisons with sustained runs are approximate. There is no
  meaningful tail estimate from three frames.
- Each regular run used ten Criterion samples, 500 ms warmup and a 2 s
  target. GPUI includes calibration and warmup. The offscreen benchmark
  exercises the actual GPU without display sync, input or application work.
  Small changes on identical workloads can come from clocks and load.

### Work per frame on both GPUs

| Scene | Copies | Copied | Steps | Written | Reads | Fragments |
|---|---:|---:|---:|---:|---:|---:|
| Page | 0 | 0 | 0 | 0 | 0 | 9,241,776 |
| Sharp card | 1 | 480,000 | 0 | 0 | 0 | 9,721,776 |
| Input 3.5 | 1 | 109,460 | 2 | 218,920 | 9,413,560 | 9,531,096 |
| Card 3 | 1 | 531,696 | 2 | 1,063,392 | 39,345,504 | 10,785,168 |
| Card 3.5 | 1 | 540,564 | 2 | 1,081,128 | 46,488,504 | 10,802,904 |
| Card 3.9 | 1 | 549,504 | 2 | 1,099,008 | 53,851,392 | 10,820,784 |
| Card 10 | 1 | 662,400 | 2 → 5 | 1,324,800 → 1,021,200 | 160,300,800 → 6,165,840 | 11,046,576 → 10,742,976 |
| Card 20 | 1 | 873,600 | 2 → 6 | 1,747,200 → 1,350,156 | 421,075,200 → 6,135,336 | 11,468,976 → 11,071,932 |
| Bar and bubble | 2 | 380,944 | 4 → 7 | 761,888 → 638,996 | 86,519,456 → 6,029,872 | 10,189,008 → 10,066,116 |
| Six panes | 6 | 1,093,688 | 12 → 24 | 2,187,376 → 1,950,012 | 293,712,176 → 29,703,040 | 12,005,152 → 11,767,788 |
| Whole window 3 | 1 | 8,294,400 | 2 | 16,588,800 | 613,785,600 | 34,124,976 |
| Whole window 3.5 | 1 | 8,294,400 | 2 | 16,588,800 | 713,318,400 | 34,124,976 |
| Whole window 10 | 1 | 8,294,400 | 2 → 5 | 16,588,800 → 12,168,140 | 2,007,244,800 → 73,232,420 | 34,124,976 → 29,704,316 |
| Whole window 20 | 1 | 8,294,400 | 2 → 6 | 16,588,800 → 11,748,204 | 3,997,900,800 → 53,311,836 | 34,124,976 → 29,284,380 |

### AMD Radeon(TM) Graphics

| Scene | Before | After | Change | After − Page | p95 before → after | Min before → after |
|---|---:|---:|---:|---:|---:|---:|
| Page | 1.322 (1.321–1.348) | 1.332 (1.321–1.342) | +0.8% | — | 1.384 → 1.396 | 1.310 |
| Sharp card | 2.049 (2.049–2.071) | 2.053 (2.050–2.059) | +0.2% | 0.727 | 2.173 → 2.165 | 2.032 → 2.031 |
| Input 3.5 | 2.607 (2.605–2.628) | 2.617 (2.615–2.623) | +0.4% | 1.291 | 2.712 → 2.730 | 2.591 → 2.597 |
| Card 3 | 4.698 (4.698–4.719) | 4.731 (4.727–4.735) | +0.7% | 3.403 | 4.813 → 4.850 | 4.677 → 4.703 |
| Card 3.5 | 5.181 | 5.210 (5.210–5.218) | +0.6% | 3.886 | 5.308 → 5.329 | 5.156 → 5.184 |
| Card 3.9 | 5.665 (5.665–5.669) | 5.693 | +0.5% | 4.361 | 5.792 → 5.808 | 5.637 → 5.662 |
| Card 10 | 12.739 (12.739–12.747) | 2.521 (2.519–2.533) | −80.2% | 1.198 | 12.845 → 2.644 | 12.691 → 2.502 |
| Card 20 | 30.015 (29.999–30.015) | 2.552 (2.550–2.560) | −91.5% | 1.228 | 30.179 → 2.664 | 29.964 → 2.534 |
| Bar and bubble | 8.278 (8.278–8.282) | 2.933 (2.922–2.939) | −64.6% | 1.601 | 8.376 → 3.052 | 8.241 → 2.908 |
| Six panes | 24.134 (24.117–24.150) | 6.623 (6.623–6.627) | −72.6% | 5.295 | 24.265 → 6.726 | 24.072 → 6.593 |
| Whole window 3 | 44.597 (44.597–44.630)† | 45.089 (45.023–45.089)† | +1.1% | 43.747 | — | — |
| Whole window 3.5 | 51.151 (51.151–51.380)† | 51.577 (51.544–51.610)† | +0.8% | 50.235 | — | — |
| Whole window 10 | 136.577† | 8.831 (8.831–8.847) | −93.5% | 7.510 | — → 9.060 | — → 8.781 |
| Whole window 20 | 267.780 (267.387–267.780)† | 7.479 (7.475–7.496) | −97.2% | 6.154 | — → 7.729 | — → 7.433 |

### NVIDIA GeForce RTX 5090

| Scene | Before | After | Change | After − Page | p95 before → after | Min before → after |
|---|---:|---:|---:|---:|---:|---:|
| Page | 0.042 (0.042–0.043) | 0.042 (0.042–0.044) | 0.0% | — | 0.044 | 0.030 |
| Sharp card | 0.049 (0.049–0.051) | 0.049 (0.049–0.051) | 0.0% | 0.007 | 0.051 | 0.037 |
| Input 3.5 | 0.060 (0.059–0.062) | 0.060 (0.060–0.063) | 0.0% | 0.018 | 0.062 → 0.063 | 0.048 → 0.049 |
| Card 3 | 0.071 (0.071–0.075) | 0.072 (0.072–0.076) | +1.4% | 0.030 | 0.074 | 0.059 → 0.060 |
| Card 3.5 | 0.073 (0.073–0.078) | 0.074 (0.074–0.079) | +1.4% | 0.032 | 0.076 | 0.062 |
| Card 3.9 | 0.076 (0.076–0.081) | 0.077 (0.077–0.082) | +1.3% | 0.035 | 0.079 | 0.065 |
| Card 10 | 0.115 (0.115–0.123) | 0.072 (0.072–0.075) | −37.4% | 0.030 | 0.118 → 0.075 | 0.103 → 0.061 |
| Card 20 | 0.214 (0.214–0.232) | 0.076 (0.076–0.080) | −64.5% | 0.034 | 0.217 → 0.079 | 0.201 → 0.065 |
| Bar and bubble | 0.106 (0.106–0.112) | 0.085 (0.085–0.089) | −19.8% | 0.043 | 0.110 → 0.089 | 0.094 → 0.073 |
| Six panes | 0.260 (0.260–0.277) | 0.185 (0.185–0.194) | −28.8% | 0.143 | 0.264 → 0.189 | 0.248 → 0.181 |
| Whole window 3 | 0.303 (0.303–0.324) | 0.305 (0.305–0.326) | +0.7% | 0.263 | 0.307 → 0.310 | 0.291 → 0.293 |
| Whole window 3.5 | 0.337 (0.337–0.358) | 0.340 (0.340–0.360) | +0.9% | 0.298 | 0.341 → 0.344 | 0.324 → 0.328 |
| Whole window 10 | 0.828 (0.825–0.829) | 0.140 (0.140–0.149) | −83.1% | 0.098 | 0.856 → 0.143 | 0.760 → 0.127 |
| Whole window 20 | 1.595 (1.594–1.606) | 0.138 (0.138–0.146) | −91.3% | 0.096 | 1.696 → 0.141 | 1.424 → 0.127 |

<details>
<summary>CPU draw time, Criterion time and longest GPU frames in ms</summary>

Draw is GPUI's foreground `window draw`. Criterion measures the host
iteration and can finish before the GPU. Use the timestamps above for
GPU budgets. For regular runs these are medians of the three run
statistics, except for the highest GPU maximum and total GPU sample
count across runs. Dashes mark single-frame mode.

**AMD**

| Scene | Draw p50 | Draw p95 | Criterion | GPU max | GPU samples |
|---|---:|---:|---:|---:|---:|
| Page | 0.398 → 0.401 | 0.651 → 0.653 | 1.244 → 1.252 | 1.873 → 1.959 | 6,978 |
| Sharp card | 0.410 → 0.409 | 0.784 → 0.779 | 1.844 → 1.845 | 2.904 → 3.142 | 5,163 |
| Input 3.5 | 0.490 → 0.503 | 0.793 → 0.792 | 2.242 → 2.257 | 3.400 → 3.656 | 4,338 |
| Card 3 | 0.500 → 0.489 | 0.811 → 0.821 | 3.729 → 3.755 | 5.272 → 5.755 | 2,745 |
| Card 3.5 | 0.483 → 0.503 | 0.795 → 0.793 | 4.016 → 4.035 | 6.205 → 6.087 | 2,580 |
| Card 3.9 | 0.492 → 0.481 | 0.819 → 0.801 | 4.262 → 4.280 | 6.513 → 6.636 | 2,415 |
| Card 10 | 0.455 → 0.470 | 0.865 → 0.784 | 7.484 → 2.201 | 13.369 → 3.572 | 1,371 → 4,503 |
| Card 20 | 0.462 → 0.465 | 0.878 → 0.789 | 7.253 → 2.218 | 30.441 → 3.600 | 876 → 4,503 |
| Bar and bubble | 0.491 → 0.505 | 0.817 → 0.807 | 5.983 → 2.549 | 9.200 → 3.994 | 1,866 → 3,735 |
| Six panes | 0.469 → 0.457 | 0.904 → 0.796 | 9.687 → 4.788 | 24.642 → 7.057 | 1,041 → 2,195 |
| Whole window 3 | — | — | — | — | — |
| Whole window 3.5 | — | — | — | — | — |
| Whole window 10 | — → 0.480 | — → 0.806 | — → 6.381 | — → 10.445 | — → 1,866 |
| Whole window 20 | — → 0.493 | — → 0.813 | — → 5.171 | — → 8.368 | — → 2,085 |

**RTX**

| Scene | Draw p50 | Draw p95 | Criterion | GPU max | GPU samples |
|---|---:|---:|---:|---:|---:|
| Page | 0.386 → 0.390 | 0.563 → 0.572 | 0.499 → 0.501 | 0.490 → 0.369 | 15,973 → 14,564 |
| Sharp card | 0.388 → 0.392 | 0.578 → 0.582 | 0.511 → 0.510 | 0.407 → 0.333 | 16,028 → 14,399 |
| Input 3.5 | 0.386 → 0.392 | 0.582 → 0.586 | 0.514 → 0.517 | 0.498 → 0.317 | 14,619 → 14,289 |
| Card 3 | 0.388 → 0.393 | 0.578 → 0.589 | 0.512 → 0.520 | 0.497 → 0.318 | 15,973 → 14,179 |
| Card 3.5 | 0.388 → 0.390 | 0.578 → 0.593 | 0.513 → 0.519 | 0.537 → 0.329 | 15,698 → 14,124 |
| Card 3.9 | 0.388 → 0.395 | 0.574 → 0.579 | 0.513 → 0.523 | 0.441 → 0.329 | 14,729 → 14,014 |
| Card 10 | 0.389 → 0.396 | 0.573 → 0.594 | 0.510 → 0.525 | 0.570 → 0.322 | 14,619 → 13,574 |
| Card 20 | 0.389 → 0.393 | 0.585 → 0.584 | 0.513 → 0.527 | 0.738 → 0.335 | 14,674 → 14,234 |
| Bar and bubble | 0.388 → 0.393 | 0.574 → 0.581 | 0.524 | 0.446 → 0.392 | 14,454 → 13,904 |
| Six panes | 0.389 → 0.393 | 0.592 → 0.596 | 0.543 → 0.562 | 0.625 → 0.547 | 13,959 → 13,354 |
| Whole window 3 | 0.387 → 0.390 | 0.581 → 0.582 | 0.513 → 0.521 | 0.676 → 0.596 | 14,399 → 14,179 |
| Whole window 3.5 | 0.390 → 0.391 | 0.587 → 0.593 | 0.521 → 0.526 | 0.708 → 0.681 | 14,509 → 14,069 |
| Whole window 10 | 0.395 → 0.392 | 0.585 → 0.560 | 0.706 → 0.526 | 1.608 → 0.507 | 11,869 → 14,179 |
| Whole window 20 | 0.400 → 0.392 | 0.592 → 0.586 | 1.155 → 0.526 | 2.376 → 0.394 | 8,002 → 14,069 |

</details>

### Keeping three pixels instead of four

Only the two halving decisions changed. These rows cover every affected
scene plus Page. Times are median GPU ms including the page, with the
same † convention. The additional passes also have a cost. On the RTX,
the input, bar with bubble and six panes took slightly longer despite
the drop in reads.

| Scene | Reads, 4 → 3 | AMD, 4 → 3 | RTX, 4 → 3 |
|---|---:|---:|---:|
| Page | 0 | 1.332 → 1.330 | 0.042 |
| Input 3.5 | 9,413,560 → 1,830,512 | 2.617 → 2.114 | 0.060 → 0.063 |
| Card 3 | 39,345,504 → 6,826,808 | 4.731 → 2.552 | 0.072 → 0.067 |
| Card 3.5 | 46,488,504 → 8,132,208 | 5.210 → 2.642 | 0.074 → 0.068 |
| Card 3.9 | 53,851,392 → 8,826,992 | 5.693 → 2.689 | 0.077 → 0.068 |
| Bar and bubble | 6,029,872 → 4,003,432 | 2.933 → 2.789 | 0.085 → 0.089 |
| Six panes | 29,703,040 → 11,258,936 | 6.623 → 5.382 | 0.185 → 0.191 |
| Whole window 3 | 613,785,600 → 104,456,764 | 45.089† → 11.076 | 0.305 → 0.145 |
| Whole window 3.5 | 713,318,400 → 121,395,876 | 51.577† → 12.198 | 0.340 → 0.151 |

**Keep four.** Three makes these weak whole-window scenes fast enough
for one 60 Hz frame on AMD, but fails both weak image limits and the
strong Gaussian limit. At device strength 24 the largest error was **7**
levels with three and **3** with four.

I used the two white blocks from `page_motion` at 2× and shifted the page
by 0, 1, 3, 4 and 7 device pixels under a fixed pane. Error is the largest
channel difference from the five-standard-deviation CPU Gaussian across
the five frames. Flicker is the largest change after aligning the moving
images with the first. All outside errors were zero. **Both GPUs gave
the same maxima** in this probe.

| Device strength | Error, 4 → 3 | Flicker, 4 → 3 |
|---|---:|---:|
| 6 | 1 → 3 | 0 → 1 |
| 7 and 7.8 | 1 → 2 | 0 → 1 |
| 8 | 3 | 1 |
| 12 | 2 → 4 | 1 → 2 |
| 16 | 4 | 2 |
| 20 | 3 | 1 |
| 20.5 | 4 | 1 |
| 23.6 | 3 | 1 |
| 24 | 3 → 7 | 1 → 3 |
| 32 | 4 | 2 |
| 40 | 3 | 2 |
| 48 | 2 → 4 | 1 → 2 |
| 64 | 3 | 1 |

The largest flicker here was 2 with four and 3 with three. This scene
didn't reproduce the earlier observation of 5 levels of flicker. Comparing
strengths 0.01 device pixel below and above 6, 8, 12, 16, 24, 32 and 48
gave jumps of 1, 2, 1, 2, 1, 3, 1 with four and 3, 1, 2, 1, 4, 1, 3 with three.

### Checking the limits on AMD

I ran extra scenes in temporary copies with the same page, settings,
three rounds and four-pixel rule. The inputs sat above and below the
card. Two whole windows means drawing a second pane over the first in
the same frame. The tests at 31.99 and 32 check the implementation cap
beyond stage 3's target of 20 logical pixels.

| Scene | Copied | Reads | GPU ms | p95 | Max |
|---|---:|---:|---:|---:|---:|
| Page | 0 | 0 | 1.322 (1.319–1.328) | 1.378 | 1.550 |
| Bar alone | 347,200 | 3,532,816 | 2.267 (2.265–2.267) | 2.374 | 2.767 |
| Bar and bubble | 380,944 | 6,029,872 | 2.922 (2.922–2.925) | 3.025 | 3.346 |
| Card 7.99 | 623,616 | 18,339,008 | 3.332 (3.332–3.353) | 3.451 | 3.863 |
| Card + two inputs, all 3.5 | 759,484 | 65,315,624 | 7.504 (7.504–7.508) | 7.619 | 8.077 |
| Card + one input, both 3.9 | 664,832 | 65,153,536 | 6.967 (6.963–6.967) | 7.070 | 7.295 |
| Card + two inputs, all 3.9 | 780,160 | 76,455,680 | 8.237 (8.233–8.237) | 8.331 | 8.716 |
| Whole window 4 | 8,294,400 | 129,888,544 | 12.780 (12.771–12.780) | 12.984 | 13.574 |
| Whole window 6 | 8,294,400 | 181,168,120 | 16.146 (16.138–16.146) | 16.327 | 16.753 |
| Whole window 7.99 | 8,294,400 | 233,002,384 | 19.579 (19.562–19.694)† | — | — |
| Whole window 8 | 8,294,400 | 66,518,288 | 8.397 (8.397–8.421) | 8.610 | 9.421 |
| Whole window 15.99 | 8,294,400 | 93,799,040 | 10.191 (10.183–10.199) | 10.379 | 11.338 |
| Whole window 16 | 8,294,400 | 51,199,464 | 7.332 (7.332–7.332) | 7.504 | 7.999 |
| Whole window 31.99 | 8,294,400 | 59,893,464 | 7.991 (7.991–7.995) | 8.200 | 8.692 |
| Whole window 32 | 8,294,400 | 48,657,268 | 7.238 (7.238–7.242) | 7.422 | 8.065 |
| Two whole windows 10 | 16,588,800 | 146,464,840 | 16.327 (16.327–16.327) | 16.548 | 17.138 |
| Two whole windows 20 | 16,588,800 | 106,623,672 | 13.672 (13.631–13.697) | 13.902 | 14.434 |

The bubble adds 33,744 copied pixels and 2,497,056 reads. Subtracting
the bar alone in each round gives **0.657 ms on AMD** (0.655–0.658)
and **0.017 ms on RTX** (0.069 ms alone, 0.086 ms together). Two full
layers are a different case. Compared with the single panes in the
main runs, layer two adds about **7.5 ms at 10** and **6.2 ms at 20**
on AMD. Both stacks exceed 8.3 ms. At 10 some frames even missed 16.7 ms.

### Proposed limits

These are for review and approval. Use the integrated AMD chip as a
**pessimistic floor**. An ordinary laptop may have more headroom, but
we measured no laptop. Use the same limits until checked on one.
The times below apply to this page at 1920 × 1080 logical pixels, 2×.

#### Work checked by the tests

For the centred 400 × 300 card, including copied borders, allow at most
**98 reads per copied pixel below 8 device pixels** and **30 from 8**.
Card 3.9 uses exactly 98. Card 7.99 uses 18,339,008 / 623,616 = 29.41.
At 10 and 20 the ratios fall to 9.31 and 7.02. The test samples either
side of each halving. Small or clipped panes can have different ratios
because padding takes up a larger share.

#### Live use

Aim for **8.3 ms including the page** in normal use. Reserve **16.7 ms**
for an occasional worst case at 60 Hz. Add up the **copied device pixels**
for all panes in a frame, including borders. Count overlaps once per pane.
Many small panes can cost more than one pane of the same total area.

**Multiply logical strength by the window scale** to find the device
strength. For example, 10 logical pixels at 1.5× gives 15 device pixels.
That falls below the second halving, so even the occasional limit is
well short of a 3840 × 2160 window (8,294,400 copied device pixels).

| Strength in device pixels | Logical at 2× | Logical at 1.5× | Logical at 1× | Proposed limit in copied device pixels per frame |
|---|---|---|---|---|
| Up to 7 | Up to 3.5 | Up to 4⅔ | Up to 7 | **760,000** in normal use |
| Above 7, below 8 | Above 3.5, below 4 | Above 4⅔, below 5⅓ | Above 7, below 8 | **665,000** in normal use |
| 8 to below 16 | 4 to below 8 | 5⅓ to below 10⅔ | 8 to below 16 | **2,200,000** in normal use, **4,300,000** for an occasional worst case |
| 16 through 40 | 8 through 20 | 10⅔ through 26⅔ | 16 through 40 | **8,294,400** for one whole-window layer under the 16.7 ms allowance |

**Why limit the area after the first halving?** The architect measured
these panes in [one round on AMD](../stages/stage-3/task-3.6.md#what-to-change),
including the page. At 15.98 device pixels, a quarter of the window stayed
below 8.3 ms even at its slowest. Half the window took 11.30 ms at the median.

| Device strength | Logical at 2× | Pane in logical pixels at 2× | Copied device pixels | Median | p95 | Max |
|---|---:|---|---:|---:|---:|---:|
| 15.98 | 7.99 | 960 × 540 | 2,219,904 | 6.75 ms | 6.91 ms | 7.79 ms |
| 8 | 4 | 1920 × 540 | 4,239,360 | 7.55 ms | 7.94 ms | 9.06 ms |
| 12 | 6 | 1920 × 540 | 4,285,440 | 9.40 ms | 9.54 ms | 10.19 ms |
| 15.98 | 7.99 | 1920 × 540 | 4,331,520 | 11.30 ms | 11.42 ms | 12.16 ms |

**Cards and popups.** Keep a popup the size of the measured card or
smaller throughout its animation. At 2× that card (400 × 300 logical
pixels) copies 540,564 device pixels at strength 7 (3.5 logical), 623,616
at 15.98 (7.99 logical) and 873,600 at 40 (20 logical). Check the area
limit at each strength the animation passes through.

At 7 device pixels, the card and two inputs fit with a p95 of 7.619 ms.
At 7.8 (3.9 logical at 2×), one input fits but a second raises p95 to
8.331 ms and the maximum to 8.716 ms. The six-pane mix fits at 1,093,688
copied device pixels.

**Two live layers.** Keep the second pane small. The bubble adds 33,744
copied device pixels to the bar for a total of 380,944. Two whole windows
copy 16,588,800 device pixels and leave little time for the app even at
strength 40 (20 logical at 2×).

**What does not fit.** A whole window takes 45–52 ms at device strengths
6 and 7 (3 and 3.5 logical at 2×). At 8 (4 logical) it takes 12.78 ms.
At 12 (6 logical) the slowest frame took 16.75 ms. At 15.98 (7.99 logical)
even the fastest single frame took 19.56 ms. The next halving brings the
median down to 8.40 ms. Of the whole-window strengths tested from 16
through 40, only 32 and 40 (16 and 20 logical at 2×) met 8.3 ms at p95.
A whole-window animation can still miss its budget on the way there.
Nothing measured on the RTX hit these limits.

#### Extra GPU time over Page

Use the following rounded allowances for median extra time in ms.
They include the copy and drawing the pane. These are guides for
investigating regressions. Tests only enforce work counts.

| Scene | AMD measured | AMD allowance | RTX measured | RTX allowance |
|---|---:|---:|---:|---:|
| Weak card at 3.9 | 4.361 | 4.5 | 0.035 | 0.04 |
| Strong card just below 8 | 2.013 | 2.2 | 0.031 | 0.04 |
| Strong card at 10 or 20 | 1.198–1.228 | 1.4 | 0.030–0.034 | 0.04 |
| Bar and bubble | 1.601 | 1.8 | 0.043 | 0.05 |
