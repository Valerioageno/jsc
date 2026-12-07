use core::fmt;
use core::ops::{Add, Div, Mul, Sub};

// Upper 16 bits used as type tag
pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
// lower 48 bits = pointer address
pub const PTR_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

pub const TAG_NAN: u64 = 0x7FF8_0000_0000_0000;
pub const TAG_UNDEFINED: u64 = 0x7FF9_0000_0000_0000;
pub const TAG_NULL: u64 = 0x7FFA_0000_0000_0000;
pub const TAG_TRUE: u64 = 0x7FFB_0000_0000_0000;
pub const TAG_FALSE: u64 = 0x7FFC_0000_0000_0000;
pub const TAG_PTR: u64 = 0x7FFD_0000_0000_0000;

pub const TAG_POSITIVE_INFINITY: u64 = 0x7FF0_0000_0000_0000;
pub const TAG_NEGATIVE_INFINITY: u64 = 0xFFF0_0000_0000_0000;

/// JsValue is the NanBoxed representation of any* JS value (number, object, boolean, undefined, etc).
///
/// Data is stored into a 64-bit floating point (IEEE-754 double) and according to the bit mask it can
/// represent different JS types.
///
/// The value gets translated into LLVM code as `double`.
///
/// Furthermore the IEEE-754 64-bit is the official EcmaScript representation for numbers [source](https://262.ecma-international.org/17.0/index.html?_gl=1*9pat0h*_ga*MzQ0NjM5OTI0LjE3OTUxMTc2NzM.*_ga_TDCK4DWEPP*czE3OTUxMTc2NzMkbzEkZzAkdDE3OTUxMTc2NzMkajYwJGwwJGgw#sec-terms-and-definitions-number-value)
///
/// Note: the struct stores the value as `u64` just for simplifying the bitwise operations (it avoids
/// from_bits/to_bits)
///
/// *Some types (for now only `void`) are lowered into the LLVM `void` type. In the future, the
/// compiler will automatically optimize some data to prevent unnecessary heap allocation.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JSValue(u64);

impl JSValue {
    pub const UNDEFINED: Self = Self(TAG_UNDEFINED);
    pub const NULL: Self = Self(TAG_NULL);
    pub const TRUE: Self = Self(TAG_TRUE);
    pub const FALSE: Self = Self(TAG_FALSE);
    pub const POSITIVE_INFINITY: Self = Self(TAG_POSITIVE_INFINITY);
    pub const NEGATIVE_INFINITY: Self = Self(TAG_NEGATIVE_INFINITY);
    pub const NAN: Self = Self(TAG_NAN);

    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }
    pub const fn bits(self) -> u64 {
        self.0
    }
    pub const fn from_f64(v: f64) -> Self {
        Self(v.to_bits())
    }
    pub const fn as_f64(self) -> f64 {
        f64::from_bits(self.0)
    }

    pub fn is_number(&self) -> bool {
        self.0 >> 63 == 1 || (self.0 & TAG_MASK) <= TAG_NAN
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

    pub fn as_ptr(&self) -> *mut core::ffi::c_void {
        if self.is_ptr() {
            (self.0 & PTR_MASK) as *mut core::ffi::c_void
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
        Self::from_f64(value)
    }
}

impl From<*mut core::ffi::c_void> for JSValue {
    fn from(ptr: *mut core::ffi::c_void) -> Self {
        Self(TAG_PTR | (ptr as u64 & PTR_MASK))
    }
}

impl From<bool> for JSValue {
    fn from(value: bool) -> Self {
        if value { Self::TRUE } else { Self::FALSE }
    }
}

impl fmt::Display for JSValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            JSValue::UNDEFINED => f.write_str("undefined"),
            JSValue::NULL => f.write_str("null"),
            JSValue::TRUE => f.write_str("true"),
            JSValue::FALSE => f.write_str("false"),
            v if v.is_number() => {
                let n = v.as_f64();
                if n.is_nan() {
                    f.write_str("NaN")
                } else {
                    write!(f, "{:?}", n)
                }
            }
            v => write!(f, "<invalid {:#x}>", v.bits()),
        }
    }
}

impl Add for JSValue {
    type Output = JSValue;

    fn add(self, rhs: JSValue) -> JSValue {
        if self.is_number() && rhs.is_number() {
            JSValue::from_f64(self.as_f64() + rhs.as_f64())
        } else {
            JSValue::UNDEFINED
        }
    }
}
impl Sub for JSValue {
    type Output = JSValue;

    fn sub(self, rhs: JSValue) -> JSValue {
        if self.is_number() && rhs.is_number() {
            JSValue::from_f64(self.as_f64() - rhs.as_f64())
        } else {
            JSValue::UNDEFINED
        }
    }
}
impl Mul for JSValue {
    type Output = JSValue;

    fn mul(self, rhs: JSValue) -> JSValue {
        if self.is_number() && rhs.is_number() {
            JSValue::from_f64(self.as_f64() * rhs.as_f64())
        } else {
            JSValue::UNDEFINED
        }
    }
}
impl Div for JSValue {
    type Output = JSValue;

    fn div(self, rhs: JSValue) -> JSValue {
        if self.is_number() && rhs.is_number() {
            JSValue::from_f64(self.as_f64() / rhs.as_f64())
        } else {
            JSValue::UNDEFINED
        }
    }
}
