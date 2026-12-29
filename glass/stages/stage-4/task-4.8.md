# Task 4.8: The hybrid card on a light page

**Plan review needed:** no

## Goal
The hybrid card on a light page, as it looks at rest.

## Context
Read the stage `README.md` and task 4.7. Hybrid light is frosted light, with these
differences (`HYBRID` and `faceOf` in `glass-surface.tsx`):

| Part | Hybrid light |
|---|---|
| Corners | Round: `length(max(q, 0)) + min(max(q.x, q.y), 0) - r` |
| Shine | 0.297 |
| Tint colour, tint amount, adaptive | None |

**In the demo, the light of this card follows the pointer. We leave that out.** It is
movement, and belongs to Meniscus. Our light always comes from straight above, which is how
the demo looks while the pointer is outside its page. Do not add a value for it. The
formulas are in `faceFinish` (`follow` and `uLightDir`) for whoever builds it later.

On a **dark** page, hybrid is the liquid card. That is task 4.9.

## Instructions
1. Add hybrid light to `glass/card`, to the example, and to the calculation on the CPU.

## Out of scope
The dark page. Light that follows the pointer.

## For the person
The public site does not show this card alone. It is on a page that only exists while
developing, `surface-lab`. To see it, make a copy of the project, so that the original stays
untouched:

```powershell
git clone C:\dev\personal\liquid-glass C:\dev\personal\liquid-glass-demo
cd C:\dev\personal\liquid-glass-demo
pnpm install
pnpm dev
```

Open the address it shows, with `/surface-lab` behind it. I have not run this. Without it, compare
hybrid with our own frosted card: the corners have another shape, and the light is stronger.

**Keep the mouse outside the page of the demo.** Otherwise its light turns, and ours does not.

## Done when
- [ ] The card matches the CPU within 2 levels for every pixel, at the sizes and scales of
      task 4.4.
- [ ] One saved reference that the person has approved.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - squircle corners;
  - the shine of the frosted card.
- [ ] `cargo nextest run --locked -p glass-card -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] The person has looked at it at 100% and 200%.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
