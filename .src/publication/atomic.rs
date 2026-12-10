//! A file a surface reads a publisher's state from, written whole or not at
//! all: the publication, and the System Tests' history and activity beside
//! it ([`write_atomic`]).

use std::io::{self, Write};
use std::path::Path;

/// Write `contents` to `path` atomically: a sibling temporary file of this
/// process's own, flushed to the device, then a rename over the target. A
/// reader either sees the previous file or this one, never a torn write —
/// and never an empty one: the rename is journaled and the data is not, so
/// a hard stop between the write and the flush left a snapshot, a history
/// and an activity file of the right length and nothing but zeros in them,
/// and the prompt said unavailable for two days (2026-09-16). Every file a
/// surface reads a publisher's state from is written this way — the
/// publication, and the System Tests' history and activity beside it.
///
/// # Errors
///
/// Where the parent could not be created, or the file could not be written,
/// flushed or renamed.
pub fn write_atomic(path: &Path, contents: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Its own temporary file: two processes publishing to one path must not
    // write into each other's half-finished file.
    let temp = path.with_extension(format!("xmip.writing-{}", std::process::id()));
    let mut file = std::fs::File::create(&temp)?;
    file.write_all(contents.as_bytes())?;
    xcore::spent::on_sync(|| file.sync_all())?;
    drop(file);
    std::fs::rename(&temp, path)
}
