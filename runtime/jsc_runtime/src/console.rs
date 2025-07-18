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
            in(reg) &byte,
            out("rax") _,
            out("rdi") _,
            out("rsi") _,
            out("rdx") _,
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn console_log(mut n: i32) {
    let mut buf = [0u8; 12]; // Enough for i32::MIN with sign and newline.
    let mut i = buf.len();

    let neg = n < 0;
    if neg {
        n = n.wrapping_neg();
    }
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    } else {
        let mut num = n as u32;
        while num != 0 {
            i -= 1;
            buf[i] = b'0' + (num % 10) as u8;
            num /= 10;
        }
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }

    for &b in &buf[i..] {
        write_byte(b);
    }

    write_byte(b'\n');
}
