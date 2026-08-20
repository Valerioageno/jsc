use crate::process;
use core::panic::PanicInfo;
use jsc_gc::js_value::JSValue;

#[panic_handler]
pub fn panic(_info: &PanicInfo) -> ! {
    let value = JSValue::from(1.0);

    process::terminate(value.as_number())
}

#[unsafe(no_mangle)]
extern "C" fn rust_eh_personality() {}
