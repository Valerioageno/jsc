use crate::internals::gc_box::GcBox;
use crate::internals::gc_header::GcKind;
use crate::trace::Trace;
use jsc_allocator::free_list::{AllocError, FreeList};

pub type GcResult<T> = Result<T, GcError>;

#[derive(Debug)]
pub enum GcError {
    AllocationError(AllocError),
}

impl From<AllocError> for GcError {
    fn from(value: AllocError) -> Self {
        GcError::AllocationError(value)
    }
}

#[derive(Debug)]
pub struct Gc {
    allocator: FreeList,
}

impl Gc {
    pub fn try_new() -> GcResult<Self> {
        let allocator = FreeList::try_new()?;
        Ok(Self { allocator })
    }

    pub fn alloc<T: Trace>(&mut self, kind: GcKind, value: T) -> GcResult<*mut GcBox<T>> {
        let ptr = self.allocator.alloc::<GcBox<T>>()?;

        unsafe { ptr.write(GcBox::new(kind, value)) };
        Ok(ptr)
    }

    pub fn alloc_array_with<T: Trace>(
        &mut self,
        len: usize,
        mut init: impl FnMut(usize) -> T,
    ) -> GcResult<*mut T> {
        let ptr = self.allocator.alloc_array::<T>(len)?;
        for index in 0..len {
            unsafe {
                ptr.add(index).write(init(index));
            }
        }
        Ok(ptr)
    }
}
