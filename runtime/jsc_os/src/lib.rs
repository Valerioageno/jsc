#![no_std]

#[cfg(unix)]
pub mod os {
    use libc;

    /// Reserve a region of memory with the given length (bytes)
    /// by mapping a memory object to the current process' address space.
    pub fn reserve(len: usize) -> (*mut u8, usize) {
        unsafe {
            let pointer = libc::mmap(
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
            let result = libc::munmap(base as *mut libc::c_void, len);

            if result == 0 {
                Ok(())
            } else {
                Err(ReleaseError::MunmapFailed)
            }
        }
    }
}
