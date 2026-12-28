cfg_select! {
    target_os = "windows" => {
        mod windows;
        gpui::bench_main!(windows::benches);
    }
    _ => {
        fn main() {}
    }
}
