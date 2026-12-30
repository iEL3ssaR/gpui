use super::*;
use crate::{compile, prepare};
use std::sync::Barrier;
use windows::Win32::Graphics::Direct3D::Fxc::D3DDisassemble;

// Keep observations independent of cache entries, even if a bug discards one.
// Each test uses distinct source text so cargo test can run them in parallel.
#[derive(Default)]
struct Observations {
    checks: Vec<thread::ThreadId>,
    compiles: Vec<thread::ThreadId>,
    gate: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
}

static OBSERVED: LazyLock<Mutex<HashMap<String, Observations>>> = LazyLock::new(Mutex::default);

pub(super) fn before_check(source: &str) {
    let gate = {
        let mut map = OBSERVED.lock().unwrap();
        let observed = map.entry(source.into()).or_default();
        observed.checks.push(thread::current().id());
        observed.gate.take()
    };
    if let Some((entered, release)) = gate {
        let _ = entered.send(());
        let _ = release.recv();
    }
}

pub(super) fn before_compile(source: &str) {
    OBSERVED
        .lock()
        .unwrap()
        .get_mut(source)
        .unwrap()
        .compiles
        .push(thread::current().id());
}

fn observations(source: &str) -> Observations {
    OBSERVED.lock().unwrap().remove(source).unwrap()
}

fn ready(status: Status) -> Arc<[u8]> {
    match status {
        Status::Ready(bytes) => bytes,
        other => panic!("expected compiled shader, got {other:?}"),
    }
}

#[test]
fn prepare_is_busy_until_worker_finishes() {
    let source = "fn glass(p: Pixel) -> vec4f { return sharp(p.position); }";
    let (entered, started) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    OBSERVED
        .lock()
        .unwrap()
        .entry(source.into())
        .or_default()
        .gate = Some((entered, gate));
    assert_eq!(prepare("pane", source), Status::Busy);
    started.recv().unwrap();
    for _ in 0..10 {
        assert_eq!(prepare("pane", source), Status::Busy);
    }
    release.send(()).unwrap();
    let bytes = ready(compile("pane", source));
    for _ in 0..10 {
        assert!(Arc::ptr_eq(&bytes, &ready(prepare("other", source))));
    }
    let observed = observations(source);
    assert_eq!(observed.checks.len(), 1);
    assert_ne!(observed.checks[0], thread::current().id());
    assert_eq!(observed.compiles, observed.checks);
}

#[test]
fn concurrent_callers_share_one_compile() {
    let source = "fn glass(p: Pixel) -> vec4f { return blurred(p.position); }";
    let start = Barrier::new(9);
    thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    ready(compile("pane", source))
                })
            })
            .collect();
        start.wait();
        let first = ready(compile("alias", source));
        for handle in handles {
            assert!(Arc::ptr_eq(&first, &handle.join().unwrap()));
        }
    });
    let observed = observations(source);
    assert_eq!(observed.checks.len(), 1);
    assert_eq!(observed.compiles.len(), 1);
}

#[test]
fn failures_are_cached_by_source() {
    let broken = "fn glass(p: Pixel) -> vec4f { return vec4f(0.0) }";
    let expected = |name| Status::Failed(check(name, broken).unwrap_err());
    assert_eq!(compile("one", broken), expected("one"));
    assert_eq!(prepare("one", broken), expected("one"));
    assert_eq!(compile("two", broken), expected("two"));
    assert_eq!(prepare("two", broken), expected("two"));
    assert_eq!(observations(broken).checks.len(), 1);
}

#[test]
fn bytecode_uses_the_renderer_layout() {
    let source = "fn glass(p: Pixel) -> vec4f {
        return mix(sharp(p.position), blurred(p.position), value(63u));
    }";
    let bytes = ready(compile("layout", source));
    // SAFETY: bytes owns the full shader for the call. No comment string is supplied.
    let disassembly =
        unsafe { D3DDisassemble(bytes.as_ptr().cast(), bytes.len(), 0, PCSTR::null()) }.unwrap();
    let text = std::str::from_utf8(blob_bytes(&disassembly).unwrap()).unwrap();
    let declarations: Vec<_> = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("dcl_"))
        .collect();
    assert!(text.lines().any(|line| line.trim() == "ps_5_0"));
    let textures: Vec<_> = declarations
        .iter()
        .filter(|line| line.starts_with("dcl_resource"))
        .collect();
    assert_eq!(textures.len(), 2, "{declarations:?}");
    for register in ["t4", "t5"] {
        assert!(
            textures.iter().any(|line| line.ends_with(register)),
            "{declarations:?}"
        );
    }
    assert!(
        declarations
            .iter()
            .any(|line| line.starts_with("dcl_constantbuffer CB2[19],")),
        "{declarations:?}"
    );
    assert!(
        !declarations
            .iter()
            .any(|line| line.starts_with("dcl_sampler"))
    );
}
