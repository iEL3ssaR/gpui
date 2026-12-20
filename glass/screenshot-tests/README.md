# Glass screenshot tests

Run from the repository root in Developer PowerShell on Windows.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture
```

Each scene prints the largest RGBA channel difference, how many pixels
changed and how many exceeded 2 levels. Up to 4 pixels may exceed that
limit. Image dimensions must match. Only comparison tests run on other OSes.

On failure, open `target/glass-screenshots/NAME-actual.png` and
`NAME-diff.png`. Pink marks pixels over the limit. Yellow marks areas
missing from either image, including a missing or unreadable reference.
Running that scene again removes its previous outputs.

## Update one reference

Use the full test name, either `scenes::rectangles` or `scenes::paragraph`.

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
For an intentional update of both scenes, replace `-- --exact scenes::rectangles`
with `--no-fail-fast` so both tests run.
