let activeWasm = null;

export function set_wasmtime_wasm(wasm) {
  activeWasm = wasm;
}

function view() {
  if (!activeWasm) {
    throw new Error("Wasmtime env shim has no active wasm module");
  }
  return new DataView(activeWasm.memory.buffer);
}

function bytes() {
  if (!activeWasm) {
    throw new Error("Wasmtime env shim has no active wasm module");
  }
  return new Uint8Array(activeWasm.memory.buffer);
}

export function wasmtime_page_size() {
  return 65536;
}

export function wasmtime_mmap_new(size, _protFlags, ret) {
  if (!activeWasm?.__wbindgen_malloc) {
    return 1;
  }

  const ptr = activeWasm.__wbindgen_malloc(size, 65536);
  bytes().fill(0, ptr, ptr + size);
  view().setUint32(ret, ptr, true);
  return 0;
}

export function wasmtime_munmap(ptr, size) {
  if (activeWasm?.__wbindgen_free) {
    activeWasm.__wbindgen_free(ptr, size, 65536);
  }
  return 0;
}

export function wasmtime_mprotect() {
  return 0;
}

export function wasmtime_memory_image_new(_ptr, _len, ret) {
  view().setUint32(ret, 0, true);
  return 0;
}

export function wasmtime_memory_image_map_at() {
  return 1;
}

export function wasmtime_memory_image_free() {}
