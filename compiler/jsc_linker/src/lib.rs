pub enum LinkError {}

pub fn link_elf(input: Vec<&str>) -> Result<(), LinkError> {
    jsc_lld::call_lld(input);

    Ok(())
}
