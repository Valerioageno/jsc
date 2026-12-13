#[repr(u8)]
pub enum GcKind {
    Object = 0,
    String = 1,
}

/// NOTE: placeholder type for now
pub struct GcHeader {
    flags: u8,
    kind: GcKind,
    /// Used for alignemnt for now
    _reserved: u16,
    size: u32,
}

impl GcHeader {
    pub fn new(kind: GcKind, size: usize) -> Self {
        Self {
            flags: 0,
            kind,
            _reserved: 0,
            size: size as u32,
        }
    }
}
