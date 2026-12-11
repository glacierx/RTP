//! Platform dynamic loading (`dlopen` / `dlsym` on unix).
//!
//! A `Library` is never unloaded: it has no `Drop` and there is no `dlclose`. The vendor
//! trader libraries start background threads, and unloading their code under a live thread is
//! not safe, so the handle is deliberately kept until process exit.

use std::ffi::c_void;
use std::path::Path;
use std::ptr::NonNull;

#[cfg(unix)]
mod imp {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::NonNull;

    extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }

    /// Resolve every symbol at load time. `RTLD_LOCAL` (0) is the default, so two vendor
    /// libraries exporting the same names do not interpose on each other.
    const RTLD_NOW: c_int = 2;

    fn last_error() -> String {
        // SAFETY: dlerror returns null or a NUL-terminated string owned by the loader.
        unsafe {
            let e = dlerror();
            if e.is_null() {
                "unknown dlopen error".to_string()
            } else {
                CStr::from_ptr(e).to_string_lossy().into_owned()
            }
        }
    }

    pub fn open(path: &Path) -> Result<NonNull<c_void>, String> {
        let c = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| "path contains a NUL byte".to_string())?;
        // SAFETY: c is a valid NUL-terminated path; dlopen has no other preconditions.
        let h = unsafe { dlopen(c.as_ptr(), RTLD_NOW) };
        NonNull::new(h).ok_or_else(last_error)
    }

    pub fn symbol(handle: NonNull<c_void>, name_with_nul: &[u8]) -> Option<NonNull<c_void>> {
        let name = CStr::from_bytes_with_nul(name_with_nul).ok()?;
        // SAFETY: handle came from a successful dlopen and is never closed; name is NUL-terminated.
        NonNull::new(unsafe { dlsym(handle.as_ptr(), name.as_ptr()) })
    }
}

#[cfg(not(unix))]
mod imp {
    use std::ffi::c_void;
    use std::path::Path;
    use std::ptr::NonNull;

    pub fn open(_path: &Path) -> Result<NonNull<c_void>, String> {
        Err("rtpx dynload: this platform is not implemented yet".to_string())
    }

    pub fn symbol(_handle: NonNull<c_void>, _name_with_nul: &[u8]) -> Option<NonNull<c_void>> {
        None
    }
}

/// An opened vendor library. Never closed (see the module documentation).
pub struct Library {
    handle: NonNull<c_void>,
}

impl Library {
    /// Open `path` with all symbols resolved now and kept local to this library.
    pub fn open(path: &Path) -> Result<Library, String> {
        imp::open(path).map(|handle| Library { handle })
    }

    /// Address of the symbol `name_with_nul` (the name including its trailing NUL), if exported.
    pub fn symbol(&self, name_with_nul: &[u8]) -> Option<NonNull<c_void>> {
        imp::symbol(self.handle, name_with_nul)
    }
}
