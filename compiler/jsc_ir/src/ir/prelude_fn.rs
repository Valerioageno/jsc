/// Runtime functions the compiler calls by itself, with no matching call in
/// the JS source.
///
/// The signatures are defined by the `declare function` items of the prelude
/// source: this enum only holds the names used to look them up.
#[derive(Hash, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreludeFn {
    GetGlobalProto,
    AllocObject,
    SetObjectField,
}

impl PreludeFn {
    pub fn name(&self) -> &'static str {
        match self {
            Self::GetGlobalProto => "gc_get_global_object_proto",
            Self::AllocObject => "gc_alloc_object",
            Self::SetObjectField => "gc_add_key_value_to_obj",
        }
    }
}
