pub fn exit(status: i32) -> ! {
    unsafe { libc::_exit(status) }
}
