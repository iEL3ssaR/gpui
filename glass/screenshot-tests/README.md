# Glass screenshot tests

Run from the repository root in Developer PowerShell on Windows.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture
```

Exact oracles and saved references print the largest RGBA channel difference,
how many pixels changed and how many exceeded 2 levels. For saved references,
up to 4 pixels may exceed that limit in the original scenes. For blurred
references, every channel of every pixel must be within 4 levels of the
reference. Image dimensions must match. The comparison, Gaussian and
pixel shift tests run on every OS.

Use `screenshot_blur` to capture a scene and run `check_blur` against the CPU
Gaussian. The Gaussian comparison must pass before the test checks or
writes a blurred reference.

Give `gaussian` a capture containing only what was painted before this pane,
the visible column and row ranges and the standard deviation, all in device
pixels. It returns just the blurred rectangle. Place that rectangle on the
page without the pane to build the expected image.

The check prints the largest RGBA difference inside and outside the rectangle
even on success. Every channel must match exactly outside. Inside, every
channel must be within the supplied limit (2 levels for full-size blur).
No pixels are excused. Keep the exact oracle for sharp copies, zero blur
and properties such as a flat colour staying unchanged.

`backdrop_shifted` captures the content painted **before the glass** in
the same window. The test copies those pixels 12 device pixels right and
8 down inside the glass rectangle on the CPU. This avoids drawing clipped
glyphs a second time at a different position, which can change their edge
colors on WARP. Every channel must match exactly before the test checks or
writes the saved reference. `paragraph_with_backdrop` checks the zero-offset
case against the existing `paragraph.png` and cannot update it.

`backdrop_at_window_edge` compares only with its saved reference. The first
12 columns and 8 rows of the pane repeat the window's edge colours. The
oracle rejects reads outside the image.

Run `cargo run -p glass-screenshot-tests --example backdrop` on Windows.
Blur starts on at 10 px for the bar and 5 px for the bubble. The title
shows both settings, the blur state and the horizontal offset.

| Input | Effect |
|---|---|
| Space | Turn blur off or back on at the selected strength |
| Wheel, Up or Down | Adjust the bar from 0 to 20 px in 0.5 px steps. The bubble uses half the bar's strength. |
| Click | Switch between 0 and 8 px of horizontal offset. Only visible with blur off. |
| Move the mouse | Slide the bubble along the bar |
| M | Start or pause the page sliding behind the glass by one device pixel per frame |

Judge motion with M at **100% or 200% Windows display scale**. At intermediate
scales, rounding can make the page itself tremble even without glass.

When building an oracle, use `views.capture` for each stage you need.
For unshifted glass, a plain capture without glass can be the expected
image. For shifted glass, start with the page without glass so later
content outside the rectangle stays visible. Always read shifted pixels
from a separate image containing only earlier paint. Otherwise a later
rectangle can appear in both the copy and the oracle and hide a bug.
In `backdrop_shifted` the glass comes last, so a clone of the earlier
capture supplies the page. Specify the destination ranges and offset in
device pixels in the test. Out-of-bounds reads fail the test.

On failure, open `target/glass-screenshots/NAME-actual.png` and
`NAME-diff.png`. An oracle failure also saves `NAME-oracle.png`. Pink
marks differences from an exact oracle or pixels exceeding the applicable
blur or reference limit. Yellow marks areas missing from either image,
including a missing or unreadable reference.
Running that scene again removes its previous outputs.

## Update one reference

Use the full test name, `scenes::rectangles`, `scenes::paragraph`,
`scenes::backdrop_shifted`, `scenes::backdrop_at_window_edge`,
`scenes::backdrop_reach_after`, `scenes::backdrop_reach_before`,
`scenes::backdrop_in_layer`, `scenes::blur::blur_paragraph` or
`scenes::blur::stack::blur_on_blur`.

```powershell
try {
    $env:GLASS_UPDATE_REFERENCES = "1"
    cargo nextest run --locked -p glass-screenshot-tests -- --exact scenes::rectangles
} finally {
    Remove-Item Env:GLASS_UPDATE_REFERENCES
}
```

A match leaves the PNG untouched. To save an intended change within the
limits, delete just that scene's old PNG first. Every write **fails** the
test. Inspect the new PNG in `glass/screenshot-tests/references/`, then
rerun with updates off. Only the person approving the change accepts it.
For an intentional update of all scenes, replace `-- --exact scenes::rectangles`
with `--no-fail-fast` so all tests run.
