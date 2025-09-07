use std::ffi::CString;
use std::os::raw::c_char;

unsafe extern "C" {
    pub unsafe fn jsc_lld_link(argc: i32, argv: *const *const c_char) -> i32;
}

/// Call the LLD ELF linker via the C++ wrapper.
/// Example usage:
/// ```rs
/// use jsc_lld::call_lld;
///
/// let args = vec!["ld.lld", "--help"];
/// let result = call_lld(args);
/// ```
/// TODO: make the link working with buffer instead of temporary files
pub fn call_lld(args: Vec<&str>) -> i32 {
    // Convert Rust strings to CStrings
    let cstrs: Vec<CString> = args.iter().map(|&s| CString::new(s).unwrap()).collect();
    // Build a pointer array
    let mut ptrs: Vec<*const c_char> = cstrs.iter().map(|s| s.as_ptr()).collect();
    // Optionally, LLD expects argv[argc] == NULL; add null pointer
    ptrs.push(std::ptr::null());
    unsafe { jsc_lld_link((ptrs.len() - 1) as i32, ptrs.as_ptr()) }
}
