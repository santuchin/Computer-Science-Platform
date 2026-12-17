//! File module (`file`) — exposes top-level `content` and `metadata` functions over an [`Artifact`].

use csp_core::{
    Artifact, FormatDescriptor, FormatModule, FunctionDescriptor, JsonValue, ValueType,
};

/// Single key-label-value entry in a [`MetadataProjection`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataField {
    pub key: String,
    pub label: String,
    pub value: String,
}

/// Complete file metadata projection for an [`Artifact`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataProjection {
    pub fields: Vec<MetadataField>,
}

impl MetadataProjection {
    /// Serializes this projection into JSON for the Web IDE.
    pub fn to_json(&self) -> JsonValue {
        let fields_json = self
            .fields
            .iter()
            .map(|f| {
                JsonValue::Object(vec![
                    ("key".into(), JsonValue::Str(f.key.clone())),
                    ("label".into(), JsonValue::Str(f.label.clone())),
                    ("value".into(), JsonValue::Str(f.value.clone())),
                ])
            })
            .collect();

        JsonValue::Object(vec![
            ("fn".into(), JsonValue::Str("metadata".into())),
            ("fields".into(), JsonValue::Array(fields_json)),
        ])
    }
}

/// Evaluates an [`Artifact`]'s fundamental OS-provided metadata (no deduced or placeholder fields).
pub fn eval_metadata(artifact: &Artifact) -> MetadataProjection {
    let m = &artifact.metadata;
    let mut fields = vec![
        MetadataField {
            key: "name".into(),
            label: "Name".into(),
            value: artifact.name.clone(),
        },
        MetadataField {
            key: "size".into(),
            label: "Size".into(),
            value: format!("{} bytes", artifact.len()),
        },
    ];

    if let Some(attr) = m.file_attributes {
        fields.push(MetadataField {
            key: "file_attributes".into(),
            label: "File Attributes".into(),
            value: format_windows_attributes(attr),
        });
    }
    if let Some(ms) = m.creation_time_unix_ms {
        fields.push(MetadataField {
            key: "creation_time".into(),
            label: "Creation Time".into(),
            value: format_unix_ms_utc(ms),
        });
    }
    if let Some(ms) = m.last_write_time_unix_ms {
        fields.push(MetadataField {
            key: "last_write_time".into(),
            label: "Last Write Time".into(),
            value: format_unix_ms_utc(ms),
        });
    }
    if let Some(ms) = m.last_access_time_unix_ms {
        fields.push(MetadataField {
            key: "last_access_time".into(),
            label: "Last Access Time".into(),
            value: format_unix_ms_utc(ms),
        });
    }
    if let Some(serial) = m.volume_serial_number {
        fields.push(MetadataField {
            key: "volume_serial_number".into(),
            label: "Volume Serial Number".into(),
            value: format!("0x{serial:08X}"),
        });
    }
    if let Some(links) = m.number_of_links {
        fields.push(MetadataField {
            key: "number_of_links".into(),
            label: "Number of Links".into(),
            value: format!("{links}"),
        });
    }
    if let Some(idx) = m.file_index {
        fields.push(MetadataField {
            key: "file_index".into(),
            label: "File Index".into(),
            value: format!("0x{idx:016X}"),
        });
    }

    MetadataProjection { fields }
}

/// Decodes Win32 `FILE_ATTRIBUTE_*` bitflags alongside the raw hexadecimal mask.
pub fn format_windows_attributes(attr: u32) -> String {
    const FLAGS: &[(u32, &str)] = &[
        (0x0000_0001, "READONLY"),
        (0x0000_0002, "HIDDEN"),
        (0x0000_0004, "SYSTEM"),
        (0x0000_0010, "DIRECTORY"),
        (0x0000_0020, "ARCHIVE"),
        (0x0000_0040, "DEVICE"),
        (0x0000_0080, "NORMAL"),
        (0x0000_0100, "TEMPORARY"),
        (0x0000_0200, "SPARSE_FILE"),
        (0x0000_0400, "REPARSE_POINT"),
        (0x0000_0800, "COMPRESSED"),
        (0x0000_1000, "OFFLINE"),
        (0x0000_2000, "NOT_CONTENT_INDEXED"),
        (0x0000_4000, "ENCRYPTED"),
    ];

    let names: Vec<&str> = FLAGS
        .iter()
        .filter_map(|&(bit, name)| if attr & bit != 0 { Some(name) } else { None })
        .collect();

    if names.is_empty() {
        format!("0x{attr:08X}")
    } else {
        format!("0x{attr:08X} ({})", names.join(" | "))
    }
}

/// Formats milliseconds since Unix epoch as `YYYY-MM-DD HH:MM:SS UTC` using Howard Hinnant's civil calendar algorithm.
pub fn format_unix_ms_utc(ms: u64) -> String {
    let total_secs = (ms / 1000) as i64;
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);

    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };

    format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}:{second:02} UTC")
}

/// Format module descriptor for `file` (`content` + `metadata`).
pub struct FileFormatModule;

const FILE_FUNCTIONS: [FunctionDescriptor; 2] = [
    FunctionDescriptor {
        id: "content",
        module_id: "file",
        name: "Content",
        input_type: ValueType::Artifact,
        output_type: ValueType::Bytes,
        summary: "Expose the file's primary raw byte stream for format inspection.",
    },
    FunctionDescriptor {
        id: "metadata",
        module_id: "file",
        name: "Metadata",
        input_type: ValueType::Artifact,
        output_type: ValueType::View,
        summary: "Inspect fundamental OS-provided file metadata without deduced fields.",
    },
];

impl FormatModule for FileFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "file",
            name: "File",
            summary: "Top-level file layers separating raw content bytes from OS kernel metadata.",
            category: "file",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &FILE_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use csp_core::{FileMetadata, SourceKind};

    #[test]
    fn formats_unix_timestamps_and_windows_attributes() {
        assert_eq!(format_unix_ms_utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(
            format_unix_ms_utc(1_700_000_000_000),
            "2023-11-14 22:13:20 UTC"
        );
        assert_eq!(
            format_windows_attributes(0x0000_0021),
            "0x00000021 (READONLY | ARCHIVE)"
        );
    }

    #[test]
    fn emits_only_present_fundamental_os_metadata_without_deduced_fields() {
        let artifact = Artifact::with_metadata(
            "settings.json",
            SourceKind::LocalFile("settings.json".into()),
            b"{}".to_vec(),
            FileMetadata {
                file_attributes: Some(0x20),
                creation_time_unix_ms: Some(1_700_000_000_000),
                last_write_time_unix_ms: Some(1_700_000_000_000),
                last_access_time_unix_ms: None,
                volume_serial_number: Some(0x1234_ABCD),
                number_of_links: Some(1),
                file_index: Some(0x0001_0000_0000_0042),
            },
        );
        let proj = eval_metadata(&artifact);
        let keys: Vec<&str> = proj.fields.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(
            keys,
            vec![
                "name",
                "size",
                "file_attributes",
                "creation_time",
                "last_write_time",
                "volume_serial_number",
                "number_of_links",
                "file_index"
            ]
        );
        assert!(!keys.contains(&"extension"));
        assert!(!keys.contains(&"mime_type"));
        assert!(!keys.contains(&"line_ending_hint"));
    }
}
