#[cfg(target_arch = "x86_64")]
pub fn exit(code: i32) -> ! {
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") 60,    // syscall number for exit
            in("rdi") code,  // exit code argument in rdi
            options(noreturn)
        );
    }
}
