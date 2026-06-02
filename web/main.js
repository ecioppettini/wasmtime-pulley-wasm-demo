import initRunner, { compile_and_run_pulley_demo } from "./pkg/browser_host.js";
import { set_wasmtime_wasm } from "./env.js";

const form = document.querySelector("#runner");
const wasmSource = document.querySelector("#wasm-source");
const output = document.querySelector("#output");
const artifactSize = document.querySelector("#artifact-size");
let runnerWasm;

const defaultWat = `(module
  (func $fib (param $n i32) (result i32)
    local.get $n
    i32.const 2
    i32.lt_s
    if (result i32)
      local.get $n
    else
      local.get $n
      i32.const 1
      i32.sub
      call $fib
      local.get $n
      i32.const 2
      i32.sub
      call $fib
      i32.add
    end)

  (func $mix (param $seed i32) (result i32)
    (local $i i32)
    (local $x i32)
    local.get $seed
    local.set $x
    loop $again
      local.get $x
      i32.const 5
      i32.rotl
      i32.const 0x9e3779b9
      local.get $i
      i32.add
      i32.xor
      i32.const 1664525
      i32.mul
      i32.const 1013904223
      i32.add
      local.set $x
      local.get $i
      i32.const 1
      i32.add
      local.tee $i
      i32.const 32
      i32.lt_s
      br_if $again
    end
    local.get $x)

  (func (export "main") (result i32)
    i32.const 6
    call $fib
    call $mix))`;

async function boot() {
  output.textContent = "Loading Wasmtime module...";
  artifactSize.textContent = "Loading";
  wasmSource.value = defaultWat;
  runnerWasm = await initRunner();
  set_wasmtime_wasm(runnerWasm);
  artifactSize.textContent = "Ready";
  output.textContent = "Press Compile and trace.";
}

function run() {
  output.textContent = "Compiling inner wasm to Pulley bytecode...";
  artifactSize.textContent = "Compiling";

  output.textContent = compile_and_run_pulley_demo(wasmSource.value);
  artifactSize.textContent = "Complete";
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  try {
    run();
  } catch (err) {
    output.textContent = err instanceof Error ? err.stack : String(err);
  }
});

boot().catch((err) => {
  output.textContent = err instanceof Error ? err.stack : String(err);
});
