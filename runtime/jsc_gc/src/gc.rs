use core::ffi;
use core::mem::MaybeUninit;
use core::ptr::addr_of_mut;

use super::js_value::{JSValue, TAG_UNDEFINED};
use jsc_allocator::free_list::FreeList;

pub const GC_HEADER_SIZE: usize = 8;
const OBJ_META_SIZE: usize = 8;
const OBJ_INITIAL_CAPACITY: u32 = 8;

static mut ALLOCATOR: MaybeUninit<FreeList> = MaybeUninit::uninit();

#[unsafe(no_mangle)]
pub extern "C" fn gc_init() {
    unsafe {
        addr_of_mut!(ALLOCATOR).write(MaybeUninit::new(
            FreeList::try_new().expect("GC - Failed to init allocator"),
        ));
    }
}

pub fn get_allocator() -> *mut FreeList {
    unsafe { (*addr_of_mut!(ALLOCATOR)).as_mut_ptr() }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc(boxed_value: f64) -> f64 {
    let js = JSValue::from(boxed_value);

    if js.is_number() || js.is_boolean() || js.is_null() || js.is_undefined() {
        return boxed_value;
    }

    gc_alloc_object()
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc_object() -> f64 {
    unsafe {
        let slots_bytes = OBJ_INITIAL_CAPACITY as usize * 2 * core::mem::size_of::<u64>();
        let total = GC_HEADER_SIZE + OBJ_META_SIZE + slots_bytes;
        let allocator = get_allocator();

        if allocator.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let raw = (*allocator).alloc(total).expect("GC - Failed to allocate");
        if !raw.is_null() {
            raw.write_bytes(0, GC_HEADER_SIZE);
        }
        if raw.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        raw.add(GC_HEADER_SIZE)
            .write_bytes(0, OBJ_META_SIZE + slots_bytes);
        (raw.add(GC_HEADER_SIZE) as *mut u32).write(OBJ_INITIAL_CAPACITY);

        f64::from_bits(JSValue::from(raw as *mut ffi::c_void).value())
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_object_set(
    obj_boxed: f64,
    key: *const core::ffi::c_char,
    value_boxed: f64,
) -> f64 {
    unsafe {
        if key.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let obj = JSValue::from(obj_boxed);

        if !obj.is_ptr() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let obj_ptr = obj.as_ptr();

        // Metadata (capacity, len) sits after the GC header, not at offset 0.
        let cap_ptr = (obj_ptr as *mut u8).add(GC_HEADER_SIZE) as *mut u32;
        let len_ptr = cap_ptr.add(1);
        let capacity = *cap_ptr as usize;
        let len = *len_ptr as usize;

        let key_bytes: &[u8] = core::ffi::CStr::from_ptr(key).to_bytes();

        let slots = len_ptr.add(1) as *mut usize;
        // Update existing key (linear scan, byte compare)
        for i in 0..len {
            let slot_key_ptr = *slots.add(i * 2) as *const core::ffi::c_char;
            if slot_key_ptr.is_null() {
                continue;
            }

            let slot_key_bytes: &[u8] = core::ffi::CStr::from_ptr(slot_key_ptr).to_bytes();

            if slot_key_bytes == key_bytes {
                *slots.add(i * 2 + 1) = value_boxed.to_bits() as usize;
                return obj_boxed;
            }
        }

        if len < capacity {
            *slots.add(len * 2) = key as usize;
            *slots.add(len * 2 + 1) = value_boxed.to_bits() as usize;
            *len_ptr = (len + 1) as u32;
            return obj_boxed;
        }

        f64::from_bits(TAG_UNDEFINED)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_object_get(obj_boxed: f64, key: *const core::ffi::c_char) -> f64 {
    unsafe {
        if key.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let obj = JSValue::from(obj_boxed);

        if !obj.is_ptr() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let obj_ptr = obj.as_ptr();

        // Metadata (capacity, len) sits after the GC header, not at offset 0.
        let cap_ptr = (obj_ptr as *mut u8).add(GC_HEADER_SIZE) as *mut u32;
        let len_ptr = cap_ptr.add(1);
        let len = *len_ptr as usize;

        let key_bytes: &[u8] = core::ffi::CStr::from_ptr(key).to_bytes();

        let slots = len_ptr.add(1) as *mut usize;
        // Linear scan, byte compare (mirrors gc_object_set's lookup).
        for i in 0..len {
            let slot_key_ptr = *slots.add(i * 2) as *const core::ffi::c_char;
            if slot_key_ptr.is_null() {
                continue;
            }

            let slot_key_bytes: &[u8] = core::ffi::CStr::from_ptr(slot_key_ptr).to_bytes();

            if slot_key_bytes == key_bytes {
                let value_bits = *slots.add(i * 2 + 1) as u64;
                return f64::from_bits(value_bits);
            }
        }

        f64::from_bits(TAG_UNDEFINED)
    }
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
