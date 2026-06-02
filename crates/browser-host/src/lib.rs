use wasm_bindgen::prelude::*;
use wasmtime::{
    Config, DebugEvent, Engine, Instance, Module, Store, StoreContextMut, SyncDebugHandler,
};

static WASMTIME_TLS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_tls_get() -> *mut u8 {
    WASMTIME_TLS.load(core::sync::atomic::Ordering::Relaxed) as *mut u8
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_tls_set(ptr: *mut u8) {
    WASMTIME_TLS.store(ptr as usize, core::sync::atomic::Ordering::Relaxed);
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn compile_and_run_pulley_demo(wat_source: &str) -> Result<String, JsValue> {
    compile_and_run(wat_source).map_err(|err| JsValue::from_str(&err))
}

fn compile_and_run(wat_source: &str) -> Result<String, String> {
    install_noop_timing_profiler();

    let guest_wasm = wat::parse_str(wat_source).map_err(|err| err.to_string())?;

    let config = pulley32_config()?;
    let engine = Engine::new(&config).map_err(|err| err.to_string())?;
    let module = Module::new(&engine, &guest_wasm).map_err(|err| err.to_string())?;
    let mut store = Store::new(&engine, TraceState::new(80));
    store.set_sync_debug_handler(TraceDebugHandler);

    let instance = Instance::new(&mut store, &module, &[]).map_err(|err| err.to_string())?;
    store
        .edit_breakpoints()
        .ok_or("guest debugging is not enabled")?
        .single_step(true)
        .map_err(|err| err.to_string())?;

    let main = instance
        .get_typed_func::<(), i32>(&mut store, "main")
        .map_err(|err| err.to_string())?;
    let result = main.call(&mut store, ()).map_err(|err| err.to_string())?;

    let mut output = format!(
        "main() = {result}\nTrace events captured: {}",
        store.data().events.len()
    );
    for event in &store.data().events {
        output.push('\n');
        output.push_str(event);
    }

    Ok(output)
}

#[derive(Clone)]
struct TraceDebugHandler;

struct TraceState {
    events: Vec<String>,
    limit: usize,
}

impl TraceState {
    fn new(limit: usize) -> Self {
        Self {
            events: Vec::new(),
            limit,
        }
    }
}

impl SyncDebugHandler for TraceDebugHandler {
    type Data = TraceState;

    fn handle(&self, mut store: StoreContextMut<'_, Self::Data>, event: DebugEvent<'_>) {
        if store.data().events.len() >= store.data().limit {
            return;
        }

        let step = store.data().events.len();
        let frames = store.debug_exit_frames().take(4).collect::<Vec<_>>();
        let mut lines = vec![format!("step {step}: {event:?}")];

        for (depth, frame) in frames.iter().enumerate() {
            match frame.wasm_function_index_and_pc(&mut store) {
                Ok(Some((func, pc))) => {
                    lines.push(format!("  frame {depth}: func {func:?} pc {pc:?}"))
                }
                Ok(None) => lines.push(format!("  frame {depth}: non-wasm frame")),
                Err(err) => lines.push(format!("  frame {depth}: {err}")),
            }

            let local_count = frame.num_locals(&mut store).unwrap_or(0).min(4);
            let locals = collect_values(
                "local",
                local_count,
                |index, store| frame.local(store, index),
                &mut store,
            );
            if !locals.is_empty() {
                lines.push(format!("    locals: {}", locals.join(", ")));
            }

            let stack_count = frame.num_stacks(&mut store).unwrap_or(0).min(4);
            let stack = collect_values(
                "stack",
                stack_count,
                |index, store| frame.stack(store, index),
                &mut store,
            );
            if !stack.is_empty() {
                lines.push(format!("    stack: {}", stack.join(", ")));
            }
        }

        store.data_mut().events.push(lines.join("\n"));
    }
}

fn collect_values<T>(
    label: &str,
    limit: u32,
    mut get: impl FnMut(u32, &mut StoreContextMut<'_, T>) -> wasmtime::Result<wasmtime::Val>,
    store: &mut StoreContextMut<'_, T>,
) -> Vec<String> {
    let mut values = Vec::new();
    for index in 0..limit {
        if let Ok(value) = get(index, store) {
            values.push(format!("{label}{index}={value:?}"));
        }
    }
    values
}

fn pulley32_config() -> Result<Config, String> {
    let mut config = Config::new();

    // Browser Wasm is a 32-bit little-endian host, so Pulley bytecode must be
    // compiled for the matching Pulley target. Since setting an explicit target
    // bypasses Wasmtime's host-default tunable adjustments, keep the settings
    // compatible with wasm32-unknown-unknown's malloc-backed runtime path.
    config.target("pulley32").map_err(|err| err.to_string())?;
    config.signals_based_traps(false);
    config.memory_guard_size(0);
    config.memory_reservation(0);
    config.memory_reservation_for_growth(1 << 20);
    config.memory_init_cow(false);
    config.guest_debug(true);

    Ok(config)
}

fn install_noop_timing_profiler() {
    use core::any::Any;
    use cranelift_codegen::timing::{Pass, Profiler};

    struct NoopProfiler;

    impl Profiler for NoopProfiler {
        fn start_pass(&self, _pass: Pass) -> Box<dyn Any> {
            Box::new(())
        }
    }

    let _ = cranelift_codegen::timing::set_thread_profiler(Box::new(NoopProfiler));
}
