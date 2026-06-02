# Wasmtime Pulley in the Browser

This is a minimal "wasm in wasm" demo: a Wasmtime-based compiler and a
Wasmtime-based runtime, each itself compiled to WebAssembly, cooperating in the
browser to compile and execute a guest module.

1. `crates/sample-guest` builds a small `wasm32-unknown-unknown` module with an
   exported `main() -> i32`. It is the baked-in sample guest used by the native
   build path.
2. `crates/precompile-guest` is the **compiler**. It runs both as a native CLI
   helper and as a browser WebAssembly module (via `wasm-bindgen`). It parses
   WAT, then precompiles the guest wasm with Wasmtime configured for
   `Config::target("pulley32")` and Cranelift, emitting a serialized Pulley
   artifact.
3. `crates/browser-host` is the **runner**. It is a second browser WebAssembly
   module (via `wasm-bindgen`) that deserializes the precompiled Pulley artifact
   and executes its `main` through the Pulley interpreter with single-step debug
   tracing enabled.
4. The web page wires the two together: you edit WAT, the compiler module turns
   it into Pulley bytecode, and the runner module executes and traces that
   bytecode — all client-side, no server compilation.

Pulley is Wasmtime's portable interpreter. In this browser demo the Pulley
target is `pulley32` because `wasm32-unknown-unknown` is a 32-bit little-endian
host. Cranelift lives only in the compiler module; the runner module contains
the Wasmtime runtime plus the Pulley interpreter, not the JIT compiler.

Because Wasmtime normally expects an OS underneath it, both wasm modules rely on
`web/env.js`, which supplies stub host functions (`wasmtime_tls_get/set`,
`wasmtime_page_size`, `wasmtime_mmap_*`, `wasmtime_mprotect`,
`wasmtime_memory_image_*`) backed by the malloc-based runtime path rather than
real mmap/signals. The `pulley32` config correspondingly disables signal-based
traps, memory guards, and copy-on-write.

## Project layout

```
crates/
  sample-guest/      no_std wasm32 guest exporting main() -> i32
  precompile-guest/  compiler: native CLI (src/main.rs) + wasm-bindgen lib (src/lib.rs)
  browser-host/      runner: wasm-bindgen module that deserializes + traces Pulley bytecode
web/
  index.html         WAT editor + trace output
  main.js            loads both wasm modules, drives compile -> run
  env.js             Wasmtime host-function stubs for the wasm32 runtime path
  styles.css
scripts/
  build.sh           builds everything into web/
  serve.sh           static file server on :8080
```

## Prerequisites

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

The workspace uses Rust edition 2024.

## Build

```sh
./scripts/build.sh
```

The script:

- Builds `sample-guest` for `wasm32-unknown-unknown` and copies it to
  `web/sample_guest.wasm`.
- Runs the native `precompile-guest` helper to precompile that guest into
  `web/sample_guest.cwasm` (the native precompile path).
- Builds `precompile-guest` for the browser into `web/precompile-pkg/` (and
  patches its generated JS to import the host stubs from `../env.js`).
- Builds `browser-host` for the browser into `web/pkg/`.

The native CLI helper can also be invoked directly:

```sh
cargo run -p precompile-guest --release -- <guest.wasm> <guest.cwasm>
```

## Run

```sh
./scripts/serve.sh
```

Open <http://localhost:8080>. The page loads with a sample WAT module (a
recursive `fib` plus a `mix` hashing loop). Press **Compile and trace** to:

1. Compile the WAT to Pulley bytecode in the compiler module (the artifact size
   is reported in the UI).
2. Run it in the runner module.

The trace panel shows `main() = <result>` followed by up to 80 single-step
debug events, each listing the stack frames (up to depth 4) with their function
index and program counter, plus a few locals and stack values.

## Limitations and Wasmtime notes

This repo is mainly a proof-of-concept for running Wasmtime/Pulley in browser
Wasm, not a polished embedding model. It currently depends on a Wasmtime fork
and a few workarounds that are useful context for anyone who wants to make this
easier upstream.

### Why compilation and running are split

Wasmtime has two distinct jobs here:

- Compile guest wasm to Pulley bytecode (`Engine::precompile_module` with
  `Config::target("pulley32")`).
- Run already-compiled Pulley bytecode through the Pulley interpreter.

Those jobs have very different dependency and platform requirements. The
compiler path pulls in Cranelift and object emission; the runner only needs the
Wasmtime runtime, the Pulley interpreter, and debug support. Keeping them as
separate browser Wasm modules makes the runner smaller and isolates the compiler
workarounds from the execution/tracing path.

The split also mirrors the normal Wasmtime model: `Module::deserialize` consumes
an already-precompiled artifact. The runner module is intentionally not doing
runtime compilation. The web page just performs both steps client-side by
calling one Wasm module and then passing its returned bytes to the other.

### Why Cranelift is still involved

Pulley is an interpreter at runtime, but the serialized Pulley artifact is still
produced by Wasmtime's compiler pipeline. In this demo Cranelift targets
`pulley32`; instead of emitting native machine code, it emits Pulley bytecode.
So the browser precompiler needs Cranelift even though the browser runner does
not contain a JIT.

### Wasmtime fork this depends on

The current setup depends on this fork/branch:

```text
https://github.com/ecioppettini/wasmtime/tree/test-sync-host-debugging
```

The important changes we needed were:

- A synchronous debug handler API, `Store::set_sync_debug_handler`, so debug
  events can be handled without requiring async Wasm entrypoints.
- `debug` no longer forcing Wasmtime's `async` feature. On `wasm32`, the async
  path pulls in fibers, and Wasmtime's fiber implementation does not currently
  support this browser-like target.
- Pulley breakpoint patching can edit non-executable code memory without
  requiring virtual memory. Pulley bytecode is stored in the code image, but it
  is interpreted data, not native RX code.

Before those changes, enabling tracing in the browser hit two different
failures:

- `Store::set_debug_handler` made the store require `*_async` calls and then
  ran into unsupported fiber/platform machinery on wasm32.
- `store.edit_breakpoints()?.single_step(true)` tried to unpublish/republish
  code memory and failed with `this target requires virtual memory to be
  enabled`.

With the sync handler plus the Pulley code-memory change, `single_step(true)`
works in this demo and emits `DebugEvent::Breakpoint` for each Wasm PC.

### Browser platform stubs

Wasmtime normally expects platform services such as TLS, page size, virtual
memory operations, and sometimes signal/trap support. Browser Wasm does not
provide those directly.

This demo supplies the imports from `web/env.js`. For the runner, the config
uses the malloc-backed/no-signal path:

- `signals_based_traps(false)`
- `memory_guard_size(0)`
- `memory_reservation(0)`
- `memory_init_cow(false)`

For the compiler module, we additionally enable Wasmtime's
`custom-virtual-memory` feature on wasm32 so the custom-platform symbols exist
and the crate compiles. The JS stubs are intentionally minimal and are only
enough for this Pulley/browser experiment. They should not be treated as a
complete or safe implementation of Wasmtime's custom platform API.

The generated wasm-bindgen JS imports those symbols from a bare `"env"` module,
so `scripts/build.sh` rewrites that import to `../env.js`. That is another
rough edge in this prototype.

### Cranelift timing on wasm32

When the precompiler runs inside `wasm32-unknown-unknown`, Cranelift's timing
feature calls `std::time::Instant::now()`. On this target, Rust's standard
library panics because time is not implemented.

The precompiler installs a no-op Cranelift timing profiler before compilation:

```rust
cranelift_codegen::timing::set_thread_profiler(Box::new(NoopProfiler));
```

That avoids calling `Instant::now()` while still allowing the current local
Wasmtime dependency graph, where `wasmtime-cranelift` enables Cranelift timing.
A cleaner upstream solution might disable Cranelift timing for wasm32 browser
builds or make the default timing profiler tolerate targets without
`Instant::now()`.

### Debug trace quality

The trace is currently raw single-step output:

- It records up to 80 breakpoint events.
- Each event reports Wasmtime's function index and `ModulePC`.
- It samples a few locals and operand-stack values.

This is useful for proving that Pulley execution can be mapped back to Wasm
program counters, but it is not yet a source-level debugger. The UI does not
currently map `ModulePC` back to WAT source spans or Wasm opcodes. Repeated
values in the trace are expected because the handler prints a snapshot at every
opcode boundary, and locals often remain live across many steps.

### Remaining open problems

- The platform shim is ad hoc. A browser-quality Wasmtime embedding would need a
  clearer wasm32 custom-platform story.
- The compiler module is large because it contains Cranelift and WAT parsing.
- The compiler and runner are manually wired through JS bytes. There is no
  higher-level API for "compile this guest to Pulley and then run it in this
  other Wasmtime instance".
- The trace is PC-oriented rather than source-oriented.
- This is only exercising small core wasm modules. It does not validate
  components, WASI, shared memories, threads, async host functions, or native
  signal-style traps in the browser.
