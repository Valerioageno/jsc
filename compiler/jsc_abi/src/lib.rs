#![no_std]

// Upper 16 bits used as type tag
pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
// lower 48 bits = pointer address
pub const PTR_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

pub const TAG_UNDEFINED: u64 = 0x7FF8_0000_0000_0000;
pub const TAG_NULL: u64 = 0x7FF9_0000_0000_0000;
pub const TAG_TRUE: u64 = 0x7FFA_0000_0000_0000;
pub const TAG_FALSE: u64 = 0x7FFB_0000_0000_0000;
pub const TAG_PTR: u64 = 0x7FFC_0000_0000_0000;

/// NanBoxed JsValue represented in the GC
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum JSValueTag {
    Undefined = TAG_UNDEFINED,
    Null = TAG_NULL,
    True = TAG_TRUE,
    False = TAG_FALSE,
    Ptr = TAG_PTR,
}

impl JSValueTag {
    pub const fn bits(self) -> u64 {
        self as u64
    }

    pub const fn as_f64(self) -> f64 {
        f64::from_bits(self as u64)
    }
}
