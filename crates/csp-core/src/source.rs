//! Source and artifact abstractions for Data Environment.

use std::path::Path;

/// Fundamental OS-provided file metadata (no deduced extension, MIME type, or content hints).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileMetadata {
    pub file_attributes: Option<u32>,
    pub creation_time_unix_ms: Option<u64>,
    pub last_write_time_unix_ms: Option<u64>,
    pub last_access_time_unix_ms: Option<u64>,
    pub volume_serial_number: Option<u32>,
    pub number_of_links: Option<u32>,
    pub file_index: Option<u64>,
}

/// Converts a [`std::time::SystemTime`] to milliseconds since Unix epoch when representable.
pub fn system_time_to_unix_ms(t: std::time::SystemTime) -> Option<u64> {
    t.duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
}

/// Reads fundamental OS-level file metadata for `path`.
#[cfg(windows)]
pub fn read_os_metadata_for_path(path: &Path) -> std::io::Result<FileMetadata> {
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FileTime {
        low_date_time: u32,
        high_date_time: u32,
    }

    #[repr(C)]
    struct ByHandleFileInformation {
        dw_file_attributes: u32,
        ft_creation_time: FileTime,
        ft_last_access_time: FileTime,
        ft_last_write_time: FileTime,
        dw_volume_serial_number: u32,
        n_file_size_high: u32,
        n_file_size_low: u32,
        n_number_of_links: u32,
        n_file_index_high: u32,
        n_file_index_low: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetFileInformationByHandle(
            h_file: *mut core::ffi::c_void,
            lp_file_information: *mut ByHandleFileInformation,
        ) -> i32;
    }

    let file = std::fs::File::open(path)?;
    let mut info: ByHandleFileInformation = unsafe { core::mem::zeroed() };
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }

    let file_index = (u64::from(info.n_file_index_high) << 32) | u64::from(info.n_file_index_low);

    Ok(FileMetadata {
        file_attributes: Some(info.dw_file_attributes),
        creation_time_unix_ms: filetime_to_unix_ms(
            info.ft_creation_time.low_date_time,
            info.ft_creation_time.high_date_time,
        ),
        last_write_time_unix_ms: filetime_to_unix_ms(
            info.ft_last_write_time.low_date_time,
            info.ft_last_write_time.high_date_time,
        ),
        last_access_time_unix_ms: filetime_to_unix_ms(
            info.ft_last_access_time.low_date_time,
            info.ft_last_access_time.high_date_time,
        ),
        volume_serial_number: Some(info.dw_volume_serial_number),
        number_of_links: Some(info.n_number_of_links),
        file_index: Some(file_index),
    })
}

/// Reads fundamental OS-level file metadata for `path` on non-Windows platforms.
#[cfg(not(windows))]
pub fn read_os_metadata_for_path(path: &Path) -> std::io::Result<FileMetadata> {
    let meta = std::fs::metadata(path)?;
    Ok(FileMetadata {
        file_attributes: None,
        creation_time_unix_ms: meta.created().ok().and_then(system_time_to_unix_ms),
        last_write_time_unix_ms: meta.modified().ok().and_then(system_time_to_unix_ms),
        last_access_time_unix_ms: meta.accessed().ok().and_then(system_time_to_unix_ms),
        volume_serial_number: None,
        number_of_links: None,
        file_index: None,
    })
}

/// Converts a Win32 `FILETIME` (100-ns intervals since 1601-01-01 UTC) to Unix epoch ms.
pub fn filetime_to_unix_ms(low: u32, high: u32) -> Option<u64> {
    const EPOCH_DIFF_TICKS: u64 = 116_444_736_000_000_000;
    let ticks = (u64::from(high) << 32) | u64::from(low);
    if ticks == 0 || ticks < EPOCH_DIFF_TICKS {
        return None;
    }
    Some((ticks - EPOCH_DIFF_TICKS) / 10_000)
}

/// Describes where an [`Artifact`] originated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    /// Embedded sample bundled with the platform.
    Sample,
    /// Loaded from a local filesystem path.
    LocalFile(String),
    /// Uploaded directly via the Web IDE.
    Uploaded(String),
    /// Created or transformed in memory.
    InMemory(String),
}

impl SourceKind {
    /// Returns a machine-readable label for the source kind.
    pub fn kind_label(&self) -> &'static str {
        match self {
            Self::Sample => "sample",
            Self::LocalFile(_) => "local_file",
            Self::Uploaded(_) => "uploaded",
            Self::InMemory(_) => "in_memory",
        }
    }

    /// Returns the optional detail string (path or origin name).
    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Sample => None,
            Self::LocalFile(p) | Self::Uploaded(p) | Self::InMemory(p) => Some(p.as_str()),
        }
    }
}

/// Raw encoded bytes paired with source and fundamental OS file metadata.
#[derive(Debug, Clone)]
pub struct Artifact {
    pub name: String,
    pub source: SourceKind,
    pub bytes: Vec<u8>,
    pub metadata: FileMetadata,
}

impl Artifact {
    /// Creates a new artifact from a name, source kind, and raw bytes.
    pub fn new(name: impl Into<String>, source: SourceKind, bytes: Vec<u8>) -> Self {
        Self::with_metadata(name, source, bytes, FileMetadata::default())
    }

    /// Creates a new artifact with explicit [`FileMetadata`].
    pub fn with_metadata(
        name: impl Into<String>,
        source: SourceKind,
        bytes: Vec<u8>,
        metadata: FileMetadata,
    ) -> Self {
        Self {
            name: name.into(),
            source,
            bytes,
            metadata,
        }
    }

    /// Returns the total byte length.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns `true` when the artifact contains zero bytes.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_windows_filetime_to_unix_ms() {
        // 1970-01-01 00:00:00 UTC in 100-ns ticks since 1601-01-01
        let epoch_ticks: u64 = 116_444_736_000_000_000;
        let low = epoch_ticks as u32;
        let high = (epoch_ticks >> 32) as u32;
        assert_eq!(filetime_to_unix_ms(low, high), Some(0));
        assert_eq!(filetime_to_unix_ms(0, 0), None);
    }

    #[test]
    fn reads_os_metadata_for_existing_cargo_toml() {
        let path = Path::new("Cargo.toml");
        if path.exists() {
            let meta = read_os_metadata_for_path(path).expect("metadata readable");
            assert!(meta.last_write_time_unix_ms.is_some());
            #[cfg(windows)]
            {
                assert!(meta.file_attributes.is_some());
                assert!(meta.volume_serial_number.is_some());
                assert!(meta.number_of_links.is_some());
                assert!(meta.file_index.is_some());
            }
        }
    }
}
