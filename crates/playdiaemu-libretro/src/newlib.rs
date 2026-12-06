//! Nintendo Switch builds (Switch 1 libnx, Switch 2 libounce): the core is
//! compiled for `aarch64-unknown-linux-gnu`, whose std expects a few glibc
//! functions that newlib does not have, or has with other numbers and layouts.
//! They are provided here on top of libnx / libounce. Only built with the
//! `libnx` or `libounce` feature.
//!
//! Neither image has an unwinder the glibc std can use, so a panic aborts
//! instead of being caught at the C ABI.

use std::ffi::c_void;
use std::os::raw::{c_char, c_int, c_long, c_uint};

extern "C" {
    fn __errno() -> *mut c_int;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn stat(path: *const c_char, buf: *mut NewlibStat) -> c_int;
    fn fstat(fd: c_int, buf: *mut NewlibStat) -> c_int;
    fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
    fn aligned_alloc(align: usize, size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn sched_yield() -> c_int;
    fn abort() -> !;
    fn randomGet(buf: *mut c_void, len: usize);
}

// glibc's numbers, which std uses, where newlib's differ.
const GLIBC_ENOSYS: c_int = 38;
const GLIBC_O_CREAT: c_int = 0o100;
const GLIBC_O_EXCL: c_int = 0o200;
const GLIBC_O_TRUNC: c_int = 0o1000;
const GLIBC_O_APPEND: c_int = 0o2000;
const NEWLIB_O_CREAT: c_int = 0x200;
const NEWLIB_O_EXCL: c_int = 0x800;
const NEWLIB_O_TRUNC: c_int = 0x400;
const NEWLIB_O_APPEND: c_int = 0x8;

// aarch64 syscall numbers std makes through syscall().
const SYS_FUTEX: c_long = 98;
const SYS_GETRANDOM: c_long = 278;
const FUTEX_WAKE: c_long = 1;

const MAP_ANONYMOUS: c_int = 0x20;
const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

/// newlib's `struct stat` in libounce (104 bytes).
#[repr(C)]
struct NewlibStat {
    dev: u16,
    ino: u16,
    mode: u32,
    nlink: u16,
    uid: u16,
    gid: u16,
    rdev: u16,
    size: i64,
    atime: [i64; 2],
    mtime: [i64; 2],
    ctime: [i64; 2],
    blksize: i64,
    blocks: i64,
    spare: [i64; 2],
}

/// glibc's aarch64 `struct stat64` (128 bytes), what std reads.
#[repr(C)]
struct GlibcStat64 {
    dev: u64,
    ino: u64,
    mode: u32,
    nlink: u32,
    uid: u32,
    gid: u32,
    rdev: u64,
    pad1: u64,
    size: i64,
    blksize: i32,
    pad2: i32,
    blocks: i64,
    atime: [i64; 2],
    mtime: [i64; 2],
    ctime: [i64; 2],
    unused: [i32; 2],
}

fn set_errno(value: c_int) {
    unsafe { *__errno() = value };
}

fn convert_stat(rc: c_int, from: &NewlibStat, to: *mut GlibcStat64) -> c_int {
    if rc == 0 {
        unsafe {
            to.write(GlibcStat64 {
                dev: u64::from(from.dev),
                ino: u64::from(from.ino),
                mode: from.mode,
                nlink: u32::from(from.nlink),
                uid: u32::from(from.uid),
                gid: u32::from(from.gid),
                rdev: u64::from(from.rdev),
                pad1: 0,
                size: from.size,
                blksize: from.blksize as i32,
                pad2: 0,
                blocks: from.blocks,
                atime: from.atime,
                mtime: from.mtime,
                ctime: from.ctime,
                unused: [0; 2],
            })
        };
    }
    rc
}

#[no_mangle]
unsafe extern "C" fn __errno_location() -> *mut c_int {
    __errno()
}

/// Variadic in C; on aarch64 Linux a variadic integer travels like a fixed one.
#[no_mangle]
unsafe extern "C" fn open64(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    let mut newlib = flags & 0o3; // access mode: the same numbers
    for (glibc, ours) in [
        (GLIBC_O_CREAT, NEWLIB_O_CREAT),
        (GLIBC_O_EXCL, NEWLIB_O_EXCL),
        (GLIBC_O_TRUNC, NEWLIB_O_TRUNC),
        (GLIBC_O_APPEND, NEWLIB_O_APPEND),
    ] {
        if flags & glibc != 0 {
            newlib |= ours;
        }
    }
    open(path, newlib, mode)
}

#[no_mangle]
unsafe extern "C" fn stat64(path: *const c_char, buf: *mut GlibcStat64) -> c_int {
    let mut st: NewlibStat = std::mem::zeroed();
    convert_stat(stat(path, &mut st), &st, buf)
}

#[no_mangle]
unsafe extern "C" fn fstat64(fd: c_int, buf: *mut GlibcStat64) -> c_int {
    let mut st: NewlibStat = std::mem::zeroed();
    convert_stat(fstat(fd, &mut st), &st, buf)
}

#[no_mangle]
unsafe extern "C" fn lseek64(fd: c_int, offset: i64, whence: c_int) -> i64 {
    lseek(fd, offset, whence)
}

/// Only anonymous memory (std's thread stack guards); no files are mapped.
#[no_mangle]
unsafe extern "C" fn mmap64(
    _addr: *mut c_void,
    len: usize,
    _prot: c_int,
    flags: c_int,
    _fd: c_int,
    _offset: i64,
) -> *mut c_void {
    if flags & MAP_ANONYMOUS == 0 {
        set_errno(GLIBC_ENOSYS);
        return MAP_FAILED;
    }
    let ptr = aligned_alloc(4096, len.div_ceil(4096) * 4096);
    if ptr.is_null() {
        return MAP_FAILED;
    }
    ptr.write_bytes(0, len);
    ptr
}

#[no_mangle]
unsafe extern "C" fn munmap(addr: *mut c_void, _len: usize) -> c_int {
    free(addr);
    0
}

/// newlib ships aligned_alloc but no posix_memalign, which std's allocator
/// calls. std always passes a power-of-two alignment >= sizeof(void *).
#[no_mangle]
unsafe extern "C" fn posix_memalign(memptr: *mut *mut c_void, align: usize, size: usize) -> c_int {
    let ptr = aligned_alloc(align, size);
    if ptr.is_null() {
        return 12; // ENOMEM
    }
    *memptr = ptr;
    0
}

#[no_mangle]
unsafe extern "C" fn getauxval(_kind: u64) -> u64 {
    0
}

/// getrandom (HashMap keys) from the console's random source; futex (std's
/// locks) by yielding, which a wait may always do spuriously; anything else
/// (statx) unsupported, so std falls back to the plain call.
#[no_mangle]
unsafe extern "C" fn syscall(number: c_long, a1: c_long, a2: c_long) -> c_long {
    match number {
        SYS_GETRANDOM => {
            randomGet(a1 as *mut c_void, a2 as usize);
            a2
        }
        SYS_FUTEX if a2 & 0x7f == FUTEX_WAKE => 0,
        SYS_FUTEX => {
            sched_yield();
            0
        }
        _ => {
            set_errno(GLIBC_ENOSYS);
            -1
        }
    }
}

#[no_mangle]
unsafe extern "C" fn getrandom(buf: *mut c_void, len: usize, _flags: c_uint) -> isize {
    randomGet(buf, len);
    len as isize
}

/// One process, and std only names its threads with it.
#[no_mangle]
unsafe extern "C" fn gettid() -> c_int {
    1
}

/// Unsupported, so std falls back to stat64/fstat64.
#[no_mangle]
unsafe extern "C" fn statx(
    _dirfd: c_int,
    _path: *const c_char,
    _flags: c_int,
    _mask: c_uint,
    _buf: *mut c_void,
) -> c_int {
    set_errno(GLIBC_ENOSYS);
    -1
}

/// std looks up its own frames only for backtraces and unwinding.
#[no_mangle]
unsafe extern "C" fn dl_iterate_phdr(_callback: *mut c_void, _data: *mut c_void) -> c_int {
    0
}

// The unwinder the glibc std wants: a panic that would unwind aborts.
#[no_mangle]
unsafe extern "C" fn _Unwind_RaiseException(_exception: *mut c_void) -> c_int {
    abort()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_Resume(_exception: *mut c_void) -> ! {
    abort()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_DeleteException(_exception: *mut c_void) {}

/// `_URC_END_OF_STACK`: no frames to report.
#[no_mangle]
unsafe extern "C" fn _Unwind_Backtrace(_trace: *mut c_void, _data: *mut c_void) -> c_int {
    5
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetIP(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetIPInfo(_context: *mut c_void, before: *mut c_int) -> usize {
    if !before.is_null() {
        *before = 0;
    }
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetLanguageSpecificData(_context: *mut c_void) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetRegionStart(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetDataRelBase(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetTextRelBase(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_SetGR(_context: *mut c_void, _index: c_int, _value: usize) {}

#[no_mangle]
unsafe extern "C" fn _Unwind_SetIP(_context: *mut c_void, _value: usize) {}
