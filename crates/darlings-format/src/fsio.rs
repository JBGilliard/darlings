//! Atomic writes and the check before an overwrite (spec section 13).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest as _, Sha256};

use crate::error::{Error, Result};
use crate::names::TEMP_PREFIX;

/// The SHA-256 digest of the bytes of a file: the base version of section 13.2.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Digest([u8; 32]);

impl Digest {
    pub(crate) fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }
}

/// What an atomic write expects to find at the target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Expect {
    /// The file must not exist. Another device made it first if it does.
    Absent,
    /// The file must have these bytes, as when this program last read it.
    Digest(Digest),
}

fn temp_path(target: &Path) -> PathBuf {
    let random = ulid::Ulid::from_datetime(SystemTime::now()).random();
    let name = format!("{TEMP_PREFIX}{:016x}", random & 0xFFFF_FFFF_FFFF_FFFF);
    target.with_file_name(name)
}

/// Reads a file. A missing file gives `None`.
pub(crate) fn read_optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::io(path, error)),
    }
}

/// Writes a file as section 13.1 defines: a temporary file in the same folder,
/// a flush to the disk, a rename, and a flush of the folder.
///
/// Before the rename, the target is read again. If it does not match
/// `expect`, the write stops and the target is not changed (section 13.2).
/// `shown` is the path that errors carry.
pub(crate) fn write_atomic(
    target: &Path,
    shown: &Path,
    bytes: &[u8],
    expect: Expect,
) -> Result<()> {
    let temp = temp_path(target);
    let outcome = write_temp(&temp, bytes).and_then(|()| check_and_rename(&temp, target, expect));
    match outcome {
        Ok(()) => {}
        Err(failure) => {
            // The target is unchanged. A leftover temporary file is not.
            let _ = fs::remove_file(&temp);
            return Err(match failure {
                Failure::Io(error) => Error::io(shown, error),
                Failure::Changed => Error::ChangedOnDisk {
                    path: shown.to_owned(),
                },
                Failure::Exists => Error::AlreadyExists {
                    path: shown.to_owned(),
                },
            });
        }
    }
    if let Some(folder) = target.parent() {
        sync_folder(folder).map_err(|error| Error::io(shown, error))?;
    }
    Ok(())
}

enum Failure {
    Io(io::Error),
    Changed,
    Exists,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn write_temp(temp: &Path, bytes: &[u8]) -> std::result::Result<(), Failure> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn check_and_rename(
    temp: &Path,
    target: &Path,
    expect: Expect,
) -> std::result::Result<(), Failure> {
    match expect {
        Expect::Absent => {
            // A hard link fails if the target exists, in one operation.
            match fs::hard_link(temp, target) {
                Ok(()) => {
                    fs::remove_file(temp)?;
                    Ok(())
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(Failure::Exists),
                Err(_) => {
                    // The file system has no hard links. Check, then rename.
                    if target.exists() {
                        return Err(Failure::Exists);
                    }
                    fs::rename(temp, target)?;
                    Ok(())
                }
            }
        }
        Expect::Digest(base) => {
            let current = fs::read(target).map(|bytes| Digest::of(&bytes));
            match current {
                Ok(digest) if digest == base => {}
                Ok(_) => return Err(Failure::Changed),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    return Err(Failure::Changed);
                }
                Err(error) => return Err(Failure::Io(error)),
            }
            fs::rename(temp, target)?;
            Ok(())
        }
    }
}

/// Flushes a folder to the disk, where the platform allows it.
#[cfg(unix)]
pub(crate) fn sync_folder(folder: &Path) -> io::Result<()> {
    fs::File::open(folder)?.sync_all()
}

/// Windows has no call to flush a folder. The rename is the commit point.
#[cfg(not(unix))]
pub(crate) fn sync_folder(_folder: &Path) -> io::Result<()> {
    Ok(())
}

/// Makes a folder and the folders above it.
pub(crate) fn make_folder(path: &Path, shown: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|error| Error::io(shown, error))
}

/// Renames a file. The rename fails if the target exists, so a file of another
/// device is never replaced.
pub(crate) fn rename_new(from: &Path, to: &Path, shown: &Path) -> Result<()> {
    if to.exists() {
        return Err(Error::AlreadyExists {
            path: shown.to_owned(),
        });
    }
    fs::rename(from, to).map_err(|error| Error::io(shown, error))?;
    if let Some(folder) = to.parent() {
        sync_folder(folder).map_err(|error| Error::io(shown, error))?;
    }
    Ok(())
}

/// Removes a file. A missing file is not an error.
pub(crate) fn remove(path: &Path, shown: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Error::io(shown, error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_file_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("a.md");
        write_atomic(&target, Path::new("a.md"), b"one\n", Expect::Absent).expect("write");
        assert_eq!(fs::read(&target).expect("read"), b"one\n");
        let names: Vec<_> = fs::read_dir(dir.path()).expect("list").collect();
        assert_eq!(names.len(), 1);
    }

    #[test]
    fn create_fails_if_the_file_exists() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("a.md");
        fs::write(&target, b"other device").expect("seed");
        let error =
            write_atomic(&target, Path::new("a.md"), b"mine", Expect::Absent).expect_err("exists");
        assert!(matches!(error, Error::AlreadyExists { .. }));
        assert_eq!(fs::read(&target).expect("read"), b"other device");
        assert_eq!(fs::read_dir(dir.path()).expect("list").count(), 1);
    }

    #[test]
    fn replace_checks_the_base_version() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("a.md");
        fs::write(&target, b"base").expect("seed");
        let base = Expect::Digest(Digest::of(b"base"));
        write_atomic(&target, Path::new("a.md"), b"new", base).expect("same base");
        assert_eq!(fs::read(&target).expect("read"), b"new");
        let stale = write_atomic(&target, Path::new("a.md"), b"newer", base).expect_err("changed");
        assert!(matches!(stale, Error::ChangedOnDisk { .. }));
        assert_eq!(fs::read(&target).expect("read"), b"new");
        assert_eq!(fs::read_dir(dir.path()).expect("list").count(), 1);
    }

    #[test]
    fn replace_fails_if_the_file_was_deleted() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("a.md");
        let error = write_atomic(
            &target,
            Path::new("a.md"),
            b"x",
            Expect::Digest(Digest::of(b"base")),
        )
        .expect_err("missing");
        assert!(matches!(error, Error::ChangedOnDisk { .. }));
    }
}
