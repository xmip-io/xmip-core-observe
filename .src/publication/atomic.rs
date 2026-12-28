//! A file a surface reads a publisher's state from, written whole or not at
//! all: the publication, and the System Tests' history and activity beside
//! it ([`write_atomic`]).

use std::io;
use std::path::Path;

/// `contents` written to `path` whole, in place of what was there, by the
/// one writer of a file replaced whole (`file::whole`): a reader sees the
/// previous file or this one, never a torn or an empty one, and what was
/// answered as written is there after the machine stops. Every file a
/// surface reads a publisher's state from is written this way.
///
/// # Errors
///
/// Where the parent could not be created, or the file could not be written,
/// synced or renamed; the previous file is there still.
pub fn write_atomic(path: &Path, contents: &str) -> io::Result<()> {
    file::whole::replace(path, contents.as_bytes(), |sync| {
        xcore::spent::on_sync(sync)
    })
}
