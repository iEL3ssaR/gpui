mod platform;

use std::{cell::Cell, fmt, time::Duration};

use gpui::{
    BenchAppContext, Bounds, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, TextRenderingMode, Window, canvas, div, point, px, rgb, size,
};
use gpui_platform_windows::D3D11HeadlessRenderer;
use platform as gpui_platform;

// Left, top, width, height and Gaussian strength, all in logical pixels.
type Pane = [f32; 5];

fn scenes() -> Vec<Input> {
    let card = |strength| [760., 390., 400., 300., strength];
    vec![
        Input::new("Page", vec![]),
        Input::new("Sharp card", vec![card(0.)]),
        Input::new("Input 3.5", vec![[760., 518., 400., 44., 3.5]]),
        Input::new("Card 3", vec![card(3.)]),
        Input::new("Card 3.5", vec![card(3.5)]),
        Input::new("Card 3.9", vec![card(3.9)]),
        Input::new("Card 10", vec![card(10.)]),
        Input::new("Card 20", vec![card(20.)]),
        Input::new(
            "Bar and bubble",
            vec![[640., 508., 640., 64., 10.], [912., 512., 96., 56., 3.]],
        ),
        Input::new(
            "Six panes",
            vec![
                [220., 210., 200., 120., 3.],
                [860., 210., 200., 120., 3.5],
                [1500., 210., 200., 120., 6.],
                [220., 750., 200., 120., 10.],
                [860., 750., 200., 120., 11.8],
                [1500., 750., 200., 120., 20.],
            ],
        ),
        Input::new("Whole window 3", vec![[0., 0., 1920., 1080., 3.]]),
        Input::new("Whole window 3.5", vec![[0., 0., 1920., 1080., 3.5]]),
        Input::new("Whole window 10", vec![[0., 0., 1920., 1080., 10.]]),
        Input::new("Whole window 20", vec![[0., 0., 1920., 1080., 20.]]),
    ]
}

struct Input {
    name: &'static str,
    panes: Vec<Pane>,
    counts: Cell<Option<[u64; 5]>>,
    minimum: Cell<Option<Duration>>,
}

impl Input {
    fn new(name: &'static str, panes: Vec<Pane>) -> Self {
        Self {
            name,
            panes,
            counts: Cell::default(),
            minimum: Cell::default(),
        }
    }

    fn record(&self, steps: usize) {
        let (frames, minimum) = platform::take_sample();
        assert_eq!(frames, steps, "{}: GPU submissions", self.name);
        if let Some(time) = minimum {
            self.minimum
                .set(Some(self.minimum.get().map_or(time, |old| old.min(time))));
        }
        let counts = D3D11HeadlessRenderer::backdrop_counts();
        assert_eq!(counts[0], self.panes.len() as u64);
        if let Some(previous) = self.counts.replace(Some(counts)) {
            assert_eq!(counts, previous, "{}: work changed", self.name);
        }
    }
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

// The macro owns one input across all Criterion calls for that scene.
// Print alongside its GPUI report, skipping filtered-out inputs.
impl Drop for Input {
    fn drop(&mut self) {
        if let Some([copies, copied, steps, blurred, reads]) = self.counts.get() {
            let time = self.minimum.get().map_or_else(
                || "unavailable".to_string(),
                |t| format!("{} ns", t.as_nanos()),
            );
            eprintln!(
                "{}: {copies} copies, {copied} copied pixels, {steps} steps, {blurred} blurred pixels, {reads} reads, GPU min {time}",
                self.name
            );
        }
    }
}

struct Page {
    rows: Vec<SharedString>,
    panes: Vec<Pane>,
    renders: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        let panes = self.panes.clone();
        let colours = [0xe8ecff, 0xffdfcc, 0xc3ebdf, 0xffeaae];
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("IBM Plex Sans")
            .text_size(px(14.))
            .text_color(rgb(0x182338))
            .children(self.rows.iter().enumerate().map(|(i, label)| {
                div().flex().flex_none().children((0..3).map(|j| {
                    div()
                        .flex()
                        .items_center()
                        .px(px(16.))
                        .w(px(640.))
                        .h(px(30.))
                        .bg(rgb(colours[(i + j) % colours.len()]))
                        .child(label.clone())
                }))
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        for [x, y, w, h, strength] in panes {
                            let bounds = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
                            window.paint_blurred_backdrop(bounds, px(0.), px(strength));
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}

fn snapshot(window: &Window) -> String {
    let scene = window.rendered_scene();
    format!(
        "{:?} {:?} {:?} {:?}",
        scene.quads, scene.monochrome_sprites, scene.subpixel_sprites, scene.backdrops
    )
}

#[gpui::bench(inputs = scenes(), input_name = "frame", group = "Blur")]
fn blur(input: &Input, cx: &mut BenchAppContext) {
    cx.update(|app| app.set_text_rendering_mode(TextRenderingMode::Grayscale));
    let mut window = cx.add_empty_window();
    window.simulate_resize(size(px(1920.), px(1080.)));
    let page = window.update(|window, cx| {
        window.replace_root(cx, |_, _| Page {
            rows: (1..=36)
                .map(|i| {
                    format!("Route {i:02}   Central Station to Riverside   Every 15 minutes").into()
                })
                .collect(),
            panes: input.panes.clone(),
            renders: 0,
        })
    });
    cx.run_until_idle();
    window.update(|window, _| window.refresh());
    cx.run_until_idle();
    let before = window.update(|window, cx| {
        assert_eq!(window.scale_factor(), 2.);
        let scene = window.rendered_scene();
        assert_eq!(scene.quads.len(), 36 * 3);
        assert!(scene.monochrome_sprites.len() > 100, "missing text");
        assert_eq!(scene.backdrops.len(), input.panes.len());
        page.read(cx).renders
    });

    let mut steps = 0;
    cx.bench_renderer(page.clone(), |_, window, cx| {
        steps += 1;
        window.refresh();
        cx.notify();
    });
    assert!(steps > 0);
    input.record(steps);
    let drawn = window.update(|window, cx| {
        assert_eq!(page.read(cx).renders - before, steps);
        snapshot(window)
    });
    window.update(|window, _| window.refresh());
    cx.run_until_idle();
    assert!(
        drawn == window.update(|window, _| snapshot(window)),
        "{input}: incomplete redraw"
    );
}

fn run(criterion: &mut criterion::Criterion<gpui::BenchMeasurement>) {
    env_logger::init();
    blur(criterion);
}

gpui::bench_group! {
    name = benches;
    config = criterion::Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(2))
        .without_plots();
    targets = run
}
