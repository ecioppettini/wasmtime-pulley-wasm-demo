#![no_std]

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    checksum(fib(6))
}

fn fib(n: i32) -> i32 {
    match n {
        i32::MIN..=0 => 0,
        1 => 1,
        _ => {
            let mut prev = 0;
            let mut curr = 1;
            for _ in 2..=n {
                let next = prev + curr;
                prev = curr;
                curr = next;
            }
            curr
        }
    }
}

fn checksum(seed: i32) -> i32 {
    let mut x = seed as u32;
    for i in 0..256 {
        x = x.rotate_left(5) ^ (0x9e37_79b9u32.wrapping_add(i));
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    }
    x as i32
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
