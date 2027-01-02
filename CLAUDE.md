# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

occt-wasm compiles OpenCascade (OCCT) C++ to WebAssembly and ships it two ways from one C++ facade: an Embind-based npm package (`occt-wasm`, in `ts/`) and a wasmtime-backed Rust crate (`occt-wasm`, in `crate/`) that embeds a standalone WASI build.

## Build & test

Prerequisites: Rust 1.95 (pinned in `rust-toolchain.toml`), emsdk 5.0.3. Building the OCCT static libs from scratch is slow (~1h); CI and the `docker:*` scripts skip it by using the prebuilt `ghcr.io/andymai/occt-wasm-builder` image, which bakes the libs.

```bash
cargo xtask build-occt           # OCCT static libs (slow; only after an OCCT bump)
cargo xtask build [--release]    # OCCT (if missing) + facade → dist/occt-wasm.{js,wasm}; --release adds -O3 + wasm-opt
cargo xtask build-wasi --release # Standalone WASI .wasm → brotli → crate/src/occt-wasm.wasm.br
cargo xtask codegen              # Regenerate the facade from specs (see "Codegen")
cargo xtask test                 # Vitest — requires a prior build (loads dist/occt-wasm.wasm)
cargo xtask clean
```

Tests load the prebuilt WASM from `dist/`, so **run a build before testing**. To iterate faster, drive vitest directly from `ts/`:

```bash
cd ts && npx vitest run ../test/integration.test.ts   # one file
cd ts && npx vitest run -t "fuse"                      # tests whose name matches
cd ts && npx tsgo --noEmit && npx eslint src/          # the lint gate — no WASM needed
```

Benchmarks: `npx vitest run test/bench.test.ts` (from repo root, after a build) writes `benchmarks/last-run.json`; `node scripts/bench-check.js` gates it against `baseline.json` (a regression must clear >15% **and** >1ms in absolute terms **and** have run slower than baseline in raw wall-clock terms). Results are first divided by a runner speed factor (the lower quartile of the per-benchmark result/baseline ratios), since shared CI runners vary 23-42% run to run and vary uniformly across every benchmark at once; only benchmarks that move against that trend trip the gate, also when they are half of the suite. CI takes the baseline from the base branch: it builds that commit, runs both builds in turns for five rounds on one runner, and compares the fastest round of each benchmark (`BENCH_DIST_DIR`, `BENCH_BASELINE_PATH`, `BENCH_RESULTS_PATH`). `baseline.json` lists the benchmarks that must be there, and it is the baseline of local runs and of a PR that changes the `occt` submodule, because the builder image holds the libraries of one OCCT commit only. It encodes the relative cost shape, which also depends on the CPU, so such a PR can still fail by chance. CI uploads all rounds as the `benchmark-results` artifact. To refresh the file, run `node scripts/bench-check.js --update-baseline` after a run.

## Architecture

Layering: **OCCT C++ → C++ facade (`OcctKernel`) → Embind / WASI C-ABI → TS wrapper or Rust crate**.

- `facade/` — everything linked into the module: the C++ facade, plus `facade/js/exception_boundary.js` (a `--pre-js` that wraps every Embind invoker; see "Memory & errors") and `facade/js/symbol_dispose.js` (a `--post-js` that gives every Embind class `Symbol.dispose`). Almost entirely **generated** (`facade/generated/{kernel,bindings,wasi_exports}.cpp`); only `facade/src/kernel.cpp` (the arena, mesh extraction, XCAF helpers) is hand-written.
- `ts/src/` — the npm package. `index.ts` is the `OcctKernel` wrapper; `raw-types.ts` the Embind type surface; `types.ts` shared types + `OcctError`/`wrap`; `worker.ts` an off-main-thread Comlink proxy; `xcaf-document.ts` the XCAF assembly builder (real OCCT XDE for colors/names/glTF); `svg.ts` HLR projection rendering.
- `xtask/` — Rust build orchestration **and** the code generator (`xtask/src/codegen/`).
- `crate/` — the Rust crate; embeds `occt-wasm.wasm.br` and runs it via wasmtime. `crate/src/kernel_generated.rs` is generated.

### Codegen (the central seam)
`xtask/src/codegen/config.rs` holds a declarative `MethodSpec` list — the single source of truth for the facade surface. Most entries are `MethodKind::CustomBody`, storing the full C++ body as a Rust string literal; a few use templated kinds (`SimpleShape`/`BooleanOp`/`FilletLike`). `cargo xtask codegen` emits the four generated files from these specs and runs `config::validate` first.

Three of them are **committed** (force-tracked despite `.gitignore`): `facade/generated/kernel.cpp`, `facade/generated/bindings.cpp` and `crate/src/kernel_generated.rs`. `facade/generated/wasi_exports.cpp` is not tracked. `cargo xtask build-wasi` runs codegen only when that file is missing, so a stale local copy goes into the WASI build unchanged. After any change under `xtask/src/codegen/` or to a spec, run `cargo xtask codegen && cargo fmt --all` and commit the result — the CI lint job fails on drift.

### Two build targets, one facade
- **npm** (`cargo xtask build`): facade + OCCT linked with Embind + JS glue → `dist/occt-wasm.{js,wasm}`.
- **crate** (`cargo xtask build-wasi`): linked with `-sSTANDALONE_WASM=1` (no JS, C-ABI exports from `wasi_exports.cpp`) → brotli → `crate/src/occt-wasm.wasm.br`.

Any facade/codegen change invalidates the committed `wasm.br`. CI's "WASI build + stale-check" rebuilds it and **fails** if the bytes differ, uploading a fresh `occt-wasm.wasm.br-fresh` artifact. Run `scripts/reembed-wasmbr.sh <pr>` to refresh it: it checks out the PR, finds that commit's Build WASI run, downloads and validates the artifact, and commits it (add `--push` to push to the branch). A local rebuild is **not** byte-identical to CI, so re-embedding always takes CI's artifact, never a local `build-wasi`. To do it by hand: `gh run download <id> -n occt-wasm.wasm.br-fresh`, drop it at `crate/src/occt-wasm.wasm.br`, and commit. Bumping the OCCT submodule additionally requires rebuilding + pushing the builder image (CI links against its baked libs). Both build jobs start by comparing the image's baked `src`, `adm` and `CMakeLists.txt` with the submodule, and fail when they differ.

### Memory & errors
Shapes live in a u32-keyed arena (`store`/`get`/`release`/`releaseAll`); IDs are never auto-freed, so the TS wrapper backs them with `Symbol.dispose` + a FinalizationRegistry safety net. Array arguments cross the boundary through `#withU32`/`#withF64`/`#withI32` scope guards (a bulk heap copy above a size threshold). The facade catches OCCT `Standard_Failure` and re-throws `std::runtime_error`. A C++ throw that escapes to JS skips every wasm epilogue, so the shadow stack pointer stays lowered, the exception object is never freed, and Embind never frees the `std::string` arguments' heap copies; caught repeatedly, it overruns the stack into static data (#400). `exception_boundary.js` therefore hooks Embind's `craftInvokerFunction` so every invoker restores the stack pointer on a throw and, on a C++ exception, frees those copies and swaps the `WebAssembly.Exception` for a plain `Error` carrying `what()`, freeing the original. Raw callers (brepjs) are covered too. The npm build links with `-sABORTING_MALLOC=1`, because OCCT does not check its allocations: a malloc that returns 0 after a refused `Memory.grow` lets it loop forever or write through the null pointer. Emscripten's `abort` ends in a wasm trap that no C++ `catch (...)` can catch; the pre-js hooks `abort` and turns an OOM abort inside an invoker into an `out of memory` `WebAssembly.RuntimeError` whose `cause` is the trap, so callers that replace the module after a trap still see one. `OcctError` keeps the error it wraps as its `cause`. The TS `wrap()` in `types.ts` converts any throw to an `OcctError` whose `code` is inferred by `classifyError` from the operation name + message.

That translation has a hard floor: a bad access inside OCCT is a **WASM trap**, not a `Standard_Failure`, so no facade handler sees it. OCCT's own `*_Raise_if` guards do not help either, because Release builds define `-DNo_Exception` and compile them all away, and the signal fallback OCCT relies on natively does not exist here (`OSD::SetSignal(false)`). A null deref OCCT can survive on Linux has to be guarded in the fork instead (#348, `Geom2dAdaptor_Curve`).

## CI shape
- **lint** (no WASM): `cargo fmt --check`, `clippy -D warnings`, `tsgo --noEmit` (TS 7 native compiler; `typescript@6` stays for eslint/typedoc's JS API), `eslint`, plus the codegen drift check. Also `npm run typecheck:tests` (`tsconfig.test.json` covers `test/`, which the `ts/` config excludes) and `npm run typecheck:docs`.
- **build-test**: builds the Embind WASM in the builder container, runs the full vitest suite + the bench gate.
- **build-wasi**: the `wasm.br` stale-check above.
- **licenses**: both packages ship the license texts and `SOURCE.txt`. The `crate/` copies are committed, and the lint job runs `node scripts/package-licenses.mjs --check`. After an OCCT bump, run it with `--write` and commit the result.
- Releases: release-please keeps two components, each with its own release PR. The npm package (path `.`) publishes to npm (OIDC) from `release.yml`. A manual dispatch builds and publishes the tag in its `tag` input. The crate (path `crate`, tag `crate-vX.Y.Z`) bumps `crate/Cargo.toml`, `Cargo.lock`, `html_root_url` and the tag line in `crate/SOURCE.txt`, and `release.yml` then dispatches `publish-crate.yml` (OIDC). A commit counts for the crate when it touches `crate/`, which every facade PR does through its `wasm.br` re-embed. `crate` is in the npm package's `exclude-paths`, so a commit that touches only `crate/` cuts no npm release. Release-please matches an exclude path only as a directory prefix, so the `Cargo.lock` entry has no effect. A crate change that also touches `Cargo.lock`, such as a dependency bump, cuts an npm release too. Leave that npm release PR open until a real npm change joins it. A commit that touches `xtask/` as well still bumps npm, since codegen changes can reach the facade.

## Conventions
- Rust edition 2024, brepkit-level lints (deny `unsafe`/`unwrap`/`panic`). C++ clang-format (LLVM, 4-space, 100 col), but not for `facade/generated`. TS strict, ESM-only, branded `ShapeHandle`.
- A README fence tagged ` ```typescript check ` is compiled against `ts/src` by `scripts/check-doc-snippets.mjs`. A fragment names the context it assumes — ` ```typescript check kernel,a,b ` — and those are declared for it; unknown names fail with a pointer to the `CONTEXT` map. Mark every sample whose API calls should stay correct. Only samples needing third-party types (e.g. the `vite.config.ts` one) stay unmarked.
- Conventional Commits; scopes seen in history: `facade`, `xtask`, `ts`, `crate`, `docker`, `ci`, `docs`, `bench`, `test`.
- RapidJSON headers are isolated in `3rdparty/` (gitignored; fetched by `scripts/fetch-rapidjson.sh`) to avoid Emscripten/glibc conflicts.
