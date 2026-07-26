use crate::gc::js_value::JSValue;

#[unsafe(no_mangle)]
pub extern "C" fn console_log(value: f64) {
    let value = JSValue::from(value);

    libc_print::libc_println!("{}", value.inner());
}
