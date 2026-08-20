use jsc_gc::js_value::JSValue;

#[unsafe(no_mangle)]
pub extern "C" fn terminate(value: f64) -> ! {
    let js_value = JSValue::from(value);
    let code = if js_value.is_number() {
        js_value.as_number() as i32
    } else {
        0
    };

    jsc_os::process::exit(code);
}
