use crate::io::write::{LIBC_STDERR, LibCWriter};

pub fn write(msg: &str) -> core::fmt::Result {
    LibCWriter::new(LIBC_STDERR).write_str(msg)
}
