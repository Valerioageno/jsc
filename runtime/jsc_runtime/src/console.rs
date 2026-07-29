use crate::gc::js_value::JSValue;

#[unsafe(no_mangle)]
pub extern "C" fn console_log(value: f64) {
    let js_value = JSValue::from(value);

    if js_value.is_number() {
        libc_print::libc_println!("{}", js_value.as_number());
    } else if js_value.is_ptr() {
        libc_print::libc_println!("[object Object] @{:p}", js_value.as_ptr());
    } else if js_value.is_undefined() {
        libc_print::libc_println!("undefined");
    } else if js_value.is_null() {
        libc_print::libc_println!("null");
    } else if js_value.is_boolean() {
        libc_print::libc_println!("{}", js_value.as_boolean());
    }
}
