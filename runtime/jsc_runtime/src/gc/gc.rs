/// When called trigger the garbage collector to perform a safepoint poll.
/// Check if the garbage collector needs to run and if so, perform the free of the
/// unreachable heap objects.
#[unsafe(export_name = "gc.safepoint_poll")]
#[inline(never)]
pub extern "C" fn gc_safepoint_poll() {}
