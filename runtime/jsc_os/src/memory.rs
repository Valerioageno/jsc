fn page_align(len: usize) -> usize {
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize };
    // Round up to the closest multiple of powers of 2
    (len + page_size - 1) & !(page_size - 1)
}

#[derive(Debug)]
pub enum ReserveError {
    MapFailed,
}

/// Reserve a page of memory of minimum the given length (length depends on the kernel)
pub fn reserve(len: usize) -> Result<(*mut u8, usize), ReserveError> {
    let aligned_len = page_align(len);
    unsafe {
        let pointer = libc::mmap(
            core::ptr::null_mut(),
            aligned_len,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1 as libc::c_int,
            0,
        );

        if pointer == libc::MAP_FAILED {
            Err(ReserveError::MapFailed)
        } else {
            Ok((pointer as *mut u8, aligned_len))
        }
    }
}

pub enum ReleaseError {
    MunmapFailed,
}

/// Release to the OS the memory region starting at `base` of length `len`.
///
/// # Safety
/// - `base` must be page-aligned
/// - `len` must be the page-aligned length
/// - The region must not be accessed after this call
pub unsafe fn release(base: *mut u8, len: usize) -> Result<(), ReleaseError> {
    unsafe {
        let result = libc::munmap(base as *mut libc::c_void, len);

        if result == 0 {
            Ok(())
        } else {
            Err(ReleaseError::MunmapFailed)
        }
    }
}
