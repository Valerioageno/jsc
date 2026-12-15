use jsc_abi::JSValue;

use crate::ordered_hash_table::OrderedHashTable;
use crate::string::js_string::JsString;

pub struct JsObject {
    proto: JSValue,
    elements: OrderedHashTable<JsString, JSValue>,
}
