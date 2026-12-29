# Stage 4: Custom shader

**Goal:** an app can say "draw this glass with my shader and these numbers". The
shader is written in WGSL and reads what is behind the glass, sharp and blurred.
With it we draw the card of Liquid Glass UI: clear, frosted, hybrid and liquid,
each light and dark.

**Done when:**
- An app can draw glass with a shader of its own. A mistake in that shader gives
  a clear message and no crash.
- Two elements can use one shader with different values. A changed value never
  asks for another copy or another blur.
- The four cards match an independent calculation, within the limits below.
- Nothing in `crates/` knows what a card is.
- `glass/docs/performance.md` says what the cards cost.
- The person has compared the cards with the demo, at 100% and 200% scaling, in
  light and dark.

Do the tasks in order.

| Task | What | Plan review |
|---|---|---|
| [4.1](task-4.1.md) | Check and translate a WGSL shader | yes |
| [4.2](task-4.2.md) | Draw glass with that shader | yes |
| [4.3](task-4.3.md) | Values per element, both copies, and the reach | yes |
| [4.4](task-4.4.md) | The clear card: shape and bend | yes |
| [4.5](task-4.5.md) | The clear card: light, shadow, and the example window | yes |
| [4.6](task-4.6.md) | A blur that averages with a gamma | yes |
| [4.7](task-4.7.md) | The frosted card | yes |
| [4.8](task-4.8.md) | The hybrid card on a light page | no |
| [4.9](task-4.9.md) | The liquid card, also the dark hybrid card | yes |
| [4.10](task-4.10.md) | Read four numbers about the page behind the glass | yes |
| [4.11](task-4.11.md) | The cards adapt to the page | no |
| [4.12](task-4.12.md) | A bar with a bubble, the speed, and the last comparison | yes |

**Left out:** animation and morphing. Everything here shows the state at rest. The light of
the hybrid card, which follows the pointer in the demo, is left out too.

## What changed from the outline in `roadmap.md`

- **The target is the newer card.** `visual-target.md` describes the card of
  commit `eb79ea7`. That is now called `liquid`. At `38ed8b9` the default is
  `frosted`, and `clear` and `hybrid` are new. **For this stage, the values in
  this file replace the section "First target: the card" there.**
- **Clear comes first,** because it only bends. Then the light, then the blur and
  the tone.
- **Liquid is in this stage, because the dark hybrid card is the liquid card**
  (`darkSurface` in `glass-card.tsx`). Without it, hybrid has no dark version.
- **The blur needs a gamma** (task 4.6) and **adaptive glass needs a reading**
  (task 4.10). Both are new work in the fork. The reasons are below.

## The contract between the app and the fork

The app writes one WGSL function:

```wgsl
fn glass(pixel: Pixel) -> vec4<f32>
```

| The fork gives | Meaning |
|---|---|
| `pixel.position` | This pixel, in device pixels from the top-left of the drawn bounds. The first pixel is at 0.5 |
| `pixel.size` | The size of the drawn bounds, in device pixels |
| `pixel.scale` | Device pixels per logical pixel |
| `sharp(position)` | What is behind the glass at a position, mixed from the 4 nearest pixels |
| `blurred(position)` | The same, blurred. Without a blur it equals `sharp` |
| `value(i)` | Number `i` that this element passed, at most 64 |

- **The result is premultiplied:** red, green and blue are already multiplied by
  alpha. A shadow is `vec4(0, 0, 0, alpha)`.
- **The shape belongs to the shader.** The fork draws a rectangle. The shader
  returns 0 where nothing should show.
- **The drawn bounds include the shadow.** The values say where the glass lies
  in them.
- **WGSL, because the public API may contain nothing of Windows** (decision 2).
- **No samplers** (trap 6). `sharp` and `blurred` read with `textureLoad`.

I tried this outside the repository, on this PC. naga 31.0.1 translated a whole
card shader to HLSL for shader model 5.0, and `D3DCompile` accepted it as
`ps_5_0`. It was never drawn. Two results matter:

| Finding | Consequence |
|---|---|
| Translating takes 2 ms, but `D3DCompile` takes **about 320 ms** for a card (4 ms for the simplest shader) | **Compiling runs in the background, never on the UI thread** (tasks 4.1 and 4.2) |
| If our own WGSL comes **after** the app's, messages show the app's own line numbers | Add it at the end |

**Until its shader is ready, a glass draws nothing.** The page and the label are there, and the
glass appears by itself. An app that calls `prepare` when it starts will normally not see this.
The compiled bytes are kept, so a lost graphics device does not compile again.

**What decides the copy and the blur:**

| Setting | A change needs |
|---|---|
| Bounds, clip, reach | A new copy and a new blur |
| Strength and **gamma** of the blur | A new blur. Two elements with different gammas need two blurs |
| Values, shader, opacity | Neither |

Today every frame makes them anew. Stage 5 uses this table.

## Where the card lives

`crates/` gets "run this shader with these values", and nothing about cards
(decision 8).

The card itself goes in a new crate, **`glass/card`**, that is not published. It
holds the WGSL, the values and the notices, and uses only the public API. The
tests, the example and the benchmark use it. **When Meniscus starts, it moves
there** and the crate is deleted here. If the card needs something that the
public API lacks, stop and report it. That is exactly what this stage must find.

## The reach

Trap 2: reach is how far around the *visible* part the fork copies. The caller
gives it, and the fork adds what the blur reads.

**The bend of clear, frosted and hybrid only looks inwards.** It never leaves the
glass. What reads outside the glass is the light on the rim. But a card that
scrolls half out of view is clipped, and then the bend does read past the visible
part.

| What reads | How far from its own pixel | How far outside the glass |
|---|---:|---:|
| Bend, blue in clear glass | 73.2 px (1.22 × 60), inwards | 0 |
| Bend, frosted and hybrid | 60 px, inwards | 0 |
| Colour on the rim, frosted and hybrid | 72 px (12 + 60) | 60 px |
| Colour on the rim, clear | 65 px | 60 px |
| Outermost pixel, frosted and hybrid | `max(16, h/2)` | `max(16, h/2)` |
| Bend, liquid | 6.5% of the window's width and height | See task 4.9 |

Here `h` is half the shorter side, so a card 300 px high reads 75 px outside.
Lengths are in logical pixels, before the blur.

For each side of the visible part, take the nearer of two places: "how far
outside the glass", measured from the glass, and "how far from its own pixel",
measured from the visible edge. The reach is the largest distance over the four
sides, and at least 0. **`glass/card` works this out. The fork does not.**

A card of 144 px has 38 px of room for its shadow, so it needs a reach of 22 px when it
is not clipped.

**A reach that is too small never gives garbage.** Reads are clamped to the copy,
so the edge is repeated. That looks almost right, so a person will miss it. The
tests must catch it, with two exact properties: a larger reach changes nothing,
and a clipped card equals the same part of the whole card.

## The values

From `../liquid-glass/src/components/liquid-glass/` at `38ed8b9`:
`glass-surface.tsx`, `glass-card.tsx` and `engine.ts`. **Only read that folder.**
Lengths are logical pixels.

### Tone and light

| Value | Clear light | Clear dark | Frosted light | Frosted dark |
|---|---:|---:|---:|---:|
| Frost (blur strength) | 0 | 0 | 10 | 10 |
| Gamma of the blur | 1.4 | 0.8 | 1.4 | 0.8 |
| Lift | 0 | 0 | 128/255 | 30/255 |
| Gain | 1 | 1 | 0.55 | 0.83 |
| Curve | 0 | 0 | 0.06 | 0.405 |
| Saturation | 1 | 1 | 1.2 | 1.3 |
| Split of the colours | 0.22 | 0.22 | 0 | 0 |
| Shine | 0.165 | 0.22 | 0.198 | 0.275 |
| Sheen | 0.099 | 0.0825 | 0.099 | 0.0825 |
| Hairline | 0.34 | 0.34 | 0.38 | 0.46 |
| Hairline cap | 0.3 | 0 | 0.3 | 0 |

**Hybrid light** is frosted light with shine 0.297 (1.5 × 0.198), round corners,
and light from straight above. **Hybrid dark** is liquid dark.

### Shape and bend

`s` is the shorter side of the glass.

| Value | Clear | Frosted | Hybrid light |
|---|---|---|---|
| Width of the bent rim ("bezel") | `min(20, 0.36 s)` | `min(20, 0.25 s)` | as frosted |
| Pull, as a share of `s/2` | `min(1.3, 120/s)` | `min(1, 120/s)` | as frosted |
| Corners | squircle, smoothing 0.8125 | squircle | round |
| Corner radius | 28 (32 on the demo's playground) | the same | the same |

### Shadow of clear, frosted and hybrid light

With `t = clamp((s - 64) / 96)`: down `7 + t`, deviation `2.2 + 9.8 t`, alpha
`0.012 + 0.048 t`. It is drawn only outside the glass. Room on every side:
`ceil(2.6 × deviation + down + 3)`, rounded up to whole device pixels.

### Two sizes worked out, to check your code

| | 144 × 144 | 400 × 300 |
|---|---:|---:|
| Bezel | 20 | 20 |
| Largest shift | 60 (0.8333 × 72) | 60 (0.4 × 150) |
| Shadow: down, deviation, alpha | 7.833, 10.367, 0.052 | 8, 12, 0.06 |
| Room for the shadow | 38 | 43 |
| Outermost pixel looks outwards | 36 | 75 |

### Liquid

| Value | Light | Dark |
|---|---:|---:|
| Bend at the rim, per axis | 6.5% of the window | the same |
| Bend depth and curve | 0.7 and 12 | the same |
| Frost, after the bend | 3 | 3 |
| Saturation | 1.5 | 1.5 |
| Tint | white, 0.85 | `#282828`, 0.62 |
| White line just inside the edge | none | alpha 0.45, width 0.95 |
| Black outline on the edge | none | alpha 0.17, width 0.1 |
| Shadows (down, CSS blur, black alpha) | 16.5, 36, 0.08 and 26.4, 55.9, 0.08 | the same |

It has round corners, and no split, shine or hairline. A CSS shadow's deviation is
half its blur, so 18 and 27.95.

### What a user of the card can choose

| Choice | On | Effect |
|---|---|---|
| Tint amount: 0, 0.5 (default) or 1 | frosted | Task 4.7 |
| Tint colour with opacity | clear, frosted | Task 4.7 |
| Adaptive, on by default in the demo | clear, frosted | Task 4.11 |

## Why the blur needs a gamma

The demo averages colours as `colour^gamma` for these surfaces (`faceFrost`), and
only after a plain average of small patches. Our blur averages plainly.

I compared both with the demo's method on the CPU, after the frosted tone, at
strength 10 and at 1x and 2x. Largest difference in levels out of 255, over text,
coloured pills and a black and white edge:

| Method | Light | Dark | Mean on coloured pills |
|---|---:|---:|---:|
| Today's plain blur | 21 | 16 | 2 to 5 |
| Gamma on everything | 18 | 16 | 1 to 3 |
| **A third of the strength plainly, the rest with gamma** | **10** | **8** | **0.6 to 1.4** |

"A third of the strength" means the standard deviation. That is a ninth of the variance.

So the difference shows, most of all over colours. Task 4.6 builds the last row.
What is left comes from the demo's 32 points, which are not a true Gaussian.

## Why liquid blurs in its own shader

It bends first and blurs after that. I compared this with reading our blurred copy
at the bent place: up to **92 levels** wrong near the edge of the dark card.

The demo's own way works with what we have: 32 bent points in the shader, read
from a copy that is already blurred by a third of the strength. On the CPU that
was at most **8 levels** from the demo. With 16 points it was 45, so keep 32. The
fork needs nothing new for this.

## Why adaptive glass needs a reading

**The average colour is not enough.** `glass-adapt.ts` works from four numbers
about the page under the glass: the mean brightness, how much it varies, the
bright share, and how much fine detail there is (text). It uses them for the tone,
the shadow, a dark layer, the blur strength and the colour of the label.

The label and the blur strength are chosen by the app, not by the shader. So the
numbers must come back to the app. That is the one new thing: a second small
shader that writes one pixel, which the app gets a frame or more later. Nothing waits
for it, and a new frame is drawn only when the numbers changed. The fork does not know
what they mean. **The card, not the fork, keeps the glass from flickering** when a number
moves around a limit.

## How the tests prove things

### 1. An independent calculation

`glass/screenshot-tests` calculates the card on the CPU, in Rust, from the
formulas in the task files. **It shares no code with the WGSL, and is not a
translation of it line by line.** Its input is what our renderer drew behind the
glass: a capture of the page without the glass and, for frosted, a capture of the
blur alone, which stage 3 already proved.

| Where | Limit |
|---|---|
| Outside the drawn bounds | 0: exactly the page |
| Inside the drawn bounds | 2 levels, for every pixel |
| A blur with gamma (task 4.6) | 2 at full size, 4 on smaller copies |

**At 1x, 1.5x and 2x.** At 1.5x the edge of a card with an odd size or place falls on half a
pixel. GPUI rounds the edges of its rectangles there, and the glass does the same (task 4.4).
A card with even sizes never shows this, so the tests include an odd one: 145 × 121.

There is no allowance for a few bad pixels. If a pixel cannot be compared, such as
on a diagonal where the direction of the edge flips, name it in "Result" with the
reason and ask. Do not skip it silently.

I have not tried the limit of 2 for whole cards. If it fails, report the numbers.

### 2. Properties that must hold exactly (0 levels)

| Property | What it catches |
|---|---|
| A shader that returns `sharp(position)` equals `paint_backdrop` | Wrong positions, blending or clamping |
| One that returns `blurred(position)` equals `paint_blurred_backdrop` | The wrong copy |
| Painting something after the glass changes no pixel of the glass outside that thing | Traps 1 and 2 |
| A larger reach changes no pixel | A reach that is too small |
| A clipped card equals the same part of the whole card | The same, for the bend |
| Clear glass without light, deeper than the bezel, is exactly the page | A bend that does not stop |
| Other values do not change the copies, blurs or drawing order | The rule in `architecture.md` |

### 3. The test must be able to fail

Each task lists deliberate mistakes. Make each one, see a test fail, name the test
in "Result", and undo it.

### 4. Saved references

At most one per card and page colour, so 8 in the whole stage, with the limit of 4
that blurred references have. They only show the person a change.

### Where they run

- **WARP, before the push**, in a temporary copy as in
  [task 2.2](../stage-2/task-2.2.md). Results are given for this PC and WARP.
- **The Direct3D debug layer:** 0 messages.
- **Every test under 60 seconds on WARP.** Shaders are slow there, so use small
  windows.
- **Speed: on the AMD chip** as well, against the limits in
  [`performance.md`](../../docs/performance.md). Tasks 4.5, 4.7 and 4.9 each do a short check,
  and task 4.12 measures properly.

## How the person compares with the demo

The [Card page](https://liquidglass.onemorethink.dev/docs/card) shows frosted and
clear side by side. `cargo run -p glass-card --example card` shows the same grid
and card.

1. Put both windows side by side on the same screen.
2. Look at 100%, then at 200% (Windows settings, Display, Scale). Restart both
   programs after a change. Keep the browser's own zoom at 100%.
3. Do both for a light and a dark page.
4. Set **Adaptive** to "Off" in the demo until task 4.11. It changes the shadow.
5. Keep the mouse away from the cards.

**These differences are expected:**
- The font of "Aa", and rounding of a single level.
- **Our glass sees other glass** (decision 7), and the demo's does not. So the
  example shows one card at a time.
- The light of the demo's hybrid card turns with the pointer. Ours does not.
- The site can be newer than `38ed8b9`. If something is clearly different, check
  the source first.

**Hybrid and liquid** are not on the public page. Tasks 4.8 and 4.9 say how to see
them.

## Notices

`glass/card` gets a file with every notice, and each WGSL file says what it was
ported from.

| Part | From | Licence |
|---|---|---|
| Everything | Liquid Glass UI, Bilal Abdullah Gürşen | MIT, `../liquid-glass/LICENSE` |
| Face, squircle, adaptive | moerat's Liquid Glass, `918891d`, with five copyright lines | MIT, full text in `glass-surface.tsx`, lines 27 to 49 |
| Tint, frost and saturation of dark liquid | Glisse, `0kzh/glisse` | MIT |

Glisse's full notice is not with the card's source. Task 4.9 looks it up.

## Where things go

| What | Where |
|---|---|
| Check and translate WGSL | New crate `glass/wgsl` |
| Shader and values in the scene item | `crates/gpui/src/scene/glass_backdrop.rs` |
| The function an app calls | `crates/gpui/src/window/glass_backdrop.rs` |
| Drawing with a shader | New files in `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/` |
| The card, its notices and the example | New crate `glass/card` |
| The calculation on the CPU | New files in `glass/screenshot-tests/src/` |

**Names in these files are proposals.** The plan may choose better ones.

## Numbers in these files

What I measured was on this PC, outside the repository, mostly on the CPU. None of
it ran in our renderer. Trust your own measurements over mine, and report a
difference.
