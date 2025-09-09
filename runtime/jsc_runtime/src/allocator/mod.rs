use core::{ffi, mem, ptr};

const ALIGN: usize = 16;
const DEFAULT_CHUNK_SIZE: usize = 256 * 1024; // 256 KB

/// Aligns the given value `x` upwards to the nearest multiple of `align`.
/// The alignment value must be a power of two.
#[inline]
fn align_up(x: usize, align: usize) -> usize {
    (x + align - 1) & !(align - 1)
}

// TODO: Implement for MacOS and Windows
#[cfg(unix)]
pub mod os {
    use libc;

    use crate::sys_calls;

    /// Reserve a region of memory with the given length (bytes)
    /// by mapping a memory object to the current process' address space.
    pub fn reserve(len: usize) -> (*mut u8, usize) {
        unsafe {
            let pointer = sys_calls::mmap(
                core::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1 as libc::c_int,
                0,
            );

            if pointer == libc::MAP_FAILED {
                (core::ptr::null_mut(), 0)
            } else {
                (pointer as *mut u8, len)
            }
        }
    }

    pub enum ReleaseError {
        MunmapFailed,
    }

    /// Release to the OS the whole memory page that contains the
    /// region starting at `base` and of length `len` (bytes).
    pub fn release(base: *mut u8, len: usize) -> Result<(), ReleaseError> {
        unsafe {
            let result = sys_calls::munmap(base as *mut libc::c_void, len);

            if result == 0 {
                Ok(())
            } else {
                Err(ReleaseError::MunmapFailed)
            }
        }
    }
}

// TODO: Check struct alignment
/// Header used for each memory page given by the OS.
#[repr(C)]
struct Chunk {
    /// Base address of the reserved memory region (including headers)
    base: *mut u8,
    /// Length of the reserved memory region (including headers)
    len: usize,
    /// Start of the usable memory region (after headers and alignment)
    start: *mut u8,
    /// Current position in the usable memory region
    cur: *mut u8,
    /// End of the usable memory region
    end: *mut u8,
    next: *mut Chunk,
}

impl Chunk {
    /// Allocate a new chunk with at least `capacity` bytes of usable memory
    /// and initialize its header.
    ///
    /// | Header (Chunk) | Padding (to align) | Usable Memory |
    /// |----------------|--------------------|---------------|
    /// | sizeof(Chunk)  | (0..ALIGN-1)       | capacity      |
    ///
    /// # Safety
    ///
    /// Returns a pointer to the chunk, or null if the allocation failed.
    pub unsafe fn new(capacity: usize) -> *mut Self {
        let page_header = mem::size_of::<Self>();
        // Ensure the capacity is aligned by adding ALIGN
        let required_memory = page_header + capacity + ALIGN;
        let (base, len) = os::reserve(required_memory);

        if base.is_null() || len < required_memory {
            return ptr::null_mut();
        }

        let chunk = base as *mut Self;
        let raw_memory = unsafe { chunk.add(page_header) };
        let start = align_up(raw_memory as usize, ALIGN) as *mut u8;

        unsafe {
            // Initialize the header
            // at the beginning of the reserved memory
            ptr::write(
                chunk,
                Self {
                    base,
                    len,
                    start,
                    cur: start,
                    end: base.add(len),
                    next: ptr::null_mut(),
                },
            );
        }
        chunk
    }

    /// Allocate a block of memory of the given size from this chunk.
    #[inline]
    pub unsafe fn alloc(&mut self, size: usize) -> *mut u8 {
        let s = align_up(size, ALIGN);
        let next = unsafe { self.cur.add(s) };

        if next <= self.end {
            let out = self.cur;
            self.cur = next;
            out
        } else {
            ptr::null_mut()
        }
    }
}

/// The runtime's memory allocator that allocates memory in chunks from the OS.
pub struct JscContext {
    head: *mut Chunk,
}

impl JscContext {
    /// Initialize the existing JscContext with a chunk of `initial_capacity` bytes.
    #[inline]
    pub fn init(&mut self, initial_capacity: usize) -> bool {
        if self.head.is_null() {
            self.head = unsafe { Chunk::new(initial_capacity.max(DEFAULT_CHUNK_SIZE)) };
        }
        !self.head.is_null()
    }

    /// Add a new chunk with at least `size` bytes of usable memory and link it to the front of the
    /// chunk list (replace head).
    #[inline]
    fn grow(&mut self, size: usize) -> bool {
        let new_chunk = unsafe { Chunk::new(size.max(DEFAULT_CHUNK_SIZE)) };

        if new_chunk.is_null() {
            return false;
        }

        unsafe {
            (*new_chunk).next = self.head;
        }

        self.head = new_chunk;
        true
    }

    /// Allocate a block of memory of the given size.
    /// If the current chunk is full, request a new chunk to the os.
    #[inline]
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        // The head is not allocated and cannot be allocated (calling init failed)
        if self.head.is_null() && !self.init(DEFAULT_CHUNK_SIZE) {
            return ptr::null_mut();
        }
        let p = unsafe { (*self.head).alloc(size) };

        if !p.is_null() {
            return p;
        }

        if !self.grow(size) {
            return ptr::null_mut();
        }

        unsafe { (*self.head).alloc(size) }
    }
}

/// Create a new JscContext with a starting chunk of at least `initial_size` bytes.
#[unsafe(no_mangle)]
pub extern "C" fn __internal_jsc_context_new(initial_size: usize) -> *mut JscContext {
    unsafe {
        let context = os::reserve(mem::size_of::<JscContext>()).0 as *mut JscContext;

        if context.is_null() {
            return ptr::null_mut();
        }

        ptr::write(
            context,
            JscContext {
                head: ptr::null_mut(),
            },
        );

        if !(*context).init(initial_size.max(DEFAULT_CHUNK_SIZE)) {
            os::release(context as *mut u8, mem::size_of::<JscContext>()).ok();
            return ptr::null_mut();
        }
        context
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn __internal_jsc_context_alloc(
    context: *mut JscContext,
    size: usize,
) -> *mut ffi::c_void {
    if context.is_null() || size == 0 {
        return ptr::null_mut();
    }
    unsafe { (*context).alloc(size) as *mut ffi::c_void }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_align_up() {
        assert_eq!(align_up(0, 16), 0);
        assert_eq!(align_up(1, 16), 16);
    }
}
