use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::utilities::json_utilities::write_text_file_atomic;
use crate::utilities::time_utilities::format_timestamp_utc;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "pylot-utils-{name}-{}-{nanos}-{counter}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn format_timestamp_utc_formats_iso_8601() {
    assert_eq!(format_timestamp_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_timestamp_utc(1_700_000_000), "2023-11-14T22:13:20Z");
    assert_eq!(format_timestamp_utc(1_709_164_800), "2024-02-29T00:00:00Z");
}

#[test]
fn atomic_write_overwrites_and_leaves_no_temp_files() {
    let dir = temp_dir("atomic");
    let target = dir.join("nested").join("data.json");

    write_text_file_atomic(&target, "first").expect("first write");
    assert_eq!(fs::read_to_string(&target).expect("read first"), "first");

    write_text_file_atomic(&target, "second").expect("second write");
    assert_eq!(fs::read_to_string(&target).expect("read second"), "second");

    let entries: Vec<String> = fs::read_dir(target.parent().expect("parent"))
        .expect("read dir")
        .map(|entry| entry.expect("entry").file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(entries, vec!["data.json".to_string()]);

    let _ = fs::remove_dir_all(dir);
}
