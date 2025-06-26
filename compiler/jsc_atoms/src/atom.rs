use core::fmt;
use std::borrow::Cow;

/// Clone-on-write string.
#[derive(Clone)]
pub struct Atom(hstr::Atom);

impl Atom {
    /// Creates a new [Atom] from a string.
    pub fn new<S>(s: S) -> Self
    where
        hstr::Atom: From<S>,
    {
        Atom(hstr::Atom::from(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\"", self.0)
    }
}

macro_rules! impl_from {
    ($T:ty) => {
        impl From<$T> for Atom {
            fn from(s: $T) -> Self {
                Atom::new(s)
            }
        }
    };
}

impl_from!(&str);
impl_from!(Cow<'_, str>);
