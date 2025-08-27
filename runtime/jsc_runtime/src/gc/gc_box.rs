use alloc::alloc::alloc;
use core::alloc::Layout;

pub trait ToUtf8Bytes {
    fn to_utf8_bytes(&self) -> ([u8; 12], usize);
}

impl ToUtf8Bytes for i32 {
    fn to_utf8_bytes(&self) -> ([u8; 12], usize) {
        let mut buf = [0u8; 12]; // Enough for i32::MIN with sign and newline.
        let mut i = buf.len();
        let mut n = *self;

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
        (buf, buf.len() - i)
    }
}

#[derive(Debug)]
struct Header {}

/// Garbage collector cell pointing to a Js
/// value.
#[derive(Debug)]
pub struct GCBox<T: ToUtf8Bytes> {
    _header: Header,
    value: T,
}

impl<T: ToUtf8Bytes> GCBox<T> {
    pub fn new(value: T) -> *mut Self {
        let layout = Layout::new::<GCBox<T>>();
        let ptr = unsafe { alloc(layout) as *mut GCBox<T> };

        if ptr.is_null() {
            Self::handle_allocation_error()
        }
        let header = Header {};
        unsafe {
            ptr.write(Self {
                _header: header,
                value,
            });
            ptr
        }
    }

    /// Returns the current value as slice of utf8 bytes.
    /// TODO: add support for all the types
    pub fn as_utf8_bytes(&self) -> ([u8; 12], usize) {
        self.value.to_utf8_bytes()
    }

    fn handle_allocation_error() {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::*;

    #[test]
    fn should_return_a_pointer() {
        let value = GCBox::new(5);

        let (buf, len) = unsafe { value.read().as_utf8_bytes() };

        assert_eq!("5", str::from_utf8(&buf[buf.len() - len..]).unwrap());
    }
}
