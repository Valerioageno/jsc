#![no_std]

use core::fmt;
use core::ops::{Add, Div, Mul, Sub};

// Upper 16 bits used as type tag
pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
// lower 48 bits = pointer address
pub const PTR_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

pub const TAG_UNDEFINED: u64 = 0x7FF8_0000_0000_0000;
pub const TAG_NULL: u64 = 0x7FF9_0000_0000_0000;
pub const TAG_TRUE: u64 = 0x7FFA_0000_0000_0000;
pub const TAG_FALSE: u64 = 0x7FFB_0000_0000_0000;
pub const TAG_PTR: u64 = 0x7FFC_0000_0000_0000;

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JSValue(u64);

impl JSValue {
    pub const UNDEFINED: Self = Self(TAG_UNDEFINED);
    pub const NULL: Self = Self(TAG_NULL);
    pub const TRUE: Self = Self(TAG_TRUE);
    pub const FALSE: Self = Self(TAG_FALSE);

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
        self.0 >> 63 == 1 || (self.0 & TAG_MASK) < TAG_UNDEFINED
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
