use jsc_os::memory::{self, ReserveError};

const PAGE_SIZE: usize = 4096;

const WORD: usize = 8;

const fn assert_align<T>() {
    assert!(core::mem::align_of::<T>() <= WORD);
}

#[derive(Debug)]
pub enum AllocError {
    NoMemoryLeft,
    FailedToGetNewPage,
    FailedToFindFit,
    FailedToReserveMemory,
}

impl From<ReserveError> for AllocError {
    fn from(_: ReserveError) -> Self {
        AllocError::FailedToReserveMemory
    }
}

#[derive(Debug)]
pub enum DeallocError {
    PointerNotFound,
}

struct MemoryBlock {
    pub size: usize,
    pub next: *mut MemoryBlock,
}

struct Page {
    base: *mut MemoryBlock,
    size: usize,
    next: *mut Page,
}

/// Basic free-list (frist-fit) allocator
#[derive(Debug)]
pub struct FreeList {
    /// Pointer to the first available unallocated block
    /// (doesn't include previously deallocated blocks)
    head: *mut MemoryBlock,
    /// Total heap size
    size: usize,
    /// Linked list of all the pages
    pages: *mut Page,
}

impl FreeList {
    pub fn try_new() -> Result<Self, AllocError> {
        let (ptr, size) = memory::reserve(PAGE_SIZE)?;

        unsafe {
            let page = ptr as *mut Page;
            (*page).size = size;
            (*page).next = core::ptr::null_mut();

            let block = page.add(1) as *mut MemoryBlock;
            (*block).size =
                size - core::mem::size_of::<Page>() - core::mem::size_of::<MemoryBlock>();
            (*block).next = core::ptr::null_mut();

            (*page).base = block;

            Ok(Self {
                head: block,
                pages: page,
                size,
            })
        }
    }

    pub fn alloc<T>(&mut self) -> Result<*mut T, AllocError> {
        const { assert_align::<T>() };

        self.alloc_unchecked(core::mem::size_of::<T>())
            .map(|ptr| ptr as *mut T)
    }

    pub fn alloc_array<T>(&mut self, len: usize) -> Result<*mut T, AllocError> {
        const { assert_align::<T>() };
        let bytes = (core::mem::size_of::<T>() * len).div_ceil(WORD) * WORD;
        self.alloc_unchecked(bytes).map(|ptr| ptr as *mut T)
    }

    pub fn alloc_unchecked(&mut self, size: usize) -> Result<*mut u8, AllocError> {
        if let Some(ptr) = self.find_fit(self.head, size, true) {
            return Ok(ptr);
        }

        let mut page = self.pages;
        while !page.is_null() {
            unsafe {
                // TODO: This step should stop when `self.head` is reached cause that part of the heap
                // was already iterated during the previous step
                if let Some(ptr) = self.find_fit((*page).base, size, false) {
                    return Ok(ptr);
                }
                page = (*page).next;
            }
        }

        self.grow()?;
        self.find_fit(self.head, size, true)
            .ok_or(AllocError::FailedToFindFit)
    }

    pub fn dealloc(&mut self, _ptr: *mut u8) {
        todo!("Dealloc fn not implemented yet");
    }

    /// Iterates starting from the given pointer to find a block of the requested size
    fn find_fit(
        &mut self,
        start: *mut MemoryBlock,
        size: usize,
        update_head: bool,
    ) -> Option<*mut u8> {
        let mut current = start;
        let mut prev: *mut MemoryBlock = core::ptr::null_mut();

        while !current.is_null() {
            unsafe {
                if (*current).size >= size + core::mem::size_of::<MemoryBlock>() {
                    let new_block = (current.add(1) as *mut u8).add(size) as *mut MemoryBlock;
                    (*new_block).size =
                        (*current).size - size - core::mem::size_of::<MemoryBlock>();
                    (*new_block).next = (*current).next;

                    if prev.is_null() && update_head {
                        self.head = new_block;
                        (*self.pages).base = new_block;
                    } else if !prev.is_null() {
                        (*prev).next = new_block;
                    }

                    return Some(current.add(1) as *mut u8);
                }

                prev = current;
                current = (*current).next;
            }
        }

        None
    }

    /// Add a new memory page to the heap and append
    /// it to the last memory block of the previous page
    fn grow(&mut self) -> Result<(), AllocError> {
        let (ptr, size) = memory::reserve(PAGE_SIZE).map_err(|_| AllocError::FailedToGetNewPage)?;

        unsafe {
            // Write the Page header at the very start
            let page = ptr as *mut Page;
            (*page).size = size;
            (*page).next = self.pages;

            // The first MemoryBlock starts just after the Page header
            let block = page.add(1) as *mut MemoryBlock;
            (*block).size =
                size - core::mem::size_of::<Page>() - core::mem::size_of::<MemoryBlock>();
            (*block).next = core::ptr::null_mut();

            (*page).base = block;
            self.pages = page;
            self.head = block;
        }

        self.size += size;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct Bytes64([u64; 8]);

    #[repr(C)]
    struct PageSized([u64; PAGE_SIZE / 8]);

    const FIRST_PAGE_SIZE: usize =
        PAGE_SIZE - core::mem::size_of::<Page>() - core::mem::size_of::<MemoryBlock>();

    #[test]
    fn new_free_list() {
        let free_list = FreeList::try_new().expect("Failed to create free list");

        assert!(!free_list.head.is_null());

        unsafe {
            assert_eq!((*free_list.head).size, FIRST_PAGE_SIZE);
            assert!((*free_list.head).next.is_null());
        }
    }

    #[test]
    fn alloc_returns_non_null() {
        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");
        let ptr = free_list.alloc::<Bytes64>().expect("Allocation failed");

        assert!(!ptr.is_null());
    }

    #[test]
    fn alloc_shrinks_head_block() {
        const REQUESTED_SIZE: usize = 64;

        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");

        let _ = free_list.alloc::<Bytes64>().expect("Allocation failed");

        let new_block_size = REQUESTED_SIZE + core::mem::size_of::<MemoryBlock>();

        unsafe {
            assert_eq!((*free_list.head).size, FIRST_PAGE_SIZE - new_block_size);
        }
    }

    #[test]
    fn head_moved_after_alloc() {
        const REQUESTED_SIZE: usize = 64;
        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");
        let new_block_size = core::mem::size_of::<MemoryBlock>() + REQUESTED_SIZE;

        let original_head = free_list.head as usize;
        let _ = free_list.alloc::<Bytes64>().expect("Allocation failed");

        // head should have moved past the header + the allocated size
        assert_eq!(free_list.head as usize, original_head + new_block_size);
    }

    #[test]
    fn heap_grows_when_no_fit() {
        let mut free_list = FreeList::try_new().expect("Failed to create FreeList");
        let initial_size = free_list.size;

        loop {
            if free_list.alloc::<PageSized>().is_err() {
                break;
            }
        }

        // Now request something that forces a grow
        let _ = free_list
            .alloc::<Bytes64>()
            .expect("Allocation after grow failed");

        assert!(free_list.size > initial_size);
    }
}
