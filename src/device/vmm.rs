//! The five MemProcFS functions pulse needs, looked up in `vmm.dll` when it starts. They have kept
//! the same shape across MemProcFS 4 and 5, so pulse works with whichever `vmm.dll` the member's
//! other DMA tools already use, instead of demanding the newest one.

use std::ffi::{CString, c_char, c_int};
use std::path::Path;

use libloading::{Library, Symbol};

/// Physical memory, not a process.
const PID_PHYSICAL: u32 = u32::MAX;
const FLAG_NOCACHE: u64 = 0x0001;
const PHYSMEM_MAP_VERSION: u32 = 2;

type Initialize = unsafe extern "C" fn(c_int, *const *const c_char) -> usize;
type Close = unsafe extern "C" fn(usize);
type MemFree = unsafe extern "C" fn(usize);
type MemReadEx = unsafe extern "C" fn(usize, u32, u64, *mut u8, u32, *mut u32, u64) -> bool;
type GetPhysMem = unsafe extern "C" fn(usize, *mut *mut PhysMemMap) -> bool;

#[repr(C)]
struct PhysMemEntry {
    pa: u64,
    cb: u64,
}

#[repr(C)]
struct PhysMemMap {
    version: u32,
    _reserved1: [u32; 5],
    count: u32,
    _reserved2: u32,
    entries: [PhysMemEntry; 0],
}

pub struct Vmm {
    handle: usize,
    read: MemReadEx,
    // Keeps the DLL loaded for as long as the function pointers above are used.
    library: Library,
}

impl Vmm {
    pub fn open(dll: &Path, args: &[&str]) -> Result<Vmm, String> {
        // SAFETY: loading vmm.dll runs its DllMain; it is MemProcFS from the member's own folder.
        let library = unsafe { Library::new(dll) }.map_err(|e| format!("Could not load vmm.dll: {e}"))?;
        let initialize: Initialize = function(&library, b"VMMDLL_Initialize\0")?;
        let read: MemReadEx = function(&library, b"VMMDLL_MemReadEx\0")?;

        let owned: Vec<CString> =
            std::iter::once("").chain(args.iter().copied()).map(|arg| CString::new(arg).unwrap_or_default()).collect();
        let argv: Vec<*const c_char> = owned.iter().map(|arg| arg.as_ptr()).collect();
        // SAFETY: argv points at NUL-terminated strings that outlive the call.
        let handle = unsafe { initialize(argv.len() as c_int, argv.as_ptr()) };
        if handle == 0 {
            return Err("MemProcFS could not initialise the card".into());
        }
        Ok(Vmm { handle, read, library })
    }

    /// The target's physical memory map as (address, length) pairs.
    pub fn memory_map(&self) -> Result<Vec<(u64, u64)>, String> {
        let get: GetPhysMem = function(&self.library, b"VMMDLL_Map_GetPhysMem\0")?;
        let free: MemFree = function(&self.library, b"VMMDLL_MemFree\0")?;
        let mut map: *mut PhysMemMap = std::ptr::null_mut();
        // SAFETY: MemProcFS allocates the map and hands it back for VMMDLL_MemFree.
        unsafe {
            if !get(self.handle, &mut map) || map.is_null() {
                return Err("Could not read the target's memory map.".into());
            }
            let result = if (*map).version == PHYSMEM_MAP_VERSION {
                let entries = std::slice::from_raw_parts((*map).entries.as_ptr(), (*map).count as usize);
                Ok(entries.iter().map(|entry| (entry.pa, entry.cb)).collect())
            } else {
                Err(format!("This vmm.dll gives an unknown memory map (version {}).", (*map).version))
            };
            free(map as usize);
            result
        }
    }

    /// Reads physical memory past MemProcFS's cache. Returns how many bytes arrived.
    pub fn read(&self, address: u64, buffer: &mut [u8]) -> usize {
        let mut arrived = 0u32;
        let wanted = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        // SAFETY: buffer is valid for `wanted` bytes; MemProcFS writes at most that many.
        let ok = unsafe {
            (self.read)(self.handle, PID_PHYSICAL, address, buffer.as_mut_ptr(), wanted, &mut arrived, FLAG_NOCACHE)
        };
        if ok || arrived > 0 { arrived as usize } else { 0 }
    }
}

impl Drop for Vmm {
    fn drop(&mut self) {
        if let Ok(close) = function::<Close>(&self.library, b"VMMDLL_Close\0") {
            // SAFETY: the handle came from VMMDLL_Initialize and is closed once.
            unsafe { close(self.handle) };
        }
    }
}

fn function<T: Copy>(library: &Library, name: &[u8]) -> Result<T, String> {
    // SAFETY: each name is paired with its documented MemProcFS signature above.
    let symbol: Symbol<T> = unsafe { library.get(name) }
        .map_err(|_| format!("This vmm.dll has no {}.", String::from_utf8_lossy(&name[..name.len() - 1])))?;
    Ok(*symbol)
}
