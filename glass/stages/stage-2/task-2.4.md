# Task 2.4: The drawing order includes the reach and layers

**Plan review needed:** yes

## Goal
A backdrop is drawn after everything painted before it that lies in the area
it reads, and before everything painted after it in that area. That holds
inside layers too.

## Context
Read the stage `README.md`, trap 2 in `glass/docs/architecture.md`, and the
"Result" of tasks 2.1 and 2.2.

**How an item gets its order** (`crates/gpui/src/bounds_tree.rs`):
`BoundsTree::insert(bounds, kind, max_shared_kind)` looks for the highest
order among stored bounds that overlap `bounds`, gives the new item that
order or one more, and then **stores the same bounds**. Overlap is the only
thing it looks at.

**Where the scene calls it** (`crates/gpui/src/scene.rs`):
`Scene::try_insert_primitive` uses `primitive.clipped_bounds()` three times: to
drop invisible items, to grow `layer.bounds`, and for `BoundsTree::insert`.
`Scene::insert_layer_part` does the same for each part of a layer.

**Trap 2 has two directions**, because the backdrop reads its reach too:
- An item painted **after** the backdrop that lies only in its reach overlaps
  nothing of the backdrop's own bounds. It can get a lower order, be drawn
  first, and end up in the copy.
- An item painted **before** the backdrop that lies only in its reach can have
  a higher order than anything the backdrop overlaps, for example a rounded
  rectangle on top of text. It is then drawn after the copy, and is missing
  from it.

**Layers are a trap the architecture does not list.** `Scene::push_layer` and
`Scene::pop_layer` give every item in a layer one draw order, and items of one
order are drawn by kind, not in the order they were painted. Because the
backdrop kind is drawn last, a backdrop in a layer would be drawn after items
painted after it in the same layer, and would copy them.
`Scene::insert_layer_around_native_views` solves the same problem for native
views: it inserts the layer in parts, split at each native view. GPUI paints
text lines in layers (`text_system/line.rs`), and anyone can call the public
`Window::paint_layer`.

**Solid rectangles are still drawn first** (trap 1, task 2.5). In this task's
tests, use translucent rectangles and text, never opaque ones, or the tests
fail for the wrong reason. Rounding is not enough: `Window::insert_quad`
splits an opaque rounded rectangle into a solid middle and strips, and the
solid middle is drawn first. It splits a plain opaque outline into four solid
rectangles.

## Instructions
1. **Tests first.** Write each test below and see it fail before changing
   the scene.
   - Unit tests in `crates/gpui/src/scene/glass_backdrop.rs`:
     - an item painted after a backdrop, only in its reach, comes after it in
       `batches()`;
     - an item painted before a backdrop, only in its reach, with a higher
       order than what the backdrop overlaps, comes before it;
     - the same with **two panes**, as the person saw it in the example: a
       backdrop (the bar), a translucent strip on its left edge (its outline),
       and a smaller backdrop on the bar (the bubble), 1 px to the right of
       the strip, with a reach of 4. Expect
       `["backdrops (1)", "quads (1)", "backdrops (1)"]`. Today it gives
       `["backdrops (2)", "quads (1)"]`: the bubble overlaps only the bar,
       shares its order, and copies before the strip is drawn. Also check it
       at the last pixel of the reach. After task 2.6 this case passes even
       without the reach, so it does not replace the test above;
     - in one layer, a rounded rectangle painted after a backdrop comes after
       it.
   - Screenshot tests with an oracle ("How to build the oracle" in the stage
     `README.md`), all with reach 16 px and offset (12, 8) px, placed so the
     shifted copy would show the mistake:
     - `backdrop_reach_after`: a translucent rectangle painted after the glass,
       in its reach, above and to the left of it. It is in the page capture
       and **not** in the before capture. The glass shows only what lies up
       to 12 px to its left and 8 px above it, so part of the rectangle must
       be that close;
     - `backdrop_reach_before`: a translucent rectangle painted before the glass,
       in its reach, on top of text, so that its order is higher than the
       glass's. It **is** in the before capture, and must be just as close.
       The glass is painted last, so before and page are the same;
     - `backdrop_in_layer`: inside one `Window::paint_layer`, the glass and
       then a translucent rectangle on it. The rectangle is in the page capture
       and **not** in the before capture. Place it where the pixels under it
       are the same with and without the shift, and check that in the test
       (step 4 of the oracle). Tasks 2.5 and 2.6 need the same step, so make
       it a small helper next to `shift_pixels`.

2. **Order by the area read.** For a backdrop, use the area it reads (task
   2.1) instead of its clipped bounds, both to find what it overlaps and to
   store it. Keep the clipped bounds to decide whether it is visible at all.
   Do not change `bounds_tree.rs`. A scene without backdrops must get exactly
   the orders it gets today.

3. **Split layers at backdrops** the way they are split at native views.
   Change as few lines as possible, and name them in the plan.

4. **Record the new trap.** Add it to "Traps in GPUI 0.3.0" in
   `glass/docs/architecture.md` as number 8, in the style of the others.

## Out of scope
Solid rectangles (task 2.5). Backdrops on backdrops (task 2.6). Changing
`BoundsTree` itself.

## For the person
Look at the three new references. Then open the example and click, so that the
offset is on:

- **The bar's outline in the bubble.** Move the bubble to the left end of the
  bar, clear of its top and bottom edges. The bubble shows the bar's left
  outline, 8 px to the right of the real one. Now move the bubble slowly to
  the right. The shifted line must **stay where it is** until the bubble's
  left edge has passed it, 8 px further on. Before this task it disappeared
  after 1 px. Part of the badge shows in the bubble too. That is right: it was
  also painted before the bubble.
- **The badge's ghost in the bar** is almost gone. A straight strip about 2 px
  wide stays until task 2.5, because GPUI draws the solid middle of the badge
  first.
- **The label's ghost** stays until task 2.5.

## Done when
- [ ] All new tests fail before step 2 or 3 and pass after it. "Result"
      shows both runs.
- [ ] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. Every oracle measurement is 0, 0 and 0.
- [ ] The screenshot tests pass on GitHub.
- [ ] `cargo fmt --all --check`, and clippy for `gpui` and
      `glass-screenshot-tests`.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
