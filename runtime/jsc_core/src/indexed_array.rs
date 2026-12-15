use core::hash::{Hash, Hasher};
use core::slice;

use jsc_gc::gc_v2::{Gc, GcResult};
use jsc_gc::trace::Trace;

#[derive(Clone, Copy)]
pub struct IndexedArray<T: Trace + Copy> {
    /// The first element's address
    ptr: *mut T,
    /// The number of elements currently held in the array
    len: usize,
    /// The max capacity of the array regardless the number of allocated items
    /// The capacity is always a power of 2
    capacity: usize,
}

impl<T: Trace + Copy> IndexedArray<T> {
    pub fn new() -> Self {
        Self {
            ptr: core::ptr::null_mut(),
            len: 0,
            capacity: 0,
        }
    }

    pub fn with_capacity(gc: &mut Gc, capacity: usize, padding: T) -> GcResult<Self> {
        let ptr = gc.alloc_array_with::<T>(capacity, |_| padding)?;

        Ok(Self {
            ptr,
            len: 0,
            capacity,
        })
    }

    pub fn with_len(gc: &mut Gc, len: usize, fill: T) -> GcResult<Self> {
        let ptr = gc.alloc_array_with::<T>(len, |_| fill)?;

        Ok(Self {
            ptr,
            len,
            capacity: len,
        })
    }

    pub fn from_slice(gc: &mut Gc, slice: &[T]) -> GcResult<Self> {
        let len = slice.len();
        let ptr = gc.alloc_array_with(len, |index| slice[index])?;

        Ok(Self {
            ptr,
            len,
            capacity: len,
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn as_slice(&self) -> &[T] {
        if self.len == 0 {
            return &[];
        }

        unsafe { slice::from_raw_parts(self.ptr, self.len) }
    }

    pub fn get(&self, index: usize) -> Option<T> {
        if index > self.len {
            return None;
        };

        Some(unsafe { *self.ptr.add(index) })
    }

    pub fn set(&mut self, index: usize, value: T) -> bool {
        if index > self.len {
            return false;
        };

        unsafe {
            self.ptr.add(index).write(value);
        }

        true
    }

    pub fn push(&mut self, gc: &mut Gc, value: T) -> GcResult<()> {
        if self.len == self.capacity {
            self.grow(gc, value)?;
        }

        unsafe {
            self.ptr.add(self.len).write(value);
        }

        self.len += 1;

        Ok(())
    }

    fn grow(&mut self, gc: &mut Gc, padding: T) -> GcResult<()> {
        let new_capacity = if self.capacity == 0 {
            4
        } else {
            self.capacity * 2
        };

        let old_ptr = self.ptr;
        let old_len = self.len;

        let new_ptr = gc.alloc_array_with(new_capacity, |index| {
            if index < old_len {
                // Fill the new memory region with the old payload
                unsafe { *old_ptr.add(index) }
            } else {
                padding
            }
        })?;

        self.ptr = new_ptr;
        self.capacity = new_capacity;

        Ok(())
    }
}

impl<T: Trace + Copy + Hash> Hash for IndexedArray<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state)
    }
}

impl<T: Trace + Copy + PartialEq> PartialEq for IndexedArray<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_creates_an_empty_array() {
        let array: IndexedArray<u16> = IndexedArray::new();

        assert!(array.is_empty());
        assert_eq!(array.len(), 0);
        assert!(array.ptr.is_null());
        assert_eq!(array.capacity(), 0)
    }

    #[test]
    fn it_creates_an_array_with_a_given_length() {
        let mut gc = Gc::try_new().expect("Failed to create GC");
        let array: IndexedArray<u16> =
            IndexedArray::with_len(&mut gc, 8, 0).expect("Failed to create array");

        assert!(!array.is_empty());
        assert_eq!(array.len(), 8);
        assert!(!array.ptr.is_null());
        assert_eq!(array.capacity(), 8)
    }

    #[test]
    fn it_creates_an_empty_array_with_a_given_capacity() {
        let mut gc = Gc::try_new().expect("Failed to create GC");
        let mut array: IndexedArray<u16> =
            IndexedArray::with_capacity(&mut gc, 8, 0).expect("Failed to create array");

        assert!(array.is_empty());
        assert_eq!(array.capacity(), 8);
        assert_eq!(array.len(), 0);

        let _ = array.push(&mut gc, 1);
        assert_eq!(array.len(), 1);
        assert_eq!(array.capacity(), 8)
    }

    #[test]
    fn it_creates_an_array_from_slice() {
        let mut gc = Gc::try_new().expect("Failed to create GC");

        let array: IndexedArray<u16> =
            IndexedArray::from_slice(&mut gc, &['c' as u16, 'i' as u16, 'a' as u16, 'o' as u16])
                .expect("Failed to create array");

        assert!(!array.is_empty());
        assert_eq!(array.len(), 4);
        assert!(!array.ptr.is_null());
        assert_eq!(array.capacity(), 4)
    }

    #[test]
    fn it_get_a_stored_indexed_value() {
        let mut gc = Gc::try_new().expect("Failed to create GC");

        let array: IndexedArray<u16> =
            IndexedArray::from_slice(&mut gc, &['c' as u16, 'i' as u16, 'a' as u16, 'o' as u16])
                .expect("Failed to create array");

        let a = array.get(2);

        assert!(a.is_some_and(|value| value == 'a' as u16))
    }

    #[test]
    fn it_replaces_a_key() {
        let mut gc = Gc::try_new().expect("Failed to create GC");

        let mut array: IndexedArray<u16> =
            IndexedArray::from_slice(&mut gc, &['c' as u16, 'i' as u16, 'a' as u16, 'o' as u16])
                .expect("Failed to create array");

        let a = array.get(2);

        assert!(a.is_some_and(|value| value == 'a' as u16));

        array.set(2, 'o' as u16);
        let o = array.get(2);

        assert!(o.is_some_and(|value| value == 'o' as u16));
    }

    #[test]
    fn it_pushes_a_key_and_grows_the_array() {
        let mut gc = Gc::try_new().expect("Failed to create GC");

        let mut array: IndexedArray<u16> =
            IndexedArray::with_len(&mut gc, 8, 0).expect("Failed to create array");

        let old_capacity = array.capacity();

        _ = array.push(&mut gc, 1);

        let new_capacity = array.capacity();

        assert_eq!(old_capacity * 2, new_capacity);
        assert!(array.get(8).is_some_and(|val| val == 1));

        _ = array.push(&mut gc, 2);

        assert!(array.get(9).is_some_and(|val| val == 2));

        // Here the array hasn't grown
        assert_eq!(new_capacity, array.capacity());
    }
}
