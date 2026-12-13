use core::hash::{Hash, Hasher};

use fnv::FnvHasher;
use jsc_gc::gc_v2::{Gc, GcResult};
use jsc_gc::internals::gc_box::GcBox;
use jsc_gc::internals::gc_header::GcKind;
use jsc_gc::trace::Trace;

use crate::indexed_array::IndexedArray;

type Utf16 = u16;

impl Trace for JsString {}

pub struct JsString {
    /// Hashed representation of the units for string comparisons
    hash: u64,
    /// The utf-16 array payload representing the string
    units: IndexedArray<Utf16>,
}

impl JsString {
    pub fn new(gc: &mut Gc, text: &[Utf16]) -> GcResult<*mut GcBox<Self>> {
        let units = IndexedArray::from_slice(gc, text)?;

        let mut hasher = FnvHasher::default();
        units.hash(&mut hasher);

        gc.alloc::<Self>(
            GcKind::String,
            Self {
                hash: hasher.finish(),
                units,
            },
        )
    }

    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }
}
