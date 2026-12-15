use jsc_abi::JSValue;

/// Placeholder trait for tracing, marking and sweeping
pub trait Trace {}

impl Trace for u16 {}
impl Trace for u32 {}
impl Trace for JSValue {}
