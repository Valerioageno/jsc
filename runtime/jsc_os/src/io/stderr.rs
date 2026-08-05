use crate::io::write::{LibCWriter, LIBC_STDERR};

pub fn write(msg: &str) -> core::fmt::Result {
    LibCWriter::new(LIBC_STDERR).write_str(msg)
}
