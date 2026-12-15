use crate::internals::gc_header::{GcHeader, GcKind};
use crate::trace::Trace;

#[repr(C)]
pub struct GcBox<T: Trace> {
    header: GcHeader,
    inner: T,
}

impl<T: Trace> GcBox<T> {
    pub fn new(kind: GcKind, inner: T) -> Self {
        Self {
            header: GcHeader::new(kind, size_of::<Self>()),
            inner,
        }
    }

    pub fn header(&self) -> &GcHeader {
        &self.header
    }

    pub fn inner(&self) -> &T {
        &self.inner
    }

    pub fn inner_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}
