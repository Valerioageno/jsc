use crate::io::write::{LibCWriter, LIBC_STDOUT};

pub fn write(msg: &str) -> core::fmt::Result {
    LibCWriter::new(LIBC_STDOUT).write_str(msg)
}
