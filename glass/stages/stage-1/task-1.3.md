# Task 1.3: Compare screenshots

**Plan review needed:** yes

## Goal
A test can say "this scene must look like this saved image", and shows what
changed when it does not.

## Instructions
1. Create a crate in `glass/screenshot-tests`, with `publish = false`. Add it to
   `members` in the root `Cargo.toml`. That should be the only change outside
   `glass/`, besides `Cargo.lock`.
2. Write a helper that draws a GPUI view at a given size and scale, and compares
   the result with `glass/screenshot-tests/references/NAME.png`.
3. Compare with a small tolerance per colour channel, plus a limit on how many
   pixels may exceed it. Explain the chosen values in a comment.
4. When it fails, save the actual image and a difference image in
   `target/glass-screenshots/`, and print both paths.
5. A missing reference image is a failure. References are only written when the
   environment variable `GLASS_UPDATE_REFERENCES=1` is set.
6. Add two scenes: coloured and rounded rectangles, and a paragraph of text. The
   text scene is what stage 4 will put glass on.
7. Describe how to use it in `glass/screenshot-tests/README.md`, in under 40
   lines.

## Out of scope
Anything with glass. Platforms other than Windows may skip these tests.

## For the person
Look at the reference images before you commit them. From then on, only you
approve changes to them.

## Done when
- [ ] Both scenes pass twice in a row.
- [ ] Changing one colour in a scene makes its test fail and writes both images.
      Undo that change afterwards.
- [ ] Deleting a reference image makes its test fail.
- [ ] Tests for the comparison itself cover: equal images, a difference within
      the tolerance, a difference above it, and different sizes.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer_

## Review
_Architect: GO or CHANGES_
