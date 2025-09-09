#![cfg_attr(not(any(test, feature = "std")), no_std)]
#![cfg_attr(not(any(test, feature = "std")), no_main)]

#[cfg(test)]
extern crate std;

pub mod allocator;
pub mod console;
pub mod gc;
pub mod process;
pub mod sys_calls;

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
