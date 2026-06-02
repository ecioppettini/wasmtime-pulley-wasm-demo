use wasmtime::{Config, Engine};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(start))]
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
}

pub fn precompile_pulley_bytes(guest_wasm: &[u8]) -> wasmtime::Result<Vec<u8>> {
    install_noop_timing_profiler();

    let config = pulley32_config()?;
    let engine = Engine::new(&config)?;
    engine.precompile_module(guest_wasm)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn precompile_pulley(guest_wasm: &[u8]) -> Result<Vec<u8>, String> {
    precompile_pulley_bytes(guest_wasm).map_err(|err| err.to_string())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn precompile_pulley_from_wat(wat_source: &str) -> Result<Vec<u8>, String> {
    let guest_wasm = wat::parse_str(wat_source).map_err(|err| err.to_string())?;
    precompile_pulley(&guest_wasm)
}

fn pulley32_config() -> wasmtime::Result<Config> {
    let mut config = Config::new();
    config.target("pulley32")?;
    config.signals_based_traps(false);
    config.memory_guard_size(0);
    config.memory_reservation(0);
    config.memory_reservation_for_growth(1 << 20);
    config.memory_init_cow(false);
    config.guest_debug(true);

    Ok(config)
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(not(target_arch = "wasm32"))]
fn install_noop_timing_profiler() {}
