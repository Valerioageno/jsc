// This libc binding is heavily inspired by https://github.com/mmastrac/rust-libc-print

pub const LIBC_NEWLINE: &str = "\n";
pub const LIBC_STDOUT: i32 = 1;
pub const LIBC_STDERR: i32 = 2;

unsafe fn libc_write(handle: i32, bytes: &[u8]) -> Option<usize> {
    usize::try_from(unsafe { libc::write(handle as _, bytes.as_ptr() as _, bytes.len() as _) }).ok()
}

#[inline]
pub fn libc_write_all(handle: i32, msg: &str) -> core::fmt::Result {
    let msg = msg.as_bytes();
    let mut written = 0;

    while written < msg.len() {
        match unsafe { libc_write(handle, &msg[written..]) } {
            // Ignore errors
            None | Some(0) => break,
            Some(res) => written += res,
        }
    }
    Ok(())
}

pub struct LibCWriter(i32);

impl LibCWriter {
    #[inline]
    pub fn new(handle: i32) -> Self {
        Self(handle)
    }

    #[inline]
    pub fn write_str(&mut self, s: &str) -> core::fmt::Result {
        libc_write_all(self.0, s)
    }

    #[inline]
    pub fn write_nl(&mut self) -> core::fmt::Result {
        libc_write_all(self.0, LIBC_NEWLINE)
    }
}

impl core::fmt::Write for LibCWriter {
    #[inline]
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        libc_write_all(self.0, s)
    }
}
