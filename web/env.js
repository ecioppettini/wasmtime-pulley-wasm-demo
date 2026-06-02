let tls = 0;

export function wasmtime_tls_get() {
  return tls;
}

export function wasmtime_tls_set(ptr) {
  tls = ptr;
}

export function wasmtime_page_size() {
  return 65536;
}

export function wasmtime_mmap_new() {
  return 1;
}

export function wasmtime_munmap() {
  return 0;
}

export function wasmtime_mprotect() {
  return 0;
}

export function wasmtime_memory_image_new() {
  return 1;
}

export function wasmtime_memory_image_map_at() {
  return 1;
}

export function wasmtime_memory_image_free() {}
