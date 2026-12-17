# GPUI with glass

A fork of [GPUI](https://github.com/zed-industries/gpui) that lets an element
copy, blur and bend what the window has already drawn behind it. It is the
foundation for **Meniscus**, a glass UI framework that will live in its own
repository.

- Based on: GPUI 0.3.0
- Working branch: `glass/0.3`
- Platform: Windows first. Other platforms keep compiling but draw no glass yet.
- Status: early development, nothing here is stable.

Everything specific to this fork is in `glass/`. The rest is GPUI, with as few
changes as possible. GPUI is licensed under Apache-2.0; see `LICENSE-APACHE`.

| File | What it answers |
|---|---|
| [roadmap.md](roadmap.md) | What is done, and what is next? |
| [docs/how-gpui-works.md](docs/how-gpui-works.md) | How does GPUI draw, in plain words? |
| [docs/architecture.md](docs/architecture.md) | How does it work, and where does code go? |
| [docs/visual-target.md](docs/visual-target.md) | What should it look like? |
| [docs/decisions.md](docs/decisions.md) | Why did we choose this? |
| [docs/updating-gpui.md](docs/updating-gpui.md) | How do we follow new GPUI versions? |
| [docs/workflow.md](docs/workflow.md) | How do the person and the agents work together? |
| [AGENTS.md](AGENTS.md) | What must an agent know before it starts? |
| [stages/](stages/) | What exactly has to be built? |
