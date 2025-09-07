// TODO: Add more detailed error handling
pub enum LinkError {
    GenericError,
}

pub fn link_elf(input: Vec<&str>) -> Result<(), LinkError> {
    match jsc_lld::call_lld(input) {
        0 => Ok(()),
        _ => Err(LinkError::GenericError),
    }
}
