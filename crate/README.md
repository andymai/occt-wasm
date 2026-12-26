# occt-wasm

[![Crates.io](https://img.shields.io/crates/v/occt-wasm.svg)](https://crates.io/crates/occt-wasm)
[![Docs.rs](https://docs.rs/occt-wasm/badge.svg)](https://docs.rs/occt-wasm)
[![CI](https://github.com/andymai/occt-wasm/actions/workflows/ci.yml/badge.svg)](https://github.com/andymai/occt-wasm/actions/workflows/ci.yml)

[OpenCascade](https://github.com/Open-Cascade-SAS/OCCT) V8 CAD kernel as a Rust crate — backed by a pre-built, brotli-compressed WebAssembly module loaded via [wasmtime](https://wasmtime.dev/).

No C++ toolchain, no CMake, no system OCCT. Just `cargo add occt-wasm`.

```toml
[dependencies]
occt-wasm = "7"
```

## Why

OCCT is a 2.5 MLoC C++ library. Building it from source takes ~10 minutes and a working Emscripten or system toolchain. This crate ships the WASM artifact in the package itself (~4.7 MB compressed → ~21 MB on first load), so you get a fully functional CAD kernel from `cargo build`.

Use this crate when you want OCCT inside a Rust server, CLI, or build script — without taking on the OCCT build pipeline. For the browser, use the [`occt-wasm` npm package](https://www.npmjs.com/package/occt-wasm) instead; it wraps the same WASM via Embind.

## Quick Start

```rust,no_run
use occt_wasm::OcctKernel;

let mut kernel = OcctKernel::new()?;

// Primitives
let box_shape = kernel.make_box(10.0, 20.0, 30.0)?;
let sphere = kernel.make_sphere(8.0)?;

// Booleans
let fused = kernel.fuse(box_shape, sphere)?;

// Query
let volume = kernel.get_volume(fused)?;
let bbox = kernel.get_bounding_box(fused, true)?;

// Tessellation (for rendering)
let mesh = kernel.tessellate(fused, 0.1, 0.5)?;
println!("{} triangles", mesh.indices.len() / 3);

// STEP I/O
let step = kernel.export_step(fused)?;
let reimported = kernel.import_step(&step)?;
# Ok::<(), occt_wasm::OcctError>(())
```

Every shape lives in an arena inside the WASM sandbox and is referenced by an opaque [`ShapeHandle`](https://docs.rs/occt-wasm/latest/occt_wasm/struct.ShapeHandle.html). Drop the `OcctKernel` and the arena (and all its memory) goes away.

## What's Covered

The crate exposes the full OCCT facade — 170+ methods generated from the same declarative spec as the C++/TypeScript bindings:

| Category | Examples |
|----------|----------|
| **Primitives** | `make_box`, `make_cylinder`, `make_sphere`, `make_cone`, `make_torus`, `make_rectangle` |
| **Booleans** | `fuse`, `cut`, `common`, `intersect`, `boolean_pipeline` + `*_with_history` variants |
| **Modeling** | `extrude`, `revolve`, `fillet`, `chamfer`, `shell`, `offset`, `draft`, `thicken` |
| **Sweeps** | `pipe`, `loft`, `sweep`, `draft_prism` |
| **Construction** | `make_vertex/edge/wire/face/solid`, `sew`, `make_compound`, B-spline surface fitting |
| **Transforms** | `translate`, `rotate`, `scale`, `mirror`, batch transforms |
| **Topology** | `get_shape_type`, `get_sub_shapes`, `sub_shapes_indexed`, `ancestors_indexed`, `outer_wire`, `shared_edges`, `distance_between` |
| **Tessellation** | `tessellate` (triangles), `mesh_shape` (with face groups), `mesh_batch` |
| **I/O** | STEP (import/export), STL (import/export), glTF export |
| **Query** | volume, surface area, length, center of mass, curvature |
| **Surfaces** | Exact parameters (`surface_data`), type, normal, B-spline construction |
| **Curves** | Exact parameters (`curve_data`), NURBS data extraction, point/tangent evaluation, interpolation |
| **Projection** | Hidden line removal (HLR) |
| **Healing** | `fix_shape`, `unify_same_domain`, wire/face/solid repair |
| **Evolution** | Per-face and per-edge history tracking across modifications and sweeps |
| **XCAF** | Assembly documents with colors, names, component hierarchies |

See the [API docs](https://docs.rs/occt-wasm) for the complete list.

## Performance

`OcctKernel::new()` decompresses ~4.7 MB of brotli and compiles the ~22 MB module, which takes a few seconds. Calls after that run at wasmtime speed: typically within ~2x of native OCCT for compute-heavy operations, and dominated by the wasmtime boundary crossing for tiny operations.

## Reusing a compiled module

Compile once with `OcctKernel::compile`, then create kernels from the module with `OcctKernel::from_module`, which takes about a millisecond. Each kernel gets its own memory.

To skip compiling in later processes, serialize the module and deserialize it on an engine built from the same `OcctKernel::engine_config()`:

```rust,no_run
use occt_wasm::OcctKernel;
use occt_wasm::wasmtime::{Engine, Module};

let engine = Engine::new(&OcctKernel::engine_config())?;
std::fs::write("occt.cwasm", OcctKernel::compile(&engine)?.serialize()?)?;

// Later, in another process. wasmtime trusts these bytes as compiled code,
// so only load a file your own program wrote.
let module = unsafe { Module::deserialize_file(&engine, "occt.cwasm")? };
let mut kernel = OcctKernel::from_module(&module)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The crate re-exports `wasmtime`, so the engine and module come from the version the kernel links against.

## Memory limits

`OcctKernel::from_module_with_limiter` takes any `wasmtime::ResourceLimiter`. A refused memory growth stops the call that needed it with `OcctError::MemoryLimit`:

```rust,no_run
use occt_wasm::{OcctError, OcctKernel};
use occt_wasm::wasmtime::{Engine, StoreLimitsBuilder};

let engine = Engine::new(&OcctKernel::engine_config())?;
let module = OcctKernel::compile(&engine)?;
let limits = StoreLimitsBuilder::new().memory_size(512 << 20).build();
let mut kernel = OcctKernel::from_module_with_limiter(&module, limits)?;

match kernel.import_step(&std::fs::read_to_string("part.step")?) {
    Ok(shape) => { /* ... */ }
    Err(OcctError::MemoryLimit { requested, .. }) => {
        eprintln!("part.step needs more than 512 MiB ({requested} bytes requested)");
    }
    Err(e) => return Err(e.into()),
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

The module starts with 128 MiB of linear memory, so a smaller cap fails instantiation. After a `MemoryLimit`, `Interrupted` or `Runtime` error the kernel's state is undefined: drop it and create a new one from the same module.

## Time limits

Turn on wasmtime's epoch interruption, move the epoch from a timer thread, and set a deadline before each call that you want to limit. A call that passes the deadline stops with `OcctError::Interrupted`:

```rust,no_run
use std::time::Duration;

use occt_wasm::{OcctError, OcctKernel};
use occt_wasm::wasmtime::Engine;

let mut config = OcctKernel::engine_config();
config.epoch_interruption(true);
let engine = Engine::new(&config)?;
let ticker = engine.clone();
std::thread::spawn(move || loop {
    std::thread::sleep(Duration::from_millis(100));
    ticker.increment_epoch();
});

let mut kernel = OcctKernel::from_module(&OcctKernel::compile(&engine)?)?;
let step = std::fs::read_to_string("part.step")?;
kernel.set_epoch_deadline(50);
match kernel.import_step(&step) {
    Ok(shape) => { /* ... */ }
    Err(OcctError::Interrupted) => eprintln!("part.step took more than 5 seconds"),
    Err(e) => return Err(e.into()),
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

A new kernel has no deadline. A deadline stays until the next `set_epoch_deadline`, and `u64::MAX` removes it. It stops only WebAssembly code. The Rust code that copies a result, such as a large mesh, does not stop, so a call can end later than its deadline.

## Errors

All operations return `OcctResult<T>` (`Result<T, OcctError>`). The error enum carries the failing operation name and the OCCT error message:

```rust,no_run
# use occt_wasm::{OcctKernel, OcctError};
# let mut kernel = OcctKernel::new()?;
# let a = kernel.make_box(1.0, 1.0, 1.0)?;
# let b = kernel.make_box(1.0, 1.0, 1.0)?;
match kernel.fuse(a, b) {
    Ok(result) => { /* ... */ }
    Err(OcctError::Operation { operation, message }) => {
        eprintln!("OCCT op {operation} failed: {message}");
    }
    Err(OcctError::MemoryLimit { requested, .. }) => {
        eprintln!("memory limit hit asking for {requested} bytes");
    }
    Err(e) => eprintln!("{e}"),
}
# Ok::<(), OcctError>(())
```

## Browser?

This crate uses `wasmtime`, so it runs on native targets — Linux, macOS, Windows, BSDs, anything wasmtime supports. For browsers, use the [`occt-wasm` npm package](https://www.npmjs.com/package/occt-wasm), which loads the same `.wasm` file via Emscripten's JS glue and Embind.

For higher-level CAD in TypeScript, see [brepjs](https://github.com/andymai/brepjs), which builds on the npm package.

## License

- **Crate / wrapper code**: MIT OR Apache-2.0
- **Embedded WASM binary** (the OCCT build): LGPL-2.1-only WITH OCCT-exception-1.0, inherited from [OCCT](https://dev.opencascade.org/resources/download). It uses facilities of the Open CASCADE Technology software.

The crate carries the license texts (`LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE_LGPL_21.txt`, `OCCT_LGPL_EXCEPTION.txt`, `LICENSE_RAPIDJSON.txt`). Its `SOURCE.txt` names the release tag and the OCCT commit that built the WASM.

The LGPL requires that end users can replace the LGPL component. Because this crate ships a pre-built WASM, replacement is possible by forking and rebuilding from the [`occt-wasm` repo](https://github.com/andymai/occt-wasm). If you ship a closed-source product, read the [GNU licenses FAQ](https://www.gnu.org/licenses/gpl-faq.html), which covers the LGPL.
