use jsc_os::memory;

const PAGE_SIZE: usize = 4096;

struct MemoryBlock {
    pub size: usize,
    pub next: *mut MemoryBlock,
}

#[derive(Debug)]
pub enum AllocError {
    NoMemoryLeft,
}

/// Basic free-list (frist-fit) allocator
///
/// - No support for multi-pages (limited to PAGE_SIZE)
pub struct FreeList {
    /// Pointer to the first available unallocated block
    /// (doesn't include previously deallocated blocks)
    head: *mut MemoryBlock,
}

impl FreeList {
    pub fn try_new() -> Result<Self, memory::ReserveError> {
        let (ptr, size) = memory::reserve(PAGE_SIZE)?;

        let head = ptr as *mut MemoryBlock;

        unsafe {
            (*head).size = size;
            (*head).next = core::ptr::null_mut();
        }

        Ok(Self { head })
    }

    pub fn alloc(&mut self, size: usize) -> Result<*mut u8, AllocError> {
        let mut current = self.head;

        while !current.is_null() {
            unsafe {
                if (*current).size >= size + core::mem::size_of::<MemoryBlock>() {
                    // Reserve space for the size + the actual MemoryBlock header
                    let new_block = (current.add(1) as *mut u8).add(size) as *mut MemoryBlock;

                    (*new_block).size =
                        (*current).size - size - core::mem::size_of::<MemoryBlock>();

                    (*new_block).next = (*current).next;

                    self.head = new_block;

                    return Ok(current.add(1) as *mut u8);
                }

                current = (*current).next
            }
        }

        Err(AllocError::NoMemoryLeft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_free_list() {
        let free_list = FreeList::try_new().expect("Failed to create free list");

        assert!(!free_list.head.is_null());

        unsafe {
            assert_eq!((*free_list.head).size, PAGE_SIZE);
            assert!((*free_list.head).next.is_null());
        }
    }

    #[test]
    fn alloc_returns_non_null() {
        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");
        let ptr = free_list.alloc(64).expect("Allocation failed");

        assert!(!ptr.is_null());
    }

    #[test]
    fn alloc_srinks_head_block() {
        const REQUESTED_SIZE: usize = 64;

        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");

        let _ = free_list.alloc(REQUESTED_SIZE).expect("Allocation failed");

        let new_block_size = REQUESTED_SIZE + core::mem::size_of::<MemoryBlock>();

        unsafe {
            assert_eq!((*free_list.head).size, PAGE_SIZE - new_block_size);
        }
    }

    #[test]
    fn head_moved_after_alloc() {
        const REQUESTED_SIZE: usize = 64;
        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");
        let new_block_size = core::mem::size_of::<MemoryBlock>() + REQUESTED_SIZE;

        let original_head = free_list.head as usize;
        let _ = free_list.alloc(REQUESTED_SIZE).expect("Allocation failed");

        // head should have moved past the header + the allocated size
        assert_eq!(free_list.head as usize, original_head + new_block_size);
    }
}
