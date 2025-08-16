#![no_std]
#![no_main]

use core::panic::PanicInfo;

pub mod console;
pub mod gc;

// Expose the real entry point for the linker/OS
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // Call your user code or generated main, e.g.:
    let code = unsafe { main() }; // main() is expected to be linked in from elsewhere
    exit(code);
}

// Declare the external main (from your IR or Rust code)
unsafe extern "C" {
    unsafe fn main() -> i32;
}

#[cfg(target_arch = "x86_64")]
fn exit(code: i32) -> ! {
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") 60,    // syscall number for exit
            in("rdi") code,  // exit code argument in rdi
            options(noreturn)
        );
    }
}
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    exit(1)
}
