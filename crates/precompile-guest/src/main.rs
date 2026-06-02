use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let guest_wasm = args
        .next()
        .map(PathBuf::from)
        .ok_or("missing input guest wasm path")?;
    let output = args
        .next()
        .map(PathBuf::from)
        .ok_or("missing output precompiled module path")?;

    if args.next().is_some() {
        return Err("usage: precompile-guest <guest.wasm> <guest.cwasm>".into());
    }

    let guest = fs::read(&guest_wasm)?;
    let precompiled = precompile_guest::precompile_pulley_bytes(&guest)?;

    fs::write(&output, precompiled)?;
    println!(
        "precompiled {} for Pulley into {}",
        guest_wasm.display(),
        output.display()
    );

    Ok(())
}
