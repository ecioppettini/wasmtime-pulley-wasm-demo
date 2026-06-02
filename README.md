# Wasmtime Pulley in the Browser

This is a minimal "wasm in wasm" demo: a browser WebAssembly module embeds
Wasmtime, compiles editable WAT to Pulley bytecode, and immediately runs that
bytecode through the Pulley interpreter with single-step tracing enabled.

The whole demo is client-side. There is no server compilation step.

Pulley is Wasmtime's portable interpreter. In this browser demo the Pulley
target is `pulley32` because `wasm32-unknown-unknown` is a 32-bit little-endian
host. Cranelift is still included because Wasmtime uses the compiler pipeline to
produce Pulley bytecode; for `pulley32`, Cranelift emits Pulley bytecode instead
of native machine code.

Because Wasmtime normally expects an OS underneath it, the browser module relies
on `web/env.js`, which supplies Wasmtime custom-platform functions such as
`wasmtime_tls_get/set`, `wasmtime_page_size`, `wasmtime_mmap_*`,
`wasmtime_mprotect`, and `wasmtime_memory_image_*`. The `pulley32` config also
disables signal-based traps, memory guards, and copy-on-write.

## Project Layout

```
crates/
  browser-host/      wasm-bindgen module: compile WAT, run Pulley, trace execution
web/
  index.html         WAT editor + trace output
  main.js            loads browser-host and drives compile -> run
  env.js             Wasmtime host-function shim for the wasm32 runtime path
  styles.css
scripts/
  build.sh           builds browser-host into web/pkg/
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

The script builds `crates/browser-host` for the browser into `web/pkg/` and
patches wasm-bindgen's generated JS to import Wasmtime's custom-platform symbols
from `../env.js`.

## Run

```sh
./scripts/serve.sh
```

Open <http://localhost:8080>. The page loads with a sample WAT module (a
recursive `fib` plus a `mix` hashing loop). Press **Compile and trace** to:

1. Parse the WAT into guest wasm.
2. Compile the guest wasm to Pulley bytecode (Cranelift targeting `pulley32`).
3. Run the guest's exported `main() -> i32`.
4. Print up to 80 single-step debug events.

The trace panel shows `main() = <result>` followed by breakpoint events. Each
event lists the stack frames (up to depth 4) with their function index and
program counter, plus a few locals and stack values.

## Limitations and Wasmtime Notes

This repo is mainly a proof-of-concept for running Wasmtime/Pulley in browser
Wasm, not a polished embedding model. It currently depends on a Wasmtime fork
and a few workarounds that are useful context for anyone who wants to make this
easier upstream.

### Wasmtime Fork This Depends On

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

- `Store::set_debug_handler` made the store require `*_async` calls and then ran
  into unsupported fiber/platform machinery on wasm32.
- `store.edit_breakpoints()?.single_step(true)` tried to unpublish/republish
  code memory and failed with `this target requires virtual memory to be
  enabled`.

With the sync handler plus the Pulley code-memory change, `single_step(true)`
works in this demo and emits `DebugEvent::Breakpoint` for each Wasm PC.

### Browser Platform Shim

Wasmtime normally expects platform services such as TLS, page size, virtual
memory operations, and sometimes signal/trap support. Browser Wasm does not
provide those directly.

This demo supplies the imports from `web/env.js`. The Wasmtime config uses the
malloc-backed/no-signal path:

- `signals_based_traps(false)`
- `memory_guard_size(0)`
- `memory_reservation(0)`
- `memory_init_cow(false)`

The browser build also enables Wasmtime's `custom-virtual-memory` feature so the
custom-platform symbols exist. The JS shim is intentionally minimal and is only
enough for this Pulley/browser experiment. It should not be treated as a
complete or safe implementation of Wasmtime's custom platform API.

The generated wasm-bindgen JS imports those symbols from a bare `"env"` module,
so `scripts/build.sh` rewrites that import to `../env.js`. That is a rough edge
in this prototype.

### Cranelift Timing on wasm32

When compilation runs inside `wasm32-unknown-unknown`, Cranelift's timing
feature calls `std::time::Instant::now()`. On this target, Rust's standard
library panics because time is not implemented.

The browser host installs a no-op Cranelift timing profiler before compilation:

```rust
cranelift_codegen::timing::set_thread_profiler(Box::new(NoopProfiler));
```

That avoids calling `Instant::now()` while still allowing the current Wasmtime
dependency graph, where `wasmtime-cranelift` enables Cranelift timing. A cleaner
upstream solution might disable Cranelift timing for wasm32 browser builds or
make the default timing profiler tolerate targets without `Instant::now()`.

### Debug Trace Quality

The trace is currently raw single-step output:

- It records up to 80 breakpoint events.
- Each event reports Wasmtime's function index and `ModulePC`.
- It samples a few locals and operand-stack values.

This is useful for proving that Pulley execution can be mapped back to Wasm
program counters, but it is not yet a source-level debugger. The UI does not
currently map `ModulePC` back to WAT source spans or Wasm opcodes. Repeated
values in the trace are expected because the handler prints a snapshot at every
opcode boundary, and locals often remain live across many steps.

### Remaining Open Problems

- The platform shim is ad hoc. A browser-quality Wasmtime embedding would need a
  clearer wasm32 custom-platform story.
- The browser module is large because it contains Cranelift and WAT parsing.
- The trace is PC-oriented rather than source-oriented.
- This is only exercising small core wasm modules. It does not validate
  components, WASI, shared memories, threads, async host functions, or native
  signal-style traps in the browser.
