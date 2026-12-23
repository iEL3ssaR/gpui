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

### Reproduce the failures first

Before editing scene ordering, run the focused GPUI and Windows screenshot
tests with `--no-fail-fast` and reference updates off. Record the actual
batch labels and oracle differences for each failure. A missing PNG alone
doesn't demonstrate the bug.

In `crates/gpui/src/scene/glass_backdrop.rs`, drive `Scene::insert_primitive`,
layer push/pop where applicable, `finish()` and `batches()` in paint order.
Use translucent quads throughout.

- Paint the existing pane (left edge 10, reach 4), then a quad in columns
  `7..9` within its height. Expect backdrop then quad. Repeat inside one
  layer to exercise the bounds used when inserting a split part.
- Paint a background quad, then an underline and a quad covering it, both
  in that same strip, then the pane. The underline forces the covering quad
  to order 2 while the visible pane overlaps only order 1. Expect quad,
  underline, quad, backdrop. The pane can share order 2 and draw last by kind.
- Paint the bar, its left strip at `10..11`, then a smaller bubble inside
  the bar with reach 4. Try left edges 12 (one pixel gap) and 14 (only the
  outermost read column overlaps). Expect
  `["backdrops (1)", "quads (1)", "backdrops (1)"]` instead of the two
  panes batching together. Keep the independent single-pane test above.
- In one layer paint the pane then an overlapping rounded quad. Expect
  backdrop then quad even though quads sort first at equal order.

### Screenshot oracles

Use `screenshot_with_oracle` at 1x in a 192 × 112 window. All ranges below
are half-open device pixels. Paint a translucent navy background and a
translucent teal stripe at `124..132` across the full height as the base.
The stripe makes the shift visible even when the expected corner is clear.
All marks are bright translucent orange. Use no opaque quads or outlines.

The actual pane covers `64..160 × 40..96`, reach 16, offset (12, 8).
Capture both views without glass in the same window. Start with a clone of
**page** and use `shift_pixels` to replace the pane from immutable **before**
at `52..148 × 32..88`. Never redraw shifted content or sample later paint.

| Test and actual paint order | Before | Page |
|---|---|---|
| `backdrop_reach_after` — base, pane, mark at `48..62 × 24..38` | Base only | Base and mark |
| `backdrop_reach_before` — base, a light IBM Plex Sans H under that mark, mark, pane | Base, H and mark | Clone of before. Glass is last |
| `backdrop_in_layer` — base, then one `Window::paint_layer` containing the pane followed by a mark at `88..96 × 56..68` | Base only | Base and the in-layer mark |

Keep the H clear of the pane and overlapping the mark so the text layer
raises the mark's order. In the first two tests the mark misses the pane
on both axes. Its sampled corner lands at `64..74 × 40..46`. That patch
must show only navy in the first test and the marked pixels in the second.

For the layer test, add a helper beside `shift_pixels` in
`glass/screenshot-tests/src/oracle.rs`. Over the intersection of the top
item and the pane, first assert exact RGBA equality between **before** and
the shifted expected image, then restore only that intersection from
**page**. Here both the original and sampled backgrounds are uniform navy.
The ghost at `100..108 × 64..76` lies entirely outside the restored mark.

### Scene edits

Line numbers refer to `crates/gpui/src/scene.rs` at `ed766476`. Put two
private helpers visible to the parent in `scene/glass_backdrop.rs`.
`Primitive::order_bounds` takes the already computed clipped bounds, returns
`Backdrop::read_bounds()` for a backdrop and passes the supplied bounds
through unchanged for every other kind. `PrimitiveKind::splits_layer` matches
exactly native views and backdrops.

| Current lines | Planned edit |
|---|---|
| 231–234, then 235 | Keep the clipped visibility check intact. Immediately after it compute the ordering bounds. A fully clipped pane still disappears before reach is considered. |
| 240, 252 | Join the ordering bounds into the layer and use them for direct tree insertion. The same rectangle drives the overlap query and storage in `bounds_tree.rs` 762–797. |
| 208, 213 | In `insert_layer_part` use the helper for both the first bounds and every joined bounds. The existing insertion at 217–219 then sees the singleton pane's full read area. |
| 49–51, 147, 243 | Generalize the flag and comment to `needs_split`, initialize it to false and accumulate it with `splits_layer` for visible items. |
| 166–167, 181–187, 194 | Use the flag, name the existing routine `insert_split_layer`, update its explanation and use the same predicate at each split. |

Keep lines 188–193 and 195–201. Walk the layer's recorded ranges in order,
flush the preceding run, insert each native view or backdrop alone, then
flush the tail. Empty parts already return at 205–207. Keep the unsplit
path, parent-before-child queue, sharing limits at 146 and 210, replay,
kind order and batching unchanged. Leave opaque drawing and the rule for
overlapping panes to tasks 2.5 and 2.6.

### Prove unchanged orders without backdrops

For any paint sequence without backdrops the visibility decisions and
transformed, clipped bounds are identical. The split predicate reduces to
the old native-view test at both sites. Each layer therefore has identical
ranges, unions, kinds and split points, including nested and replayed layers.
Starting with the same empty tree, every call at 172, 219 or 252 receives
the same triple of bounds, kind and maximum shared kind in the same sequence.
By induction each call returns the same numeric order and leaves the same
tree for the next call. The same primitives receive those orders.

Check this with a temporary comparison in the fork's scene test module on
both revisions. Record each primitive's identity and numeric order before
sorting, then the finished batches, for direct paint and full replay. Use
overlapping quad, underline, quad at A, a disjoint quad at B, a parent with
two underlines around a nested quad at A, then a layer with quad, native
view, quad at A. Compare both runs exactly and report the values in Result.
Remove the temporary probe and run the existing layer and native-view tests.

### Files and checks

- `crates/gpui/src/scene.rs` is the only upstream GPUI file, about 19
  existing lines replaced and one insertion, including comments.
- `crates/gpui/src/scene/glass_backdrop.rs` is the only other existing file
  under `crates/`, about 15 lines of helpers and 90–120 lines of tests.
- Under `glass/screenshot-tests/`, allow about 130–170 lines in
  `src/scenes.rs`, 20–30 in `src/oracle.rs` and three new named PNGs in
  `references/`. Add trap 8 about same-order layers to
  `glass/docs/architecture.md` in about four lines. No renderer, window,
  bounds tree, existing reference or tolerance changes.

Rerun the focused cases after the bounds change and after splitting layers.
Require 0, 0, 0 against each oracle before generating its reference with
the exact test filter. Inspect the three new images, rerun with updates off
and leave visual approval to the person. Run the package, workspace and
format checks under Done when and locked all-target clippy with warnings
denied for both named crates. Record both runs and every GPUI change from
`git diff --unified=0 -- crates` in Result. Report GitHub WARP separately
when the workflow runs.

## Plan review
**GO**, with the five points below. They are part of the plan now and need no
new one. Point 1 replaces the plan's "Scene edits" table.

I built the plan's tests and a version of the fix in a temporary copy of the
repository, on the RTX 5090. I did not run WARP. Nothing in this repository
changed except this section.

### The five questions

**1. Do both directions of trap 2 and the layer trap have a test that fails
first? Yes.** Each fails today for its own reason, and passes with the fix:

| Test | Today |
|---|---|
| Unit, after | `quads (1)`, `backdrops (1)`: the quad is drawn first |
| Unit, after, in one layer | The same |
| Unit, before | `quads (1)`, `underlines (1)`, `backdrops (1)`, `quads (1)`: the covering quad is drawn too late |
| Unit, rounded quad in a layer | `quads (1)`, `backdrops (1)` |
| `backdrop_reach_after` | Oracle 178, 60, 60. The 60 pixels are the patch `64..74 × 40..46` |
| `backdrop_reach_before` | Oracle 178, 60, 60. The same patch, now missing its mark |
| `backdrop_in_layer` | Oracle 178, 192, 192. The mark and its ghost, 96 pixels each |

With the fix all three oracles measure 0, 0, 0. The first number depends on
the colours. The pixel counts should be the same in "Result".

**2. Does the two-pane test match what the person saw? Yes.** The strip at
`10..11` is the bar's left outline, and a bubble at 12 leaves one empty
column. Today both 12 and 14 give `backdrops (2)`, `quads (1)`. With the fix
both give the expected three batches. 14 is really the last pixel of the
reach: at 15 the two panes share a batch again.

**3. Do scenes without backdrops keep exactly their orders? Yes.** For every
other kind `order_bounds` returns the bounds it was given, and `splits_layer`
is the old native-view test. So `BoundsTree::insert` gets the same calls in
the same sequence. All existing `gpui` unit tests passed with the fix. The
temporary comparison is still needed, because those tests check batches and
not the order numbers. Record the old values **before** editing `scene.rs`.

**4. Does any test use opaque rectangles? No.** Background, stripe and marks
are all translucent. Give each an alpha below 1 in the colour itself. The
rounded quad exists only in a unit test, which draws nothing.

**5. Does every oracle say what its captures contain? Yes, and correctly.**

| Test | Moved pixels come from | Holds the later mark? |
|---|---|---|
| `backdrop_reach_after` | Base only | No. It is only in the page |
| `backdrop_reach_before` | Base, H and mark | Nothing is painted after the glass, so before and page are the same |
| `backdrop_in_layer` | Base only | No. It is only in the page |

In `backdrop_in_layer` the pixels under the mark are the same with and without
the shift, and the ghost lies outside the part taken from the page.

### While building

1. **Change five lines in `scene.rs`, not about 20, and rename nothing.**
   `glass/AGENTS.md` forbids renaming GPUI code, and the task asks for as few
   lines as possible. Keep `has_native_view`,
   `insert_layer_around_native_views` and their comments. This is enough, and
   it is what I tested:

   | Line | Edit |
   |---|---|
   | 194 | `if primitive.kind().splits_layer() {` |
   | 208 | `let mut bounds = first.order_bounds(first.clipped_bounds());` |
   | 213 | `bounds = bounds.join(&primitive.order_bounds(primitive.clipped_bounds()));` |
   | after 234 | New: `let clipped_bounds = primitive.order_bounds(clipped_bounds);` |
   | 243 | `layer.has_native_view \|= kind.splits_layer();` |

   Lines 240 and 252 then use the right bounds without being changed. The old
   names no longer tell the whole story, so say in the doc comment of
   `splits_layer` that `has_native_view` now also counts backdrops.
2. **Test the new oracle helper** next to the tests of `shift_pixels`, with
   small images. One test: only the part inside the glass is taken from the
   page. The other: it panics when the pixels under the item differ. Tasks 2.5
   and 2.6 rely on that check, and nothing else would notice if it were
   missing.
3. **See the in-layer reach test fail for its own reason.** At first it fails
   only because the layer is not split yet. Split the layers while 208 and 213
   still use the clipped bounds, and run it. In my copy it was then the only
   test of the plan that failed. Only this test protects those two lines.
4. **Name the limit of nested layers in trap 8.** Text painted before the
   glass, both inside one outer `paint_layer`, is in a layer of its own. GPUI
   draws a nested layer above everything in its parent, so that text ends up
   on top of the glass and is missing from the copy. That is how
   `Window::paint_layer` is documented, and this task does not change it. I
   read this in the source and did not test it.
5. **Add the three tests to `glass/screenshot-tests/README.md`,** where it
   lists the names for updating one reference. This permits that change.

## Result

### What changed

Backdrops now enter the bounds tree with their read area after the existing
visibility check. The native-view split also isolates each backdrop. Both
the initial bounds and the union for a split part use the read area.
The upstream file has the five edits from Plan review. The helpers and
six scene regressions live in the fork's scene module.

Added three 192 × 112 references, their screenshot tests, `restore_item`
and two tests for it. Added the three names to the screenshot README and
trap 8 to the architecture document. Nested text still draws above its
parent layer as documented by `Window::paint_layer`. I did not change or
test that text case. No existing reference, tolerance, renderer, bounds
tree or sharing rule changed.

### Failures before editing the scene

I ran these commands on Windows with reference updates off.

1. `cargo nextest run --locked -p glass-screenshot-tests -E "test(oracle::)" --no-fail-fast`
   first reported E0425 at both new calls. With an empty helper, 2 passed
   and 2 failed. `restore_only_takes_the_part_of_the_item_inside_the_glass`
   left two pixels at 1 instead of 9. `restore_rejects_a_changed_background_under_the_item`
   failed to panic on a one-level alpha change at (2, 1). Both passed once
   I implemented the helper, before the scene fix, and again after it.
2. `cargo nextest run --locked -p gpui -E "test(scene::glass_backdrop)" --no-capture --no-fail-fast`
   gave 4 passed, 6 failed, 546 skipped. The three existing tests and the
   temporary comparison ran successfully. All six new regressions failed.
3. `cargo nextest run --locked -p glass-screenshot-tests -E "test(oracle::) | test(backdrop_reach) | test(backdrop_in_layer)" --no-capture --no-fail-fast`
   gave 4 passed, 3 failed, 9 skipped. All three screenshots failed the
   oracle before reaching the saved-reference check.

Each row below failed before the scene edits and passed after them.
Q, U and B mean one quad, underline and backdrop respectively. B2 means
two backdrops in a single batch.

| Scene test | Before | After |
|---|---|---|
| `quad_in_reach_draws_after_backdrop` | Q B | B Q |
| `quad_in_reach_draws_after_backdrop_in_layer` | Q B | B Q |
| `higher_order_quad_in_reach_draws_before_backdrop` | Q U B Q | Q U Q B |
| `bubble_reads_bar_outline_across_one_pixel_gap` | B2 Q | B Q B |
| `bubble_reads_bar_outline_at_last_pixel_of_reach` | B2 Q | B Q B |
| `rounded_quad_draws_after_backdrop_in_layer` | Q B | B Q |

### Isolating the layer failure

I ran `cargo nextest run --locked -p gpui -p glass-screenshot-tests -E "test(scene::glass_backdrop) | test(oracle::) | test(backdrop_reach) | test(backdrop_in_layer)" --no-capture --no-fail-fast` at each step below. The filter skipped 555 tests.

| Scene changes, using original line numbers | Passed | Failed | What still failed |
|---|---:|---:|---|
| Ordering bounds after 234 only | 12 | 5 | Both layer unit tests, the layer oracle and two missing reach references |
| Also split at 194 and 243 | 13 | 4 | In-layer reach and three missing references |
| Same code with the three references and updates off | 16 | 1 | Only `quad_in_reach_draws_after_backdrop_in_layer`, still Q B |
| Also order split parts by read bounds at 208 and 213 | 17 | 0 | All passed, including the three saved references |

The third run isolated the fault. The layer already split, but the
singleton pane still entered the tree with only its visible bounds.
Changing 208 and 213 gave B Q.

### Screenshot measurements

Each triple gives maximum RGBA channel difference, changed pixels and
pixels over two levels. Columns correspond to `backdrop_reach_after`,
`backdrop_reach_before` and `backdrop_in_layer`.

| Oracle run | Reach after | Reach before | In layer |
|---|---|---|---|
| Before scene edits, all three failed | 186, 60, 60 | 186, 60, 60 | 186, 192, 192 |
| Direct insertion fixed | 0, 0, 0 | 0, 0, 0 | 186, 192, 192 |
| Layer split, before writing references | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |
| Individual reference writes | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |
| Layer split, updates off | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |
| Split part bounds fixed, all three passed | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |
| Final package run | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |

I inspected the actual, expected and difference images. The later mark
left a ghost at `64..74 × 40..46`. The earlier mark was missing from that
same patch. Inside the layer the original 8 × 12 mark disappeared and
another appeared 12 pixels right and 8 down. The peak of 186 reflects
the colours used here. All affected pixel counts matched the review.

After the three exact oracle matches I set `GLASS_UPDATE_REFERENCES=1`
only for individual runs of
`cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::NAME`
with `NAME` set to each of the three names above. Each run wrote its PNG
and failed as designed (1 failed, 15 skipped). I inspected the three PNGs.
With updates off each saved reference measured 0, 0, 0 in both subsequent
focused runs.

### Orders without backdrops

The temporary comparison recorded direct paint and full replay before
editing `scene.rs` and in all four focused runs above. All ten records
matched exactly. With A at x = 0 and B at x = 20, the per-kind vectors
before sorting were identical across the ordinary, nested and native-view
layers.

| Kind | Before, direct and replay | After, direct and replay |
|---|---|---|
| Quads by position and order | A1, A2, B1, A3, A3, A4 | A1, A2, B1, A3, A3, A4 |
| Underlines | 1, 2, 2 | 1, 2, 2 |
| Native view | 3 | 3 |

The finished batches were always `quads (2)`, `underlines (1)`, `quads (1)`,
`underlines (2)`, `quads (2)`, `native views (1)`, `quads (1)`.
For all non-backdrop kinds the helpers pass through the original clipped
bounds and split only at native views. Thus the same tree receives the
same inputs in the same sequence, as in the plan's induction argument.
I removed the temporary comparison before the following checks.

### Final local checks

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 579 passed, 2 skipped. The D3D11 debug layer was active and reported 0 messages on frames 0 and 1. |
| `cargo fmt --all --check` | Exit 0, no output. |
| `cargo clippy --locked -p gpui --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed. |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 818 passed, 3 skipped. |
| `git diff --check` | Exit 0. Git warned about LF to CRLF conversion in the architecture document, oracle and scenes. |

The final package run also measured **0, 0, 0** for the existing
`backdrop_shifted` oracle. All eight saved-image comparisons measured
**0, 0, 0** each, including the three new scenes, `backdrop_shifted`,
`backdrop_at_window_edge`, `paragraph`, `paragraph_with_backdrop` and
`rectangles`. The workspace run captures passing test output.

Cargo warned about the existing unused `workspace.package.publish` field.
The initial focused `rustfmt --check` requested two line wraps. I ran
`rustfmt glass/screenshot-tests/src/scenes.rs glass/screenshot-tests/src/oracle.rs`
before the successful workspace format check. I did not run GitHub, WARP,
other platforms or the interactive example. Visual approval of the new
references and the example check remain with the person.

### Every change to existing GPUI files

`git diff --numstat -- crates` reported 5 additions and 4 deletions in
`scene.rs`, and 117 additions and 2 deletions in the fork's
`scene/glass_backdrop.rs`. The complete output of
`git diff --unified=0 -- crates` follows.

<details>
<summary>Both files, including all six scene tests</summary>

```diff
diff --git a/crates/gpui/src/scene.rs b/crates/gpui/src/scene.rs
index 66689be7..be79c0a1 100644
--- a/crates/gpui/src/scene.rs
+++ b/crates/gpui/src/scene.rs
@@ -194 +194 @@ impl Scene {
-            if primitive.kind() == PrimitiveKind::NativeView {
+            if primitive.kind().splits_layer() {
@@ -208 +208 @@ impl Scene {
-        let mut bounds = first.clipped_bounds();
+        let mut bounds = first.order_bounds(first.clipped_bounds());
@@ -213 +213 @@ impl Scene {
-            bounds = bounds.join(&primitive.clipped_bounds());
+            bounds = bounds.join(&primitive.order_bounds(primitive.clipped_bounds()));
@@ -234,0 +235 @@ impl Scene {
+        let clipped_bounds = primitive.order_bounds(clipped_bounds);
@@ -243 +244 @@ impl Scene {
-            layer.has_native_view |= kind == PrimitiveKind::NativeView;
+            layer.has_native_view |= kind.splits_layer();
diff --git a/crates/gpui/src/scene/glass_backdrop.rs b/crates/gpui/src/scene/glass_backdrop.rs
index 86f997fc..12151865 100644
--- a/crates/gpui/src/scene/glass_backdrop.rs
+++ b/crates/gpui/src/scene/glass_backdrop.rs
@@ -1 +1 @@
-use super::{DrawOrder, Primitive};
+use super::{DrawOrder, Primitive, PrimitiveKind};
@@ -43,0 +44,17 @@ impl Backdrop {
+impl Primitive {
+    pub(super) fn order_bounds(&self, clipped: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
+        match self {
+            Self::Backdrop(backdrop) => backdrop.read_bounds(),
+            _ => clipped,
+        }
+    }
+}
+
+impl PrimitiveKind {
+    /// The layer's `has_native_view` flag now also counts backdrops, which
+    /// must copy the scene before later items in the same layer are drawn.
+    pub(super) fn splits_layer(self) -> bool {
+        matches!(self, Self::NativeView | Self::Backdrop)
+    }
+}
+
@@ -53 +70 @@ mod tests {
-    use crate::{Quad, Scene, point};
+    use crate::{Corners, Quad, Scene, Underline, point, rgba};
@@ -116,0 +134,98 @@ mod tests {
+
+    fn quad(bounds: Bounds<ScaledPixels>) -> Quad {
+        Quad {
+            bounds,
+            content_mask: ContentMask { bounds },
+            background: rgba(0xff8020cc).into(),
+            ..Default::default()
+        }
+    }
+
+    fn underline(bounds: Bounds<ScaledPixels>) -> Underline {
+        Underline {
+            order: 0,
+            pad: 0,
+            bounds,
+            content_mask: ContentMask { bounds },
+            color: rgba(0xffffffcc).into(),
+            thickness: ScaledPixels(1.),
+            wavy: false.into(),
+        }
+    }
+
+    fn labels(mut scene: Scene) -> Vec<String> {
+        scene.finish();
+        scene.batches().map(|batch| batch.label()).collect()
+    }
+
+    #[test]
+    fn quad_in_reach_draws_after_backdrop() {
+        let mut scene = Scene::default();
+        scene.insert_primitive(backdrop());
+        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
+        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
+    }
+
+    #[test]
+    fn quad_in_reach_draws_after_backdrop_in_layer() {
+        let mut scene = Scene::default();
+        scene.push_layer();
+        scene.insert_primitive(backdrop());
+        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
+        scene.pop_layer();
+        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
+    }
+
+    #[test]
+    fn higher_order_quad_in_reach_draws_before_backdrop() {
+        let mut scene = Scene::default();
+        scene.insert_primitive(quad(rect(0., 0., 60., 70.)));
+        // Covering an underline forces this quad above the background's order.
+        scene.insert_primitive(underline(rect(7., 34., 9., 35.)));
+        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
+        scene.insert_primitive(backdrop());
+        assert_eq!(
+            labels(scene),
+            ["quads (1)", "underlines (1)", "quads (1)", "backdrops (1)"]
+        );
+    }
+
+    fn bar_and_bubble(left: f32) -> Vec<String> {
+        let mut scene = Scene::default();
+        scene.insert_primitive(backdrop());
+        scene.insert_primitive(quad(rect(10., 20., 11., 60.)));
+        let mut bubble = backdrop();
+        bubble.copy.bounds = rect(left, 30., left + 20., 50.);
+        scene.insert_primitive(bubble);
+        labels(scene)
+    }
+
+    #[test]
+    fn bubble_reads_bar_outline_across_one_pixel_gap() {
+        assert_eq!(
+            bar_and_bubble(12.),
+            ["backdrops (1)", "quads (1)", "backdrops (1)"]
+        );
+    }
+
+    #[test]
+    fn bubble_reads_bar_outline_at_last_pixel_of_reach() {
+        // The bubble reads from column 14 - 4 = 10, exactly the outline.
+        assert_eq!(
+            bar_and_bubble(14.),
+            ["backdrops (1)", "quads (1)", "backdrops (1)"]
+        );
+    }
+
+    #[test]
+    fn rounded_quad_draws_after_backdrop_in_layer() {
+        let mut scene = Scene::default();
+        scene.push_layer();
+        scene.insert_primitive(backdrop());
+        scene.insert_primitive(Quad {
+            corner_radii: Corners::all(ScaledPixels(3.)),
+            ..quad(rect(20., 30., 40., 50.))
+        });
+        scene.pop_layer();
+        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
+    }
```

</details>

## Review
**GO**

GitHub is the only open item. Its run must pass, and its WARP numbers still
have to go into "Result".

**Every new test fails without the scene change.** I put `scene.rs` back to
the last commit, kept everything else, ran the tests, and restored the file.
Checksums of the code, tests and references were the same before and after.

| Test | Without the change | With it |
|---|---|---|
| `quad_in_reach_draws_after_backdrop`, and the same in a layer | Quad, backdrop | Backdrop, quad |
| `higher_order_quad_in_reach_draws_before_backdrop` | Backdrop before the last quad | Backdrop last |
| Both `bubble_reads_bar_outline_…` tests | Two backdrops together, then the quad | Backdrop, quad, backdrop |
| `rounded_quad_draws_after_backdrop_in_layer` | Quad, backdrop | Backdrop, quad |
| `backdrop_reach_after`, oracle | 186, 60, 60 | 0, 0, 0 |
| `backdrop_reach_before`, oracle | 186, 60, 60 | 0, 0, 0 |
| `backdrop_in_layer`, oracle | 186, 192, 192 | 0, 0, 0 |

The existing tests passed in both states. The two tests of `restore_item` do
not depend on the scene, so I broke the helper instead. Without its check, the
"rejects" test failed. When it took the whole item from the page, the "only
takes the part" test failed. No other test noticed either mistake.

With only lines 208 and 213 put back, exactly one unit test failed:
`quad_in_reach_draws_after_backdrop_in_layer`. This matches "Result".

**Scenes without backdrops keep their orders.** I ran a temporary test on the
old and the new `scene.rs`: 3,000 random scenes with shadows, quads,
underlines, moved glyphs, clips, layers up to four deep and native views,
1,875 of those inside a layer. It wrote down the order of every item and the
batches, for direct paint and for replay. Both outputs were identical, byte
for byte. The code says the same: for other kinds `order_bounds` returns what
it was given, and `splits_layer` is the old native-view test.

**The oracles read from the right captures.**

| Test | Moved pixels come from |
|---|---|
| `backdrop_reach_after`, `backdrop_in_layer` | `Base`, which has no mark |
| `backdrop_reach_before` | The scene without glass, with the H and the mark. The glass is painted last |

Background, stripe and marks are all translucent. I looked at the three new
references, and they show what the task describes.

**Changed lines.** The diff in "Result" is identical to `git diff` for
`crates/`. In GPUI's own files only `scene.rs` changed: four lines replaced
and one added, exactly those from the plan review. Nothing was renamed.

**Nothing extra.** The other changes are the fork's own scene module, trap 8,
the three names in the screenshot README, the helper, the tests and three new
PNGs. Existing references, tolerances, tests, `bounds_tree.rs`, the renderer
and the task text are unchanged. All five points of the plan review are done.

**Checks in this repository, RTX 5090**

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 579 passed, 2 skipped. All four oracles and all eight reference comparisons measure 0, 0, 0. Debug layer active, 0 messages |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 818 passed, 3 skipped |
| `cargo fmt --all --check` and `git diff --check` | Exit 0 |
| Clippy for `gpui` and `glass-screenshot-tests` | Passed |
| The example | Checked by the person. I did not open it |

**WARP.** In a temporary copy that uses the software renderer, all 16
screenshot tests passed. Expect these numbers on GitHub: 0, 0, 0 for all four
oracles, the three new references and `backdrop_at_window_edge`;
`backdrop_shifted` 1, 306, 0; `paragraph` and `paragraph_with_backdrop`
1, 6318, 0; `rectangles` 1, 100, 0.

**Before you commit:** add the three new PNGs in
`glass/screenshot-tests/references/`.
