use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn msh_glob(
        pattern: *const c_char,
        emit: extern "C" fn(*const c_char, *mut c_void),
        context: *mut c_void,
    );
}

extern "C" fn collect_match(path: *const c_char, context: *mut c_void) {
    let matches = unsafe { &mut *context.cast::<Vec<String>>() };
    let path = unsafe { CStr::from_ptr(path) };
    if let Ok(path) = path.to_str() {
        matches.push(path.to_string());
    }
}

pub fn expand(pattern: &str) -> Vec<String> {
    let mut matches = Vec::new();
    if let Ok(pattern) = CString::new(pattern) {
        unsafe {
            msh_glob(
                pattern.as_ptr(),
                collect_match,
                (&mut matches as *mut Vec<String>).cast(),
            )
        };
    }
    matches
}
