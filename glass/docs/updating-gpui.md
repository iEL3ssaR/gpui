# Moving to a newer GPUI

We follow **releases**, never GPUI's main branch. Our changes are a short row of
commits on top of a release:

```
v0.3.0 --- our commit 1 --- our commit 2 --- ...     = glass/0.3
v0.4.0 --- our commit 1 --- our commit 2 --- ...     = glass/0.4
```

Updating means replaying our commits on the new release. `glass/0.3` stays as it
was, so nothing that uses it can break.

## Steps

`v0.4.0` is an example.

```powershell
git fetch upstream --tags
git switch -c glass/0.4 glass/0.3
git rebase --onto v0.4.0 v0.3.0
```

1. Git stops where GPUI changed the same lines as we did. That is a conflict.
   An agent can solve it. The architect reviews each one.
2. Skip commits that we borrowed from GPUI and that the new release contains,
   such as the one from task 1.1: `git rebase --skip`.
3. Run all tests. The screenshot tests show whether glass still looks the same.
4. Compare the speed with `performance.md`.
5. Check every trap in `architecture.md` again.
6. Compare the version of naga in `Cargo.lock` with the one that `glass/wgsl/Cargo.toml`
   pins (from task 4.1). If GPUI moved to another 31.x, Cargo cannot use both, so move our
   pin with it. Otherwise move it only on purpose. After a move, run the tests of
   `glass-wgsl` and the cards again: its HLSL and its messages can differ.
7. Push `glass/0.4`. Then Meniscus changes one line to use it.

If it goes wrong, `git rebase --abort` puts everything back.

## What keeps this small

- Our code is in new files. GPUI's files get only a few added lines.
- One commit per task, so a conflict belongs to one clear change.
- We never reformat GPUI code.

## When to update

When a release has something we need, or about once a release. Not in the middle
of a stage. A single urgent fix can be taken with `git cherry-pick -x COMMIT`.
