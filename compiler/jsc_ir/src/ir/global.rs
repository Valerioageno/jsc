use std::fmt;

use jsc_abi::JSValue;

use crate::Ty;

#[derive(Clone, Debug, Copy)]
pub enum GlobalInit {
    Value(JSValue),
    Null,
}

impl fmt::Display for GlobalInit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => write!(f, "null"),
            Self::Value(val) => match *val {
                JSValue::NULL => write!(f, "null"),
                JSValue::UNDEFINED => write!(f, "undefined"),
                JSValue::TRUE => write!(f, "true"),
                JSValue::FALSE => write!(f, "false"),
                JSValue::NAN => write!(f, "NaN"),
                _ => {
                    write!(f, "{:?}", val.as_f64())
                }
            },
        }
    }
}

/// A Global is pretty much just an LLVM Global
#[derive(Clone, Debug)]
pub struct Global {
    name: String,
    value_type: Ty,
    value: GlobalInit,
}

impl Global {
    pub fn new(name: String, value_type: Ty, value: GlobalInit) -> Self {
        Self {
            name,
            value_type,
            value,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn value_type(&self) -> Ty {
        self.value_type
    }

    pub fn value(&self) -> GlobalInit {
        self.value
    }
}

impl fmt::Display for Global {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "global {}: {} = {}",
            self.name, self.value_type, self.value
        )
    }
}
