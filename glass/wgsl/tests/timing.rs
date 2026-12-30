//! Run each ignored test in a separate release process for a cold cache.
#![cfg(all(windows, feature = "compiler"))]

use glass_wgsl::{Status, compile};
use std::time::Instant;

fn measure(name: &str, source: &str) {
    let start = Instant::now();
    let result = compile(name, source);
    let elapsed = start.elapsed();
    let Status::Ready(bytes) = result else {
        panic!("{result:?}");
    };
    println!("{name}: {elapsed:?}, {} bytes", bytes.len());
}

#[test]
#[ignore = "cold compile measurement"]
fn cold_minimal() {
    measure(
        "minimal",
        "fn glass(p: Pixel) -> vec4f { return vec4f(0.0); }",
    );
}

#[test]
#[ignore = "cold compile measurement"]
fn cold_large() {
    measure("large", include_str!("large.wgsl"));
}
