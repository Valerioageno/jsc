use core::arch::asm;

/// Write a single byte to Unix stdout using the `write` syscall (fd 1).
fn write_byte(byte: u8) {
    unsafe {
        asm!(
            "mov rax, 1",         // syscall: sys_write
            "mov rdi, 1",         // fd: stdout
            "mov rsi, {0}",       // buf: &byte
            "mov rdx, 1",         // count: 1
            "syscall",
            in(reg) &byte as *const u8,
            out("rax") _,
            out("rdi") _,
            out("rsi") _,
            out("rdx") _,
        );
    }
}

/// Write a buffer to Unix stdout using the `write` syscall (fd 1).
fn write_bytes(buf: &[u8]) {
    for &b in buf {
        write_byte(b);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn console_log(mut n: i64) {
    let mut buf = [0u8; 21]; // 20 digits + optional '-'
    let mut i = buf.len();

    let neg = n < 0;
    if neg {
        n = -n;
    }

    if n == 0 {
        i -= 1;
        // Use pointer arithmetic instead of indexing!
        unsafe {
            *buf.as_mut_ptr().add(i) = b'0';
        }
    } else {
        while n != 0 {
            i -= 1;
            unsafe {
                *buf.as_mut_ptr().add(i) = b'0' + (n % 10) as u8;
            }
            n /= 10;
        }
    }
    if neg {
        i -= 1;
        unsafe {
            *buf.as_mut_ptr().add(i) = b'-';
        }
    }

    let ptr = buf.as_ptr();
    let len = buf.len();
    let n = len - 1;

    for j in 0..n {
        write_byte(unsafe { *ptr.add(i + j) });
    }
    write_byte(b'\n');
}

