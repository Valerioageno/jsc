use core::ffi;
use core::mem::MaybeUninit;
use core::ptr::addr_of_mut;

use jsc_abi::{JSValue, TAG_FALSE, TAG_NULL, TAG_TRUE, TAG_UNDEFINED};
use jsc_allocator::free_list::FreeList;

pub const GC_HEADER_SIZE: usize = 8;

pub const OBJ_PROTO_SIZE: usize = core::mem::size_of::<JSValue>();
pub const OBJ_FN_PTR_SIZE: usize = core::mem::size_of::<usize>();
const OBJ_META_SIZE: usize = 8;
const OBJ_INITIAL_CAPACITY: u32 = 8;

const FLAG_CALLABLE: u8 = 0b0000_0001;

static mut ALLOCATOR: MaybeUninit<FreeList> = MaybeUninit::uninit();

// Root objects
static mut GLOBAL_OBJECT_PROTO: MaybeUninit<f64> = MaybeUninit::uninit();
static mut GLOBAL_FUNCTION_PROTO: MaybeUninit<f64> = MaybeUninit::uninit();

#[unsafe(no_mangle)]
pub extern "C" fn gc_init() {
    unsafe {
        addr_of_mut!(ALLOCATOR).write(MaybeUninit::new(
            FreeList::try_new().expect("GC - Failed to init allocator"),
        ));
        addr_of_mut!(GLOBAL_OBJECT_PROTO)
            .write(MaybeUninit::new(gc_alloc_object(f64::from_bits(TAG_NULL))));
        addr_of_mut!(GLOBAL_FUNCTION_PROTO).write(MaybeUninit::new(gc_alloc_object(
            gc_get_global_object_proto(),
        )));
    }
}

pub fn get_allocator() -> *mut FreeList {
    unsafe { (*addr_of_mut!(ALLOCATOR)).as_mut_ptr() }
}

/// Boxed `f64` JSValue for the shared root object -- the default `proto`
/// used by every object literal until an explicit proto is supported.
#[unsafe(no_mangle)]
pub extern "C" fn gc_get_global_object_proto() -> f64 {
    unsafe { (*addr_of_mut!(GLOBAL_OBJECT_PROTO)).assume_init() }
}

/// Boxed `f64` JSValue for the shared proto used by every callable object,
/// analogous to `Function.prototype`.
#[unsafe(no_mangle)]
pub extern "C" fn gc_get_global_function_proto() -> f64 {
    unsafe { (*addr_of_mut!(GLOBAL_FUNCTION_PROTO)).assume_init() }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc(boxed_value: f64) -> f64 {
    let js = JSValue::from(boxed_value);

    if js.is_number() || js.is_boolean() || js.is_null() || js.is_undefined() {
        return boxed_value;
    }

    gc_alloc_object(gc_get_global_object_proto())
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc_object(proto: f64) -> f64 {
    alloc_object(proto, core::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_alloc_function(fn_ptr: *mut ffi::c_void) -> f64 {
    alloc_object(gc_get_global_function_proto(), fn_ptr)
}

fn alloc_object(proto: f64, fn_ptr: *mut ffi::c_void) -> f64 {
    unsafe {
        let slots_bytes = OBJ_INITIAL_CAPACITY as usize * 2 * core::mem::size_of::<u64>();
        let total = GC_HEADER_SIZE + OBJ_PROTO_SIZE + OBJ_FN_PTR_SIZE + OBJ_META_SIZE + slots_bytes;
        let allocator = get_allocator();

        if allocator.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let raw = (*allocator).alloc(total).expect("GC - Failed to allocate");
        if raw.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        raw.write_bytes(0, GC_HEADER_SIZE);
        raw.add(GC_HEADER_SIZE).write_bytes(
            0,
            OBJ_PROTO_SIZE + OBJ_FN_PTR_SIZE + OBJ_META_SIZE + slots_bytes,
        );

        (raw.add(GC_HEADER_SIZE) as *mut u64).write(proto.to_bits());

        let fn_ptr_slot = raw.add(GC_HEADER_SIZE + OBJ_PROTO_SIZE) as *mut usize;
        fn_ptr_slot.write(fn_ptr as usize);

        if !fn_ptr.is_null() {
            *raw |= FLAG_CALLABLE;
        }

        let cap_ptr = raw.add(GC_HEADER_SIZE + OBJ_PROTO_SIZE + OBJ_FN_PTR_SIZE) as *mut u32;
        cap_ptr.write(OBJ_INITIAL_CAPACITY);

        f64::from_bits(JSValue::from(raw as *mut ffi::c_void).value())
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_object_is_callable(obj_boxed: f64) -> bool {
    unsafe {
        let obj = JSValue::from(obj_boxed);

        if !obj.is_ptr() {
            return false;
        }

        *(obj.as_ptr() as *const u8) & FLAG_CALLABLE != 0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_object_get_fn_ptr(obj_boxed: f64) -> *mut ffi::c_void {
    unsafe {
        let obj = JSValue::from(obj_boxed);

        if !obj.is_ptr() {
            return core::ptr::null_mut();
        }

        let fn_ptr_slot =
            (obj.as_ptr() as *mut u8).add(GC_HEADER_SIZE + OBJ_PROTO_SIZE) as *mut usize;
        (*fn_ptr_slot) as *mut ffi::c_void
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn gc_object_get_proto(obj_boxed: f64) -> f64 {
    unsafe {
        let obj = JSValue::from(obj_boxed);

        if !obj.is_ptr() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let obj_ptr = obj.as_ptr();
        let proto_bits = ((obj_ptr as *mut u8).add(GC_HEADER_SIZE) as *mut u64).read();

        f64::from_bits(proto_bits)
    }
}

/// # Safety
/// Might deference a pointer
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gc_add_key_value_to_obj(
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

        // Metadata (capacity, len) sits after the GC header and proto field,
        // not at offset 0.
        let cap_ptr =
            (obj_ptr as *mut u8).add(GC_HEADER_SIZE + OBJ_PROTO_SIZE + OBJ_FN_PTR_SIZE) as *mut u32;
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

/// # Safety
/// Might deference a pointer
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gc_object_get(obj_boxed: f64, key: *const core::ffi::c_char) -> f64 {
    unsafe {
        if key.is_null() {
            return f64::from_bits(TAG_UNDEFINED);
        }

        let key_bytes: &[u8] = core::ffi::CStr::from_ptr(key).to_bytes();

        let mut current = JSValue::from(obj_boxed);

        loop {
            if !current.is_ptr() {
                return f64::from_bits(TAG_UNDEFINED);
            }

            let obj_ptr = current.as_ptr();

            let cap_ptr = (obj_ptr as *mut u8)
                .add(GC_HEADER_SIZE + OBJ_PROTO_SIZE + OBJ_FN_PTR_SIZE)
                as *mut u32;
            let len_ptr = cap_ptr.add(1);
            let len = *len_ptr as usize;

            let slots = len_ptr.add(1) as *mut usize;
            let mut found = None;
            for i in 0..len {
                let slot_key_ptr = *slots.add(i * 2) as *const core::ffi::c_char;
                if slot_key_ptr.is_null() {
                    continue;
                }

                let slot_key_bytes: &[u8] = core::ffi::CStr::from_ptr(slot_key_ptr).to_bytes();

                if slot_key_bytes == key_bytes {
                    found = Some(*slots.add(i * 2 + 1) as u64);
                    break;
                }
            }

            if let Some(value_bits) = found {
                return f64::from_bits(value_bits);
            }

            let proto_bits = ((obj_ptr as *mut u8).add(GC_HEADER_SIZE) as *mut u64).read();
            current = JSValue::from(f64::from_bits(proto_bits));
        }
    }
}

// We should move these checks on LLVM IR side, to enable optimizations
#[unsafe(no_mangle)]
pub extern "C" fn gc_strict_equals(a: f64, b: f64) -> f64 {
    let bool_tag = if JSValue::from(a).strict_equals(&JSValue::from(b)) {
        TAG_TRUE
    } else {
        TAG_FALSE
    };

    f64::from_bits(bool_tag)
}

// We should move these checks on LLVM IR side, to enable optimizations
#[unsafe(no_mangle)]
pub extern "C" fn gc_strict_not_equals(a: f64, b: f64) -> f64 {
    let bool_tag = if JSValue::from(a).strict_equals(&JSValue::from(b)) {
        TAG_FALSE
    } else {
        TAG_TRUE
    };

    f64::from_bits(bool_tag)
}

// We should move these checks on LLVM IR side, to enable optimizations
#[unsafe(no_mangle)]
pub extern "C" fn gc_logical_not(value: f64) -> f64 {
    let bool_tag = if JSValue::from(value).to_boolean() {
        TAG_FALSE
    } else {
        TAG_TRUE
    };

    f64::from_bits(bool_tag)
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
