//! OS-backed exclusive file lock used for compiler publication.
//!
//! # Lock-resource identity policy
//!
//! A destination `D` is protected by the sidecar resource `.<name>.ec-lock`
//! created next to the canonical destination path. The lock is held by an open
//! file handle for the lifetime of [`FileLock`]; the operating system releases
//! it on normal drop or on process termination. File age, modification time and
//! recorded process identifiers are therefore never used to decide ownership.
//!
//! The resource is never unlinked and never truncated by this crate. Unlinking a
//! lock path that another contender may already have opened creates a second
//! inode for the same name, and two processes can then hold "the" lock at the
//! same time.
//!
//! Acquisition binds the lock to the filesystem object it actually opened
//! ([`LockIdentity`]). Callers re-verify that binding immediately before they
//! publish: if the pathname no longer refers to the locked object, the lock is
//! no longer authoritative and publication must be refused.
//!
//! On Unix `flock` is advisory, so replacement or deletion of the lock path by
//! an unrelated process can be detected but not prevented. On Windows the
//! handle is opened without `FILE_SHARE_DELETE`, so the operating system refuses
//! deletion, rename and re-pointing of the resource while the lock is held.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Stable identity of one filesystem object (device/inode on Unix, volume/file
/// index on Windows). Two paths that report the same identity are the same
/// resource, whatever their spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockIdentity {
    device: u64,
    object: u64,
}

impl LockIdentity {
    fn of(metadata: &fs::Metadata) -> io::Result<Self> {
        identity_of(metadata)
    }
}

fn identity_of(metadata: &fs::Metadata) -> io::Result<LockIdentity> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(LockIdentity {
            device: metadata.dev(),
            object: metadata.ino(),
        })
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        match (metadata.volume_serial_number(), metadata.file_index()) {
            (Some(device), Some(object)) => Ok(LockIdentity {
                device: device.into(),
                object,
            }),
            _ => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "filesystem does not expose a stable file identity",
            )),
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = metadata;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "stable file identity is not available on this platform",
        ))
    }
}

#[derive(Debug)]
pub struct FileLock {
    file: File,
    path: PathBuf,
    identity: LockIdentity,
}

impl FileLock {
    /// Open/create `path` and acquire an exclusive non-blocking OS lock.
    ///
    /// Returns `WouldBlock` when another live process holds the lock. The lock
    /// path is never removed or stolen by this API, and its contents are never
    /// truncated before the lock is held.
    pub fn acquire(path: &Path) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Omitting FILE_SHARE_DELETE makes the operating system refuse to
            // delete, rename or re-point the lock resource while this handle is
            // open, which is the Windows equivalent of a non-replaceable lock
            // inode. Read/write sharing stays enabled so ordinary attribute
            // queries (and the identity re-check below) keep working.
            const FILE_SHARE_READ: u32 = 0x0000_0001;
            const FILE_SHARE_WRITE: u32 = 0x0000_0002;
            options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
        }
        let file = options.open(path)?;
        acquire_os_lock(&file)?;
        let identity = LockIdentity::of(&file.metadata()?)?;
        // The pathname may already refer to a different object (replaced
        // between `open` and `flock`). Refuse instead of publishing behind a
        // stale identity.
        let observed = fs::metadata(path).map_err(|error| {
            let _ = release_os_lock(&file);
            error
        })?;
        let observed = LockIdentity::of(&observed).map_err(|error| {
            let _ = release_os_lock(&file);
            error
        })?;
        if observed != identity {
            let _ = release_os_lock(&file);
            return Err(io::Error::other(
                "lock resource was replaced while it was being acquired",
            ));
        }
        Ok(Self {
            file,
            path: path.to_path_buf(),
            identity,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Confirm that the pathname still refers to the locked object.
    ///
    /// Publication is only safe while this returns `Ok`. A mismatch means the
    /// lock resource was unlinked, replaced or re-pointed by another process;
    /// the OS lock still exists, but it no longer protects the published path.
    pub fn verify(&self) -> io::Result<()> {
        let observed = fs::metadata(&self.path)?;
        if LockIdentity::of(&observed)? != self.identity {
            return Err(io::Error::other(format!(
                "lock resource `{}` no longer refers to the locked object",
                self.path.display()
            )));
        }
        Ok(())
    }

    /// Identity bound at acquisition, for diagnostics and tests.
    pub fn identity(&self) -> LockIdentity {
        self.identity
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = release_os_lock(&self.file);
    }
}

#[cfg(unix)]
fn acquire_os_lock(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn flock(fd: std::ffi::c_int, operation: std::ffi::c_int) -> std::ffi::c_int;
    }
    const LOCK_EX: std::ffi::c_int = 2;
    const LOCK_NB: std::ffi::c_int = 4;
    let result = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
fn release_os_lock(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn flock(fd: std::ffi::c_int, operation: std::ffi::c_int) -> std::ffi::c_int;
    }
    const LOCK_UN: std::ffi::c_int = 8;
    let result = unsafe { flock(file.as_raw_fd(), LOCK_UN) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(windows)]
#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    event: *mut std::ffi::c_void,
}

#[cfg(windows)]
fn acquire_os_lock(file: &File) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    extern "system" {
        fn LockFileEx(
            handle: *mut std::ffi::c_void,
            flags: u32,
            reserved: u32,
            bytes_low: u32,
            bytes_high: u32,
            overlapped: *mut Overlapped,
        ) -> i32;
    }
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
    let mut overlapped = Overlapped {
        internal: 0,
        internal_high: 0,
        offset: 0,
        offset_high: 0,
        event: std::ptr::null_mut(),
    };
    let result = unsafe {
        LockFileEx(
            file.as_raw_handle(),
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
            0,
            1,
            0,
            &mut overlapped,
        )
    };
    if result != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(windows)]
fn release_os_lock(file: &File) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    extern "system" {
        fn UnlockFileEx(
            handle: *mut std::ffi::c_void,
            reserved: u32,
            bytes_low: u32,
            bytes_high: u32,
            overlapped: *mut Overlapped,
        ) -> i32;
    }
    let mut overlapped = Overlapped {
        internal: 0,
        internal_high: 0,
        offset: 0,
        offset_high: 0,
        event: std::ptr::null_mut(),
    };
    let result = unsafe { UnlockFileEx(file.as_raw_handle(), 0, 1, 0, &mut overlapped) };
    if result != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
