//! Content files the host file system cannot open, read through the
//! frontend's VFS. On Android, RetroArch hands storage access framework
//! `content://` URIs to the core, and only its VFS can open them.

use std::ffi::{c_void, CString};
use std::io::{self, Read, Seek, SeekFrom};
use std::os::raw::{c_char, c_int, c_uint};
use std::path::Path;

use playdiaemu_core::{FileSource, HostFiles, ReadSeek};

use crate::callbacks;
use crate::constants::RETRO_ENVIRONMENT_GET_VFS_INTERFACE;

const RETRO_VFS_FILE_ACCESS_READ: c_uint = 1;
const RETRO_VFS_FILE_ACCESS_HINT_NONE: c_uint = 0;
const RETRO_VFS_SEEK_POSITION_START: c_int = 0;
const RETRO_VFS_SEEK_POSITION_CURRENT: c_int = 1;
const RETRO_VFS_SEEK_POSITION_END: c_int = 2;

#[repr(C)]
struct RetroVfsFileHandle {
    _private: [u8; 0],
}

type Handle = *mut RetroVfsFileHandle;

/// The start of `struct retro_vfs_interface` (version 1): only read here.
#[repr(C)]
struct RetroVfsInterface {
    get_path: Option<unsafe extern "C" fn(Handle) -> *const c_char>,
    open: Option<unsafe extern "C" fn(*const c_char, c_uint, c_uint) -> Handle>,
    close: Option<unsafe extern "C" fn(Handle) -> c_int>,
    size: Option<unsafe extern "C" fn(Handle) -> i64>,
    tell: Option<unsafe extern "C" fn(Handle) -> i64>,
    seek: Option<unsafe extern "C" fn(Handle, i64, c_int) -> i64>,
    read: Option<unsafe extern "C" fn(Handle, *mut c_void, u64) -> i64>,
}

#[repr(C)]
struct RetroVfsInterfaceInfo {
    required_interface_version: u32,
    iface: *const RetroVfsInterface,
}

fn interface() -> Option<&'static RetroVfsInterface> {
    let mut info = RetroVfsInterfaceInfo {
        required_interface_version: 1,
        iface: std::ptr::null(),
    };
    let data = &mut info as *mut RetroVfsInterfaceInfo as *mut c_void;
    if !callbacks::environment(RETRO_ENVIRONMENT_GET_VFS_INTERFACE, data) {
        return None;
    }
    // The frontend keeps the interface for the life of the core.
    unsafe { info.iface.as_ref() }
}

/// The host file system first; what it cannot open, the frontend's VFS.
pub struct ContentFiles {
    vfs: Option<&'static RetroVfsInterface>,
}

impl ContentFiles {
    pub fn new() -> Self {
        Self { vfs: interface() }
    }
}

impl Default for ContentFiles {
    fn default() -> Self {
        Self::new()
    }
}

impl FileSource for ContentFiles {
    fn open(&self, path: &Path) -> io::Result<Box<dyn ReadSeek>> {
        match HostFiles.open(path) {
            Ok(file) => Ok(file),
            Err(host_error) => match self.vfs {
                Some(vfs) => Ok(Box::new(VfsFile::open(vfs, path).ok_or(host_error)?)),
                None => Err(host_error),
            },
        }
    }
}

struct VfsFile {
    vfs: &'static RetroVfsInterface,
    handle: Handle,
}

impl VfsFile {
    fn open(vfs: &'static RetroVfsInterface, path: &Path) -> Option<Self> {
        let path = CString::new(path.to_str()?).ok()?;
        let open = vfs.open?;
        if vfs.read.is_none() || vfs.seek.is_none() || vfs.tell.is_none() {
            return None;
        }
        let (mode, hints) = (RETRO_VFS_FILE_ACCESS_READ, RETRO_VFS_FILE_ACCESS_HINT_NONE);
        let handle = unsafe { open(path.as_ptr(), mode, hints) };
        (!handle.is_null()).then_some(Self { vfs, handle })
    }
}

impl Read for VfsFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.vfs.read.expect("checked at open");
        let (ptr, len) = (buf.as_mut_ptr() as *mut c_void, buf.len() as u64);
        let n = unsafe { read(self.handle, ptr, len) };
        usize::try_from(n).map_err(|_| io::Error::other("VFS read failed"))
    }
}

impl Seek for VfsFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (offset, whence) = match pos {
            SeekFrom::Start(offset) => (offset as i64, RETRO_VFS_SEEK_POSITION_START),
            SeekFrom::Current(offset) => (offset, RETRO_VFS_SEEK_POSITION_CURRENT),
            SeekFrom::End(offset) => (offset, RETRO_VFS_SEEK_POSITION_END),
        };
        let seek = self.vfs.seek.expect("checked at open");
        let tell = self.vfs.tell.expect("checked at open");
        if unsafe { seek(self.handle, offset, whence) } < 0 {
            return Err(io::Error::other("VFS seek failed"));
        }
        // RetroArch's seek returns 0 on success, not the new position.
        let position = unsafe { tell(self.handle) };
        u64::try_from(position).map_err(|_| io::Error::other("VFS tell failed"))
    }
}

impl Drop for VfsFile {
    fn drop(&mut self) {
        if let Some(close) = self.vfs.close {
            unsafe { close(self.handle) };
        }
    }
}
