#![cfg_attr(not(any(test, feature = "std")), no_std)]
#![cfg_attr(not(any(test, feature = "std")), no_main)]

#[cfg(test)]
extern crate std;

extern crate alloc;

pub mod console;
pub mod gc;
pub mod mem;
pub mod process;

/// This is a placeholder for the Rust panic handler.
#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}

#[cfg(not(test))]
pub mod allocator;

#[cfg(not(test))]
pub mod panic;

#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let code = unsafe { main() };
    process::exit(code);
}

#[cfg(not(test))]
unsafe extern "C" {
    unsafe fn main() -> i32;
}
