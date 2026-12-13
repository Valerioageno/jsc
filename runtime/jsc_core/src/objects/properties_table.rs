use crate::string::js_string::JsString;
use jsc_abi::JSValue;

pub struct KeyValue {
    key: JsString,
    value: JSValue,
}

/// TODO: Add support for also `{ 0: "zero" }` indexed values
pub struct PropertiesTable {
    count: usize,
    //entries: IndexedArray<KeyValue>,
}
