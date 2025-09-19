// TODO: Check if makes sense using OddBalls for these values.
pub const TAG_UNDEFINED: u64 = 0x7FF8_0000_0000_0000;
pub const TAG_NULL: u64 = 0x7FF9_0000_000;
pub const TAG_TRUE: u64 = 0x7FFA_0000_0000_0000;
pub const TAG_FALSE: u64 = 0x7FFB_0000_000;

/// Nan-boxed JavaScript value representation.
/// This box represents either a pointer to a JSString or a double-precision float.
#[repr(C)]
pub struct JSValue(u64);

impl JSValue {
    /// Create a new JSValue representing undefined.
    pub fn undefined() -> Self {
        JSValue(TAG_UNDEFINED)
    }
    /// Create a new JSValue representing null.
    pub fn null() -> Self {
        JSValue(TAG_NULL)
    }
    /// Create a new JSValue representing the given boolean.
    pub fn boolean(value: bool) -> Self {
        if value {
            JSValue(TAG_TRUE)
        } else {
            JSValue(TAG_FALSE)
        }
    }
    /// Check if the JSValue is undefined.
    pub fn is_undefined(&self) -> bool {
        self.0 == TAG_UNDEFINED
    }
    /// Check if the JSValue is null.
    pub fn is_null(&self) -> bool {
        self.0 == TAG_NULL
    }
    /// Check if the JSValue is a boolean.
    pub fn is_boolean(&self) -> bool {
        self.0 == TAG_TRUE || self.0 == TAG_FALSE
    }
    /// Check if the JSValue is a number.
    pub fn is_number(&self) -> bool {
        (self.0 & 0x7FF8_0000_0000_0000) != 0x7FF8_0000_0000_0000
    }
    /// Convert the JSValue to a f64 if it is a number.
    pub fn to_string(&self) -> String {
        if self.is_number() {
            self.0.to_string()
        } else {
            match self.0 {
                TAG_UNDEFINED => "undefined".to_string(),
                TAG_NULL => "null".to_string(),
                TAG_TRUE => "true".to_string(),
                TAG_FALSE => "false".to_string(),
                // TODO: Deal here with the pointer value
                _ => "[object Object]".to_string(),
            }
        }
    }
}

impl From<f64> for JSValue {
    fn from(value: f64) -> Self {
        if value.is_nan() {
            JSValue::undefined()
        } else {
            JSValue(value as u64)
        }
    }
}
