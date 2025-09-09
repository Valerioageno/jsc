use core::ffi::c_void;

use libc::{MAP_FAILED, SYS_mmap, SYS_munmap};

#[cfg(target_arch = "x86_64")]
pub unsafe fn mmap(
    addr: *mut c_void,
    length: usize,
    prot: i32,
    flags: i32,
    fd: i32,
    offset: i64,
) -> *mut c_void {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") SYS_mmap as i64,
            in("rdi") addr,
            in("rsi") length,
            in("rdx") prot,
            in("r10") flags,
            in("r8")  fd,
            in("r9")  offset,
            lateout("rax") ret,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack, preserves_flags),
        );
    }
    if ret < 0 {
        MAP_FAILED
    } else {
        ret as *mut c_void
    }
}

pub unsafe fn munmap(addr: *mut c_void, length: usize) -> i32 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") SYS_munmap as i64,
            in("rdi") addr,
            in("rsi") length,
            lateout("rax") ret,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack, preserves_flags),
        );
    }
    if ret < 0 { -(ret as i32) } else { 0 }
}
