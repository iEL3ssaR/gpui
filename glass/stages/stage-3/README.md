# Stage 3: Blur

**Goal:** a backdrop can ask for a blur of any strength. On Windows the copy is
blurred before it is drawn. Every backdrop has its own strength, and glass on
glass works. Nothing is bent or tinted yet.

**Done when:**
- Every strength from 0 to 20 px looks like a true Gaussian blur, at 1x and 2x
  scale, within the limits below.
- Nothing painted after the glass shows up in it, not even faintly. Everything
  painted before it does.
- Neither the glass nor the page behind it flickers while it moves.
- `glass/docs/performance.md` says what a blur costs, and gives the limits.
- The person has judged it in the example window, still and moving.

Do the tasks in order. Every task needs a plan review.

| Task | What |
|---|---|
| [3.1](task-3.1.md) | The strength in the scene, and the tools to check a blur |
| [3.2](task-3.2.md) | A correct blur at full size on Windows |
| [3.3](task-3.3.md) | Nothing later shows up, and trap 5 |
| [3.4](task-3.4.md) | Several strengths, glass on glass, and the example window |
| [3.5](task-3.5.md) | Measure the speed |
| [3.6](task-3.6.md) | Smaller copies for strong blurs, and the limits |

## What changed from the outline in `roadmap.md`

The outline began with a row of smaller copies. That is now the last task.

- **Smaller copies are only a way to be fast.** Alone they show nothing, so
  nobody can say whether they are right. A blur at full size is slow for strong
  blurs, but simple and correct. Every test is written against it, and task
  3.6 must then keep those tests passing.
- **It is not thrown away.** Weak blurs keep using it (see "Smaller copies").
  Strong blurs use the same two steps on a smaller picture.
- **Task 3.5 can then show what the smaller copies gain.** It measures first,
  and task 3.6 measures again.

## Which strengths we need

"Strength" is the **standard deviation of a Gaussian blur, in logical pixels**,
the same number as in CSS `blur()`. Liquid Glass UI uses it too (`blur` in
`GlassLens`, `engine.ts`). In device pixels it is twice as large at 2x.

From `../liquid-glass/src/components/liquid-glass/`, at `38ed8b9`:

| Where | Strength |
|---|---|
| `liquid` card, glass over text (`OVER_TEXT`), clear glass that adapts (`CLEAR.frost`) | 3 |
| `liquid` input and search | 3.5 |
| The `frosted` and `hybrid` surfaces, now the default for the card, buttons, tab bar, input, search and popups (`FROSTED.frost`) | 10, or 6 to 14 with `amount` |
| Dialog, toast, accordion, and `liquid` popups (select, menu, popover) | 10.25, and 11.8 at the rim (`frostEdge` 1.15) |
| Tab bar with a tint of its own, and the sliding lens | 0 |
| The sliders in its labs and glass tuner | up to 20 |

- **A popup's strength grows from 0 to 10.25 while it opens** (`CARD.blur *
  card` in `glass-popup.tsx`). So strengths must also follow each other
  smoothly, without a visible jump.
- **What we support well: 0 to 20 logical pixels, so 0 to 40 device pixels at
  2x.** Above 64 device pixels a strength counts as 64.
- Clear glass without frost has a slight softness that differs per pixel
  (`clearBlur`, 0.35 and 2.2 mip levels). That is for the shader in stage 4.
- `visual-target.md` names an older version, `eb79ea7`. The card, input, search
  and popup have the same strengths there. The `frosted` and `hybrid` surfaces
  came later.

## How the blur works

**How Liquid Glass UI does it.** `frosted()` in `engine.ts` reads 32 points on a
spiral, out to 2.5 deviations, from a smaller version of the page. It does this
for every pixel. For large, soft glass it first draws the frost into a smaller
picture (`FROST_PASS`). We do not port this code. We build the same Gaussian in
two steps, which suits a copy that a later stage can keep.

**Colours are averaged as they are stored**, alpha included, as CSS and
`frosted()` do. Do not convert them to linear light first.

**Full size (task 3.2).** Blur the copy sideways into a second texture, then
blur that up and down into a third. Read `ceil(3 * strength)` device pixels to
each side. Divide by the sum of the weights.

**Smaller copies (task 3.6).** Halve the picture as long as the strength still
is at least 4 pixels in the smaller one. Blur there, then draw it back at full
size. Halving therefore starts at 8 device pixels.

### Numbers behind these choices

I tried this on the CPU, on both saved reference images and on harsh random
rectangles and lines. It has **not** run on a graphics card or on WARP. The
largest difference from a true Gaussian, in levels out of 255:

| Method | Saved references | Harsh images | Flicker when the page moves 1 to 7 px |
|---|---:|---:|---:|
| Full size, reading 3 deviations | 1 | 1 | 0 |
| Full size, reading 2.5 deviations | 4 | 5 | 0 |
| Halve while at least 4 px remain | 3 | 4 | 2 |
| Halve while at least 3 px remain | 3 | 5 | 5 |
| Halve while at least 2 px remain | 6 | 9 | 13 |
| At least 4 px, but the window edge handled wrongly | 24 | 58 | |

So smaller copies fail first in **movement**, not in stills. The last row is a
trap, explained in task 3.6.

## The copy step and the draw step do not change

- `copy_backdrop` still returns `Captured`, and `draw_backdrop` still receives
  one. The blur takes the first and returns another, with the same `origin` and
  `size`, at full size. At strength 0 it is skipped and costs nothing.
- **The sharp copy stays as it was.** Stage 4 needs both: a popup mixes 11%
  sharp picture into its frost (`frostMix` 0.89).
- **The strength sits between "copy" and "drawing" in the scene item.** The
  copy only needs to know how far around the glass to read. So
  `BackdropCopy::reach` becomes the caller's reach plus what the blur reads.
  `read_bounds()` and the drawing order then need no change.

**Trap 5 becomes real.** Stage 2 only copied into its texture. The blur draws
into textures that it reads a moment later. Direct3D does not report a texture
that is both input and output: it silently unbinds one, and the result is black
or old pixels. Before drawing into a texture, unbind it as input. Before reading
it, unbind it as output. Also put back everything the blur changes for the
steps after it: render target, depth buffer, and viewport with its depth range.

## How the tests prove things

A blur has no exact answer, because rounding differs. So the tests use four
kinds of proof. Together they are as strict as the oracles of stage 2.

### 1. An independent Gaussian, with a small limit

The test captures what is painted before the glass, and blurs it on the CPU with
a simple, slow, exact Gaussian (task 3.1). It shares no code with the renderer.

| Where | Limit |
|---|---|
| Outside the glass | Exactly the page without glass |
| Inside, full size | 2 levels, for every pixel |
| Inside, smaller copies (task 3.6) | 4 levels, for every pixel |

There is no allowance for a few bad pixels.

### 2. Properties that must hold exactly

Both pictures come from the same device in the same run. The limit is 0.

| Property | What it catches |
|---|---|
| A flat colour stays the same colour, also a translucent one | Wrong weights, black or empty borders |
| Strength 0 is the picture from stage 2 | A blur that is not skipped |
| **Painting something after the glass changes no pixel of the glass outside that thing** | A ghost, however faint |
| The blur at a place in the window does not depend on where the glass lies | A blur that swims while the glass moves |
| A pane looks the same alone as after other panes that lie apart from it | Old pixels in shared textures |

### 3. The test must be able to fail

A blur makes a ghost fainter: a mark of 8 × 12 px at strength 20 leaves only 9
levels. So every test of the drawing order also builds the **wrong** picture on
the CPU: with the later item in it, or without the earlier one. It asserts that
wrong and right differ by at least 40 levels on at least 100 pixels of the
glass. A mark of 24 × 24 px with strong contrast is enough up to strength 10.

The rule from stage 2 still holds: **the picture that goes into the Gaussian may
only hold what is painted before that pane.** Say in each plan what every
capture contains.

### 4. A few saved references

Only to let the person see a change. The first two kinds are the proof.

### GitHub's software renderer

In stage 1 WARP was 1 level from the limit of 2. Blurred images can differ
more. That is planned for:

- **Kinds 1 and 2 compare pictures from one device.** A difference between WARP
  and a real card in the text behind the glass is in both pictures, so it
  cancels out. These tests keep their limits on GitHub.
- **Saved references of blurred scenes get their own limit**: 4 levels for every
  pixel. `CHANNEL_LIMIT` and `PIXEL_LIMIT` do not change, and the old scenes
  keep using them. The looser limit hides nothing, because kind 1 checks the
  same scene more strictly.
- **At most three blurred references** in the whole stage.
- **Run WARP before the push**, in a temporary copy, as in the "Result" of
  [task 2.2](../stage-2/task-2.2.md). "Result" gives the numbers of both.
- If a limit still fails on WARP, stop and report the numbers. Do not raise it.

## Where things go

| What | Where |
|---|---|
| The strength in the scene item | `crates/gpui/src/scene/glass_backdrop.rs` |
| `Window::paint_blurred_backdrop` | `crates/gpui/src/window/glass_backdrop.rs` |
| The blur on Windows | New `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs` and `src/glass_blur.hlsl` |
| The Gaussian on the CPU | `glass/screenshot-tests/src/oracle.rs` |
| Tests that draw | New `glass/screenshot-tests/src/scenes/blur.rs` |
| The speed measurements | New crate `glass/benches` |
