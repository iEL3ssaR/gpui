# Glass screenshot tests

Run from the repository root in Developer PowerShell on Windows.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture
```

Each comparison prints the largest RGBA channel difference, how many pixels
changed and how many exceeded 2 levels. For saved references, up to 4 pixels
may exceed that limit. Image dimensions must match. Only comparison tests
run on other OSes.

`backdrop_shifted` first compares the shifted backdrop with an oracle
that redraws the clipped content 12 px right and 8 px down in the same
window. Every channel must match exactly before the test checks or writes
the saved reference. `paragraph_with_backdrop` checks the zero-offset
case against the existing `paragraph.png` and cannot update it.

On failure, open `target/glass-screenshots/NAME-actual.png` and
`NAME-diff.png`. An oracle failure also saves `NAME-oracle.png`. Pink
marks any difference from the oracle or pixels over the channel limit
for a saved reference. Yellow marks areas missing from either image,
including a missing or unreadable reference.
Running that scene again removes its previous outputs.

## Update one reference

Use the full test name, `scenes::rectangles`, `scenes::paragraph` or
`scenes::backdrop_shifted`.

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
