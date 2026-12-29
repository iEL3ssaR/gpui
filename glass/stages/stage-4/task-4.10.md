# Task 4.10: Read four numbers about the page behind the glass

**Plan review needed:** yes

## Goal
An app can run a small shader on what is behind the glass, and get four numbers back one or
more frames later. The fork does not know what they mean.

## Context
Read the stage `README.md`, "Why adaptive glass needs a reading", and tasks 4.1 to 4.3.

- The app needs the numbers itself: for the colour of a label, and for the strength of a blur.
- **Never wait for the graphics card.** Mapping a texture waits until the card is ready, unless
  you pass `D3D11_MAP_FLAG_DO_NOT_WAIT`. Then it says "not yet".
- The headless renderer already reads pictures back (`headless.rs`). It does wait, and only for
  tests.
- `Window::on_next_frame` runs a function at the next refresh of the screen, **without drawing the
  window**. `Window::request_animation_frame` uses it, and does draw.
- The graphics card starts on its work only when that was sent. Presenting a frame does that. The
  headless renderer does not present, so there it needs a `Flush`, or the answer stays "not yet".
- Never update the app from inside the renderer (root `AGENTS.md`).

## Instructions
1. **A second kind of shader:** one WGSL function, `fn reading() -> vec4<f32>`, for the whole pane
   at once. It can use `sharp`, `value`, and the size and scale of the pane. `check` and `compile`
   of task 4.1 handle both kinds, with equally clear messages.

2. **It sees only the sharp copy**, before the glass itself is drawn. So the glass never reads
   itself.

3. **It draws one pixel** with four channels of 8 bits. The results are 0 to 1, in steps of 1/255.
   All readings of one frame go next to each other in one small texture. At the end of the frame that
   texture is copied once, to a staging texture.
   **Use three staging textures in turn**, one for each frame with readings. Never copy into one whose
   results were not read yet: that can make us wait. When all three are in use, the requests stay open.

4. **A handle that the app keeps**, for example `BackdropReading`. The element puts it in the struct
   of task 4.2 when it wants a new reading, and asks it later for the last result. It is shared
   between the app and the scene item, and holds: nothing yet, waiting, or four numbers. Only the
   thread that draws writes to it. If that differs from the thread of the app on any platform, say in
   the plan how you keep it safe.

5. **Looking for a result draws nothing.** While a handle waits, the window looks at it from
   `on_next_frame`. It never waits for the graphics card. One reading per handle at a time: a new request
   while one is waiting does nothing.
   - `gpui` does not know Direct3D. A way that fits: the renderer owns what is waiting, behind a small
     trait of `gpui`, and the handle points to it weakly.

6. **A new frame only when the numbers changed.** The fork then notifies the view that asked. If all four
   are equal to the last ones, nothing is drawn. The first result always counts as a change.
   Making a reading does need a drawn frame, because only the renderer can copy the page. So there is one
   exception: a request that stayed open, because no staging texture was free or its shader was not ready,
   gets one frame as soon as it can be made.

7. **The fork reports every change, however small.** It has no limits and smooths nothing. What a number
   means, and that glass must not flicker when a number moves around a limit, is up to **the card**
   (task 4.11). Say so in the documentation.

8. **What the handle says in special cases:**

   | Case | The app gets |
   |---|---|
   | Before the first reading | Nothing (`None`), never zeros. The app chooses what it shows |
   | While the shader still compiles | The same, and the request stays open |
   | After the device was lost | The last numbers. What was waiting is dropped, and the handle accepts a new request. GPUI draws a full frame after recovery, so the element can ask again there |
   | The item is clipped away, or the shader is broken | The last numbers, or nothing. The request ends |
   | The window closes, or the app drops the handle | The result is dropped |
   | Another platform | Always nothing |

   In none of these does the window keep looking forever.

9. **Count the readings** in `counts.rs`, next to the copies.

## Out of scope
What the numbers mean, and how often to read (task 4.11). Larger results than four numbers.

## Done when
- [ ] A shader that returns the average of a flat colour gives that colour within 1/255.
- [ ] A shader that returns the size and scale of the pane, divided by 1000, gives the right values. So
      does one that uses `value`.
- [ ] A test paints a mark before the glass, and one after it. Only the first changes the reading.
- [ ] The pictures with and without a reading are exactly the same.
- [ ] A test draws frames without waiting and shows that a result arrives, that no result comes in the frame
      that asked for it, and that no frame waits. Use no clock time. Say in the plan how you prove the last one.
- [ ] Ten readings asked for in one frame all arrive, with one copy to a staging texture.
- [ ] With all three staging textures held back, a fourth frame with a reading does not wait. Its request
      is still answered later.
- [ ] While a reading is waiting, no frame is drawn. After a result with the same numbers none is
      drawn either. After other numbers exactly one is.
- [ ] A test for each case in point 8 that can be made on this PC. "Result" names the others.
- [ ] Two panes with a handle each get their own numbers, also in one batch.
- [ ] Without a handle, a frame does nothing extra: the counts are those of before.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the reading is taken after the glass is drawn;
  - the small texture stays bound as a target;
  - a lost device leaves the handle waiting;
  - every result draws a frame.
- [ ] The debug layer gives 0 messages on this PC, with a reading in the frame.
- [ ] `cargo nextest run --locked -p glass-wgsl -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` passes.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] "Result" lists every line changed in GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
