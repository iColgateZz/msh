use std::ffi::c_int;
use std::io;

const WNOHANG: c_int = 1;

unsafe extern "C" {
    #[link_name = "fork"]
    fn c_fork() -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn _exit(status: c_int) -> !;
}

pub enum Fork {
    Parent(Child),
    Child,
}

pub struct Child(c_int);

pub fn fork() -> io::Result<Fork> {
    match unsafe { c_fork() } {
        -1 => Err(io::Error::last_os_error()),
        0 => Ok(Fork::Child),
        pid => Ok(Fork::Parent(Child(pid))),
    }
}

pub fn exit(status: i32) -> ! {
    unsafe { _exit(status) }
}

impl Child {
    pub fn wait(self) -> i32 {
        let mut status = 0;
        let failed = unsafe { waitpid(self.0, &mut status, 0) } == -1;
        i32::from(failed || status != 0)
    }

    pub fn is_finished(&self) -> bool {
        let mut status = 0;
        unsafe { waitpid(self.0, &mut status, WNOHANG) != 0 }
    }
}
