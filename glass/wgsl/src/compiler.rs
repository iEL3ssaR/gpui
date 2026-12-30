use std::{
    collections::HashMap,
    ffi::CString,
    panic::catch_unwind,
    sync::{Arc, LazyLock, Mutex, OnceLock, mpsc},
    thread,
};

use naga::{ResourceBinding, back::hlsl};
use windows::{
    Win32::Graphics::Direct3D::{
        Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile},
        ID3DBlob,
    },
    core::{PCSTR, s},
};

use crate::{Status, check};

#[cfg(test)]
mod tests;

// Cache the diagnostic separately from the caller's name. Only source
// errors carry app line and column numbers.
enum Failure {
    Source(String),
    Compiler(String),
}

type Output = Result<Arc<[u8]>, Failure>;
type Entry = Arc<OnceLock<Output>>;

struct Job {
    source: Arc<str>,
    entry: Entry,
}

static CACHE: LazyLock<Mutex<HashMap<Arc<str>, Entry>>> = LazyLock::new(Mutex::default);
static WORKER: LazyLock<Result<mpsc::Sender<Job>, std::io::Error>> = LazyLock::new(|| {
    let (sender, receiver) = mpsc::channel::<Job>();
    thread::Builder::new()
        .name("glass-wgsl".into())
        // Leave room for naga's recursive descent parser in debug builds.
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            for job in receiver {
                let result = catch_unwind(|| compile_shader(&job.source))
                    .unwrap_or_else(|_| Err(Failure::Compiler("shader compiler panicked".into())));
                let _ = job.entry.set(result);
            }
        })?;
    Ok(sender)
});

fn lookup(source: &str) -> Entry {
    let mut cache = CACHE.lock().unwrap();
    if let Some(entry) = cache.get(source) {
        return entry.clone();
    }
    let source: Arc<str> = source.into();
    let entry = Arc::new(OnceLock::new());
    cache.insert(source.clone(), entry.clone());
    drop(cache);

    let job = Job {
        source,
        entry: entry.clone(),
    };
    let error = match &*WORKER {
        Ok(sender) if sender.send(job).is_ok() => return entry,
        Ok(_) => "shader worker stopped".into(),
        Err(error) => format!("could not start shader worker: {error}"),
    };
    let _ = entry.set(Err(Failure::Compiler(error)));
    entry
}

pub(super) fn request(name: &str, source: &str, wait: bool) -> Status {
    let entry = lookup(source);
    let result = if wait {
        entry.wait()
    } else if let Some(result) = entry.get() {
        result
    } else {
        return Status::Busy;
    };
    match result {
        Ok(bytes) => Status::Ready(bytes.clone()),
        Err(Failure::Source(error)) => Status::Failed(format!("{name}:{error}")),
        Err(Failure::Compiler(error)) => Status::Failed(format!("{name}: {error}")),
    }
}

fn compile_shader(source: &str) -> Output {
    #[cfg(test)]
    tests::before_check(source);
    let (module, info) = check::validate(source).map_err(Failure::Source)?;
    let (text, entry) = translate(&module, &info).map_err(Failure::Compiler)?;
    compile_hlsl(
        &text,
        &entry,
        #[cfg(test)]
        source,
    )
    .map_err(Failure::Compiler)
}

fn translate(
    module: &naga::Module,
    info: &naga::valid::ModuleInfo,
) -> Result<(String, CString), String> {
    // b0/b1 and t0 through t3 belong to GPUI, including the path buffers.
    let options = hlsl::Options {
        shader_model: hlsl::ShaderModel::V5_0,
        fake_missing_bindings: false,
        binding_map: [2, 4, 5]
            .into_iter()
            .map(|binding| {
                (
                    ResourceBinding { group: 0, binding },
                    hlsl::BindTarget {
                        register: binding,
                        ..Default::default()
                    },
                )
            })
            .collect(),
        ..Default::default()
    };
    let mut text = String::new();
    let reflection = hlsl::Writer::new(&mut text, &options, &Default::default())
        .write(module, info, None)
        .map_err(|error| format!("HLSL translation failed: {error}"))?;
    let name = reflection
        .entry_point_names
        .into_iter()
        .next()
        .ok_or("missing fragment entry point")?
        .map_err(|error| format!("HLSL entry point: {error}"))?;
    let entry = CString::new(name).map_err(|_| "invalid fragment entry name")?;
    Ok((text, entry))
}

fn compile_hlsl(
    text: &str,
    entry: &std::ffi::CStr,
    #[cfg(test)] source: &str,
) -> Result<Arc<[u8]>, String> {
    let mut code = None;
    let mut messages = None;
    #[cfg(test)]
    tests::before_compile(source);
    // SAFETY: text and both terminated names live through this synchronous
    // call. Both blob outputs are initialized and owned by the caller.
    let result = unsafe {
        D3DCompile(
            text.as_ptr().cast(),
            text.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr().cast()),
            s!("ps_5_0"),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut messages),
        )
    };
    // A successful compile can return warnings about generated code (X4000).
    if let Err(error) = result {
        let detail = messages
            .as_ref()
            .and_then(blob_bytes)
            .map(|bytes| {
                String::from_utf8_lossy(bytes)
                    .trim_end_matches('\0')
                    .trim()
                    .to_owned()
            })
            .filter(|message| !message.is_empty())
            .unwrap_or_else(|| error.to_string());
        return Err(format!("generated HLSL failed to compile: {detail}"));
    }
    code.as_ref()
        .and_then(blob_bytes)
        .map(Arc::from)
        .ok_or_else(|| "compiler returned no bytecode".into())
}

fn blob_bytes(blob: &ID3DBlob) -> Option<&[u8]> {
    // SAFETY: These compiler-owned blobs are immutable here. The pointer
    // covers GetBufferSize bytes and the slice borrows the live blob.
    unsafe {
        let data = blob.GetBufferPointer();
        let size = blob.GetBufferSize();
        if data.is_null() || size == 0 || size > isize::MAX as usize {
            return None;
        }
        Some(std::slice::from_raw_parts(data.cast(), size))
    }
}
