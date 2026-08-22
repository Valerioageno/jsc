use crate::io::write::{LIBC_STDOUT, LibCWriter};

pub fn write(msg: &str) -> core::fmt::Result {
    LibCWriter::new(LIBC_STDOUT).write_str(msg)
}
