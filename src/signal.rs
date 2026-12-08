use std::ffi::c_int;

const SIGINT: c_int = 2;

unsafe extern "C" {
    fn signal(signal: c_int, handler: extern "C" fn(c_int)) -> usize;
}

extern "C" fn ignore(_: c_int) {}

pub fn survive_interrupts() {
    unsafe { signal(SIGINT, ignore) };
}
