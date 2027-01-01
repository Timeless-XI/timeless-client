//! Windows release builds carry the optional Keeper art and scores in the signed executable.
#[cfg(windows)]
#[path = "../meridian_files.rs"]
mod manifest;

#[cfg(windows)]
pub(crate) fn get(name: &str) -> Option<&'static [u8]> {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    type Handle = *mut c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FindResourceW(module: Handle, name: *const u16, kind: *const u16) -> Handle;
        fn SizeofResource(module: Handle, entry: Handle) -> u32;
        fn LoadResource(module: Handle, entry: Handle) -> Handle;
        fn LockResource(entry: Handle) -> *const u8;
    }
    let &(id, _, len) = manifest::FILES.iter().find(|e| e.1 == name)?;
    // SAFETY: integer IDs follow MAKEINTRESOURCEW. A null module selects this EXE.
    // Its read-only resource pages stay mapped for the lifetime of the process.
    unsafe {
        let entry = FindResourceW(null_mut(), id as usize as *const u16, 10usize as *const u16);
        if entry.is_null() || SizeofResource(null_mut(), entry) as usize != len {
            return None;
        }
        let handle = LoadResource(null_mut(), entry);
        if handle.is_null() { return None; }
        let data = LockResource(handle);
        if data.is_null() { return None; }
        Some(std::slice::from_raw_parts(data, len))
    }
}

#[cfg(not(windows))]
pub(crate) fn get(_: &str) -> Option<&'static [u8]> { None }

#[cfg(all(test, windows))]
#[test]
fn packaged_meridian_assets() {
    let Some(root) = option_env!("TIMELESS_MERIDIAN_DIR") else { return };
    for &(_, name, _) in manifest::FILES {
        assert_eq!(get(name), Some(std::fs::read(std::path::Path::new(root).join(name)).unwrap().as_slice()));
    }
}
