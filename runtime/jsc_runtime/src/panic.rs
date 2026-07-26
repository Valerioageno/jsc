use crate::process;
use core::panic::PanicInfo;

#[panic_handler]
pub fn panic(_info: &PanicInfo) -> ! {
    process::exit(1)
}

#[unsafe(no_mangle)]
extern "C" fn rust_eh_personality() {}
