//! Native OS Open File dialog without external dependencies.

use std::path::PathBuf;

/// Opens a native file picker dialog and returns `Ok(Some(path))`, `Ok(None)` if cancelled,
/// or `Err("unsupported")` on non-Windows platforms.
#[cfg(windows)]
pub fn open_file_dialog() -> Result<Option<PathBuf>, String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: *mut core::ffi::c_void,
        h_instance: *mut core::ffi::c_void,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: isize,
        lpfn_hook: *const core::ffi::c_void,
        lp_template_name: *const u16,
        pv_reserved: *mut core::ffi::c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut core::ffi::c_void;
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    let filter: Vec<u16> = "All Files\0*.*\0\0".encode_utf16().collect();
    let title: Vec<u16> = "Open File — Data Environment\0".encode_utf16().collect();
    let mut file_buf = vec![0u16; 32_768];

    let mut ofn: OpenFileNameW = unsafe { core::mem::zeroed() };
    ofn.l_struct_size = core::mem::size_of::<OpenFileNameW>() as u32;
    ofn.hwnd_owner = unsafe { GetForegroundWindow() };
    ofn.lpstr_filter = filter.as_ptr();
    ofn.n_filter_index = 1;
    ofn.lpstr_file = file_buf.as_mut_ptr();
    ofn.n_max_file = file_buf.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return Ok(None);
    }

    let nul_pos = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let os_str = OsString::from_wide(&file_buf[..nul_pos]);
    Ok(Some(PathBuf::from(os_str)))
}

#[cfg(not(windows))]
pub fn open_file_dialog() -> Result<Option<PathBuf>, String> {
    Err("unsupported".into())
}
