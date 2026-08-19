use jsc_gc::js_value::JSValue;

use core::fmt::Write;

pub trait Output {
    fn write_bytes(&mut self, bytes: &[u8]);
    fn write_str(&mut self, s: &str) {
        self.write_bytes(s.as_bytes());
    }
}

struct LibcSink;

impl Output for LibcSink {
    fn write_bytes(&mut self, bytes: &[u8]) {
        unsafe {
            // prints raw bytes, no allocation
            let _ = jsc_os::io::stdout::write(core::str::from_utf8_unchecked(bytes));
        }
    }
}

/// Adapts an `Output` sink to `core::fmt::Write` so `f64`'s `Display` impl
/// (available in `core`, no allocation required) can be used directly.
struct FmtAdapter<'a, O: Output>(&'a mut O);

impl<'a, O: Output> core::fmt::Write for FmtAdapter<'a, O> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.write_str(s);
        Ok(())
    }
}

unsafe fn write_object<O: Output>(out: &mut O, js: JSValue) {
    unsafe {
        let obj_ptr = js.as_ptr();
        if obj_ptr.is_null() {
            out.write_str("{}");
            return;
        }

        let cap_ptr = (obj_ptr as *const u8).add(
            jsc_gc::gc::GC_HEADER_SIZE + jsc_gc::gc::OBJ_PROTO_SIZE + jsc_gc::gc::OBJ_FN_PTR_SIZE,
        ) as *const u32;
        let len_ptr = cap_ptr.add(1);
        let len = *len_ptr as usize;
        let slots = len_ptr.add(1) as *const usize; // [key_ptr, val_bits] pairs

        out.write_str("{ ");
        for i in 0..len {
            let key_ptr = *slots.add(i * 2) as *const core::ffi::c_char;
            let val_bits = *slots.add(i * 2 + 1) as u64;

            if key_ptr.is_null() {
                out.write_str("<null-key>");
            } else {
                let key_bytes = core::ffi::CStr::from_ptr(key_ptr).to_bytes();
                out.write_bytes(key_bytes); // raw bytes, no allocation
            }

            out.write_str(": ");

            let val = JSValue::from(f64::from_bits(val_bits));
            write_js_value(out, val);

            if i + 1 < len {
                out.write_str(", ");
            }
        }

        out.write_str(" }");
    }
}

fn write_js_value<O: Output>(out: &mut O, v: JSValue) {
    if v.is_null() {
        out.write_str("null");
    } else if v.is_undefined() {
        out.write_str("undefined");
    } else if v.is_boolean() {
        out.write_str(if v.as_boolean() { "true" } else { "false" });
    } else if v.is_number() {
        let _ = write!(FmtAdapter(out), "{}", v.as_number());
    } else if v.is_ptr() {
        unsafe { write_object(out, v) };
    } else {
        out.write_str("<unknown>");
    }
}
#[unsafe(no_mangle)]

pub extern "C" fn console_log(value: f64) {
    use jsc_os::io::write::{LIBC_STDOUT, LibCWriter};

    let js_value = JSValue::from(value);
    let mut out = LibCWriter::new(LIBC_STDOUT);

    if js_value.is_number() {
        let _ = out.write_fmt(format_args!("{}", js_value.as_number()));
        let _ = out.write_nl();
    } else if js_value.is_ptr() {
        unsafe {
            let mut sink = LibcSink;
            write_object(&mut sink, js_value); // <- no return value
            let _ = jsc_os::io::stdout::write(jsc_os::io::write::LIBC_NEWLINE);
        }
    } else if js_value.is_undefined() {
        let _ = jsc_os::io::stdout::write("undefined");
        let _ = out.write_nl();
    } else if js_value.is_null() {
        let _ = jsc_os::io::stdout::write("null");
        let _ = out.write_nl();
    } else if js_value.is_boolean() {
        let _ = out.write_fmt(format_args!("{}", js_value.as_boolean()));
        let _ = out.write_nl();
    }
}
