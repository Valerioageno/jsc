use core::{ffi, ptr};

use super::js_value::{JSValue, TAG_UNDEFINED};
use crate::allocator::JscContext;

const GC_HEADER_SIZE: usize = 8;

static mut GC_CONTEXT: *mut JscContext = ptr::null_mut();

#[unsafe(no_mangle)]
pub extern "C" fn gc_init(_: f64) -> f64 {
    unsafe {
        GC_CONTEXT = JscContext::new(0); // 0 → DEFAULT_CHUNK_SIZE (256 KB)
    }
    f64::from_bits(TAG_UNDEFINED)
}
#[unsafe(export_name = "gc.safepoint_poll")]
#[inline(never)]
pub extern "C" fn gc_safepoint_poll() {}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc(boxed_value: f64) -> f64 {
    let js = JSValue::from(boxed_value);

    if js.is_number() {
        return js.as_number();
    }

    let raw_bits: u64 = js.value();

    let ctx = unsafe { GC_CONTEXT };
    if ctx.is_null() {
        return f64::from_bits(TAG_UNDEFINED);
    }

    let total = GC_HEADER_SIZE + core::mem::size_of::<f64>();
    let raw = unsafe { (*ctx).alloc(total) };
    if raw.is_null() {
        return f64::from_bits(TAG_UNDEFINED);
    }

    unsafe {
        raw.write_bytes(0, GC_HEADER_SIZE);
        (raw.add(GC_HEADER_SIZE) as *mut u64).write(raw_bits);
    }

    f64::from_bits(JSValue::from(raw as *mut ffi::c_void).value())
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_read(boxed_ptr: f64) -> f64 {
    let js = JSValue::from(boxed_ptr);

    if js.is_number() {
        return js.as_number();
    }

    let ptr = js.as_ptr();
    if ptr.is_null() {
        return f64::from_bits(TAG_UNDEFINED);
    }

    let value = unsafe { ((ptr as *mut u8).add(GC_HEADER_SIZE) as *const u64).read() };

    f64::from_bits(value)
}
