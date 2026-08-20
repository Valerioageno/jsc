use core::ffi;

// Upper 16 bits used as type tag
pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
// lower 48 bits = pointer address
pub const PTR_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

pub const TAG_UNDEFINED: u64 = 0x7FF8_0000_0000_0000;
pub const TAG_NULL: u64 = 0x7FF9_0000_0000_0000;
pub const TAG_TRUE: u64 = 0x7FFA_0000_0000_0000;
pub const TAG_FALSE: u64 = 0x7FFB_0000_0000_0000;
pub const TAG_PTR: u64 = 0x7FFC_0000_0000_0000;

/// NaN-boxed JavaScript value representation.
/// Stored as u64 for direct bitwise operations (avoiding from_bits/to_bits).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JSValue(u64);

impl JSValue {
    pub fn is_number(&self) -> bool {
        self.0 >> 63 == 1 || (self.0 & TAG_MASK) < TAG_UNDEFINED
    }
    pub fn is_undefined(&self) -> bool {
        self.0 == TAG_UNDEFINED
    }
    pub fn is_null(&self) -> bool {
        self.0 == TAG_NULL
    }
    pub fn is_boolean(&self) -> bool {
        self.0 == TAG_TRUE || self.0 == TAG_FALSE
    }
    pub fn is_ptr(&self) -> bool {
        (self.0 & TAG_MASK) == TAG_PTR
    }

    /// Convert the held number into a f64
    pub fn as_number(&self) -> f64 {
        f64::from_bits(self.0)
    }

    pub fn as_boolean(&self) -> bool {
        self.0 == TAG_TRUE
    }

    pub fn value(&self) -> u64 {
        self.0
    }

    pub fn as_ptr(&self) -> *mut ffi::c_void {
        if self.is_ptr() {
            (self.0 & PTR_MASK) as *mut ffi::c_void
        } else {
            core::ptr::null_mut()
        }
    }

    /// ECMA-262 Strict Equality Comparison (`===`).
    pub fn strict_equals(&self, other: &JSValue) -> bool {
        if self.is_number() && other.is_number() {
            return self.as_number() == other.as_number();
        }
        if self.is_undefined() && other.is_undefined() {
            return true;
        }
        if self.is_null() && other.is_null() {
            return true;
        }
        if self.is_boolean() && other.is_boolean() {
            return self.as_boolean() == other.as_boolean();
        }
        if self.is_ptr() && other.is_ptr() {
            return self.as_ptr() == other.as_ptr();
        }

        false
    }

    /// ECMA-262 `ToBoolean` abstract operation.
    /// String/BigInt cases are not covered yet since those types aren't implemented.
    pub fn to_boolean(&self) -> bool {
        if self.is_undefined() || self.is_null() {
            return false;
        }
        if self.is_boolean() {
            return self.as_boolean();
        }
        if self.is_number() {
            let value = self.as_number();
            return value != 0.0 && !value.is_nan();
        }

        // Objects (and anything else, e.g. functions) are always truthy.
        true
    }
}

impl From<f64> for JSValue {
    fn from(value: f64) -> Self {
        JSValue(value.to_bits())
    }
}

impl From<*mut ffi::c_void> for JSValue {
    fn from(ptr: *mut ffi::c_void) -> Self {
        JSValue(TAG_PTR | (ptr as u64 & PTR_MASK))
    }
}
