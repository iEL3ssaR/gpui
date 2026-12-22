# Stage 2: Backdrop

**Goal:** an element can say "copy what has been drawn behind me, and draw it
here". On Windows the renderer does that in the right place in the drawing
order. Nothing is blurred or bent yet.

**Done when:**
- A backdrop that draws its copy back unchanged gives a picture identical to
  one without it, in every case in task 2.5.
- A backdrop that draws its copy shifted by a few pixels shows exactly what
  was drawn before it and nothing drawn after it. That includes solid
  rectangles on top of it (trap 1), items just outside it (trap 2), cached
  views (trap 3) and other backdrops (decision 7).
- The other renderers still compile and draw nothing for a backdrop.
- The person has opened the example window and looked at it.

Do the tasks in order. Every task needs a plan review.

| Task | What | Traps |
|---|---|---|
| [2.1](task-2.1.md) | A backdrop item in the scene. It draws nothing yet | 3 |
| [2.2](task-2.2.md) | Copy and draw back on Windows | |
| [2.3](task-2.3.md) | Edges, safety and the example window | 5 |
| [2.4](task-2.4.md) | The drawing order includes the reach and layers | 2, and layers |
| [2.5](task-2.5.md) | Solid rectangles on top, and the proof that nothing changes | 1 |
| [2.6](task-2.6.md) | Glass on glass | |

## What changed from the outline in `roadmap.md`

The outline fixed the drawing order (2.2, 2.3) before anything was copied
(2.4). The source shows why that does not work:

- **The traps cannot be seen before a copy is drawn.** A backdrop that
  draws nothing gives the same picture whatever its order.
- **A copy drawn back unchanged hides trap 1.** `D3D11Renderer::render` draws
  solid rectangles first and writes their depth. Every later batch uses
  `D3D11_COMPARISON_GREATER`, so a solid rectangle on top of the glass also
  hides the glass where it covers it. The picture stays identical even though
  the copy is wrong. The same holds for trap 2: an unchanged copy is drawn
  back only inside the glass, never in the reach around it.

Each trap is therefore tested with a copy drawn **shifted** by a few pixels.
That needs copying first. So 2.2 now copies, and 2.4 and 2.5 fix the traps.
Each fix starts with a test that fails, as the root `AGENTS.md` asks. Task 2.5
still proves that an unchanged copy changes nothing, now with every trap
fixed.

The outline's step "stop solid rectangles from being drawn too early" moved
from 2.3 to 2.5 for the same reason. The source also shows a trap the
architecture did not list: **layers** (see 2.4).

## How the tests prove things

Two kinds of comparison, both in `glass/screenshot-tests`:

- **Against a saved reference**, as in stage 1. The person approves each new
  image once.
- **Against an oracle.** The test builds the right answer from captures of
  the scene without backdrops, using `screenshot_with_oracle`. All pictures
  come from the same device in the same run, so they must match exactly, with
  no tolerance. The oracle does not depend on the code under test, so a trap
  test fails before its fix without anyone writing an image by hand.

The shift is a test-only setting (task 2.1). Real glass gets its look from
the shader in stage 4.

### How to build the oracle

`OracleViews::capture` captures any view in the test's window. `shift_pixels`
in `glass/screenshot-tests/src/oracle.rs` moves captured pixels into the
glass. The test never paints moved content a second time: WARP, which GitHub
uses, then gives slightly different pixels where an edge cuts through a letter
(task 2.2).

**For an unchanged copy**, the oracle is a capture of the same scene without
backdrops. Nothing is moved.

**For a shifted copy:**

1. Capture **before**: only what is painted before the glass.
2. Capture the **page**: the whole scene without backdrops, including what is
   painted after the glass. If the glass is painted last, this is the same
   picture as before.
3. Start from the page. Replace the glass rectangle with `shift_pixels`,
   reading from before.
4. If something is painted on top of the glass, take the part of its rectangle
   that lies in the glass from the page again. That is only right if the
   pixels under it are the same with and without the shift. The test must
   check this first, by comparing that rectangle in before with the result of
   step 3.
5. With several panes, handle them in painting order. Each pane reads from a
   copy of the expected picture as it was just before that pane. Things on top
   of a pane are added after that pane and before the next one. That copy too
   may hold only what is painted before that pane. So if anything is painted
   after a later pane, do not start from the whole page: start from a capture
   without that item, and take the item from the page at the very end.

**Never read the moved pixels from the page if anything is painted after the
glass.** The later item would then be moved into the oracle too, exactly like
the ghost that the test must catch, and the test would pass. In task 2.2 this
was tried: the oracle measured 0, 0 and 0 with the ghost in the picture. A new
test has no approved reference yet, so nothing else would catch it. Say in
each plan what every capture contains. The architect checks it in each review.

The rectangle and the offset are written in the test, in **device** pixels. At
2x they are twice the values in the view. Reading outside the image is an
error. Give everything that could leave a ghost a colour that differs clearly
from what the glass should show there.

## Copying and drawing stay apart

Stages 3 to 5 add blur, a custom shader and reuse. They must not have to
change how a copy is made. So, from task 2.1 on:

- The scene item keeps what describes the **copy** (where, and how far
  around: the reach) apart from what describes the **drawing** (for now
  only the test offset).
- In the Windows renderer, the copy step produces one value: a texture, and
  where in the window it came from. The draw step receives only that value.
  Stage 3 puts a blur between them, stage 4 replaces the draw shader, and
  stage 5 lets the copy step return a copy it kept.

## Where things go

| What | Where |
|---|---|
| The scene item `Backdrop` | New `crates/gpui/src/scene/glass_backdrop.rs` |
| `Window::paint_backdrop` | New `crates/gpui/src/window/glass_backdrop.rs`, like `window/native_view.rs` |
| Copying and drawing on Windows | New `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` and `glass_backdrop.hlsl` |
| Tests that draw | `glass/screenshot-tests` |
| The example window | `glass/screenshot-tests/examples/backdrop.rs` |

A file inside a folder named after a module (`scene/`, `window/`,
`directx_renderer/`) is a child module. It can use that module's private
functions, such as `Window::snap_bounds`, so the existing files only gain a
`mod` line.
