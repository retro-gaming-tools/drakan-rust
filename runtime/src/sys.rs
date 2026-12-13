//! The parts of the runtime that differ between Linux and Windows.

use std::ffi::{c_void, CString};

pub type Pointer = *mut c_void;

/// Guest addresses are 32 bits, so all of them are set aside.
const MEMORY_SIZE: usize = 1 << 32;
/// Address space right after guest memory that nothing may use: a copy or fill that
/// starts in guest memory with a 32-bit size can't get past it, so it faults at once
/// instead of writing over whatever lies next. The game thread's own host heap did:
/// glibc maps it first, 64 MiB-aligned, and guest memory went right below it, so a
/// guest write past 4 GiB zeroed the runtime's data (Drakan, 2026-11-30 to 12-12: the
/// music thread found its state gone and crashed at 0x18 while a level loaded).
/// Reserved only, so it costs no memory.
const GUARD_SIZE: usize = 1 << 32;
/// The guest addresses that fault, as Windows keeps its first 64 KiB unmapped.
const NULL_PAGE: usize = 0x1_0000;

#[cfg(unix)]
mod os {
    use super::*;

    const LIBRARIES: [&str; 3] = ["./libSDL3.so.0", "libSDL3.so.0", "libSDL3.so"];

    pub fn open_sdl() -> Pointer {
        for name in LIBRARIES {
            let text = CString::new(name).unwrap();
            let library = unsafe { libc::dlopen(text.as_ptr(), libc::RTLD_NOW) };
            if !library.is_null() {
                return library;
            }
        }
        std::ptr::null_mut()
    }

    pub fn symbol(library: Pointer, name: &str) -> Pointer {
        let text = CString::new(name).unwrap();
        unsafe { libc::dlsym(library, text.as_ptr()) }
    }

    static BASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// Where the game last called the runtime from, for a crash report.
    pub static LAST_CALLER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// The program's log, opened ahead, so that a crash report reaches the player's log
    /// file too: the handler may not open or allocate. -1 until the log has begun.
    static CRASH_LOG: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

    pub fn crash_log(file: std::fs::File) {
        use std::os::fd::IntoRawFd;
        let old = CRASH_LOG.swap(file.into_raw_fd(), std::sync::atomic::Ordering::Relaxed);
        if old >= 0 {
            unsafe { libc::close(old) };
        }
    }

    /// Makes guest addresses below NULL_PAGE fault, as Windows does: a game that writes
    /// through the NULL of a failed allocation crashes at once with a report, instead of
    /// zeroing its own memory from address 0 and hanging (Drakan, loading a save of
    /// another version, 2026-12-12). Only for the game, not for unit tests that use
    /// low addresses.
    pub fn protect_null_page(memory: *mut u8) {
        let done = unsafe { libc::mprotect(memory as *mut c_void, NULL_PAGE, libc::PROT_NONE) };
        assert!(done == 0, "couldn't protect the start of the game's memory");
    }

    /// A crash in the runtime itself says where, instead of only
    /// "Segmentation fault": the address, as a guest address when it's in
    /// the game's memory, and the host's call stack.
    extern "C" fn report_fault(_signal: i32, info: *mut libc::siginfo_t, context: *mut c_void) {
        // Only raw writes: nothing here may allocate or take a lock.
        fn hex(text: &mut [u8; 18], value: usize) -> &[u8] {
            text[0] = b'0';
            text[1] = b'x';
            for index in 0..16 {
                let digit = (value >> ((15 - index) * 4)) & 15;
                text[2 + index] = b"0123456789abcdef"[digit];
            }
            &text[..]
        }
        let log = CRASH_LOG.load(std::sync::atomic::Ordering::Relaxed);
        let write = |bytes: &[u8]| unsafe {
            libc::write(2, bytes.as_ptr() as *const c_void, bytes.len());
            if log >= 0 {
                libc::write(log, bytes.as_ptr() as *const c_void, bytes.len());
            }
        };
        let address = unsafe { (*info).si_addr() } as usize;
        let base = BASE.load(std::sync::atomic::Ordering::Relaxed);
        let mut text = [0u8; 18];
        write(b"the runtime crashed: bad memory access at ");
        write(hex(&mut text, address));
        write(b", guest memory starts at ");
        write(hex(&mut text, base));
        write(b"\nthe game last called the runtime from ");
        write(hex(&mut text, LAST_CALLER.load(std::sync::atomic::Ordering::Relaxed)));
        write(b"\n");
        if base != 0 && (base + MEMORY_SIZE..base + MEMORY_SIZE + GUARD_SIZE).contains(&address) {
            write(b"that is past the end of guest memory, by ");
            write(hex(&mut text, address - base - MEMORY_SIZE));
            write(b" bytes: a guest copy or fill ran over 4 GiB\n");
        }
        if base != 0 && (base..base + NULL_PAGE).contains(&address) {
            write(b"that is guest address ");
            write(hex(&mut text, address - base));
            write(b": the game used a NULL pointer, such as from an allocation the runtime refused (see the heap: line above)\n");
        }
        // Which thread faulted, and in which code. The last caller above is only where the
        // game's thread was: Drakan's crash while loading (2026-11 to 12) named a call that
        // can't fault there, so it came from another thread or a damaged host heap.
        let mut name = [0u8; 17];
        unsafe { libc::prctl(libc::PR_GET_NAME, name.as_mut_ptr()) };
        let length = name.iter().position(|&byte| byte == 0).unwrap_or(16);
        write(b"in thread ");
        write(&name[..length]);
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            let c_text = |pointer: *const std::ffi::c_char| unsafe { std::slice::from_raw_parts(pointer as *const u8, libc::strlen(pointer)) };
            let registers = unsafe { (*(context as *const libc::ucontext_t)).uc_mcontext.gregs };
            let at = registers[libc::REG_RIP as usize] as usize;
            write(b", at ");
            write(hex(&mut text, at));
            // The stack pointer beside a few registers shows whether a bad pointer came
            // from the thread's own stack or from the heap.
            for (label, register) in [(&b" rsp "[..], libc::REG_RSP), (b" rbx ", libc::REG_RBX), (b" rbp ", libc::REG_RBP), (b" r15 ", libc::REG_R15)] {
                write(label);
                write(hex(&mut text, registers[register as usize] as usize));
            }
            let mut found: libc::Dl_info = unsafe { std::mem::zeroed() };
            if unsafe { libc::dladdr(at as *const c_void, &mut found) } != 0 && !found.dli_fname.is_null() {
                write(b" in ");
                write(c_text(found.dli_fname));
                write(b" +");
                write(hex(&mut text, at - found.dli_fbase as usize));
                if !found.dli_sname.is_null() {
                    write(b" (");
                    write(c_text(found.dli_sname));
                    write(b")");
                }
            }
        }
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        let _ = context;
        write(b"\n");
        unsafe { libc::_exit(139) };
    }

    /// Also called once OpenGL is up: Mesa's llvmpipe can put in its own
    /// handlers, which only print "Segmentation fault".
    pub fn catch_faults() {
        const ALTERNATE_STACK: usize = 1 << 20;
        unsafe {
            // Its own stack, so that a stack overflow is reported too.
            let stack = libc::mmap(std::ptr::null_mut(), ALTERNATE_STACK, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
            let alternate = libc::stack_t { ss_sp: stack, ss_flags: 0, ss_size: ALTERNATE_STACK };
            libc::sigaltstack(&alternate, std::ptr::null_mut());
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = report_fault as usize;
            action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
            libc::sigaction(libc::SIGSEGV, &action, std::ptr::null_mut());
            libc::sigaction(libc::SIGBUS, &action, std::ptr::null_mut());
        }
    }

    pub fn reserve_memory() -> *mut u8 {
        let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE;
        // Guest memory and the guard after it in one mapping, so nothing else can be put
        // between them; then the guard loses all access.
        let memory = unsafe { libc::mmap(std::ptr::null_mut(), MEMORY_SIZE + GUARD_SIZE, libc::PROT_READ | libc::PROT_WRITE, flags, -1, 0) };
        assert!(memory != libc::MAP_FAILED, "couldn't reserve the game's memory");
        let guarded = unsafe { libc::mprotect((memory as *mut u8).add(MEMORY_SIZE) as *mut c_void, GUARD_SIZE, libc::PROT_NONE) };
        assert!(guarded == 0, "couldn't protect the end of the game's memory");
        BASE.store(memory as usize, std::sync::atomic::Ordering::Relaxed);
        catch_faults();
        memory as *mut u8
    }

    pub fn free_space(folder: &std::path::Path) -> Option<u64> {
        use std::os::unix::ffi::OsStrExt;
        let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
        let mut state: libc::statvfs = unsafe { std::mem::zeroed() };
        (unsafe { libc::statvfs(path.as_ptr(), &mut state) } == 0).then(|| state.f_bavail as u64 * state.f_frsize as u64)
    }
}

#[cfg(windows)]
mod os {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const MEM_COMMIT: u32 = 0x1000;
    const MEM_RESERVE: u32 = 0x2000;
    const PAGE_NOACCESS: u32 = 1;
    const PAGE_READWRITE: u32 = 4;
    const ACCESS_VIOLATION: u32 = 0xc000_0005;
    const CONTINUE_EXECUTION: i32 = -1;
    const CONTINUE_SEARCH: i32 = 0;
    const FIRST_HANDLER: u32 = 1;
    const COMMIT_GRANULARITY: usize = 0x1_0000;
    /// Where EXCEPTION_RECORD keeps the address that faulted.
    const FAULT_ADDRESS_OFFSET: usize = 40;

    static BASE: AtomicUsize = AtomicUsize::new(0);

    extern "system" {
        fn LoadLibraryA(name: *const std::ffi::c_char) -> Pointer;
        fn GetProcAddress(module: Pointer, name: *const std::ffi::c_char) -> Pointer;
        fn VirtualAlloc(at: Pointer, size: usize, kind: u32, protect: u32) -> Pointer;
        fn AddVectoredExceptionHandler(first: u32, handler: unsafe extern "system" fn(*mut *const u8) -> i32) -> Pointer;
        fn GetDiskFreeSpaceExW(folder: *const u16, available: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }

    pub fn free_space(folder: &std::path::Path) -> Option<u64> {
        use std::os::windows::ffi::OsStrExt;
        let path: Vec<u16> = folder.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut available = 0u64;
        let found = unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut available, std::ptr::null_mut(), std::ptr::null_mut()) };
        (found != 0).then_some(available)
    }

    /// Commits guest memory the first time it's touched, which is what Linux
    /// does for `MAP_NORESERVE`. Committing 4 GB at once would often fail.
    static NULL_PROTECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Guest addresses below NULL_PAGE fault from now on, as on Windows itself.
    pub fn protect_null_page(_memory: *mut u8) {
        NULL_PROTECTED.store(true, Ordering::Relaxed);
    }

    /// Windows writes its own crash reports.
    pub fn crash_log(_file: std::fs::File) {}

    unsafe extern "system" fn commit_on_fault(pointers: *mut *const u8) -> i32 {
        let record = *pointers;
        if *(record as *const u32) != ACCESS_VIOLATION {
            return CONTINUE_SEARCH;
        }
        let address = *(record.add(FAULT_ADDRESS_OFFSET) as *const usize);
        let base = BASE.load(Ordering::Relaxed);
        if address < base || address - base >= MEMORY_SIZE {
            return CONTINUE_SEARCH;
        }
        // The NULL page stays uncommitted once the game runs: see `protect_null_page`.
        if address - base < NULL_PAGE && NULL_PROTECTED.load(Ordering::Relaxed) {
            return CONTINUE_SEARCH;
        }
        let page = base + ((address - base) & !(COMMIT_GRANULARITY - 1));
        if VirtualAlloc(page as Pointer, COMMIT_GRANULARITY, MEM_COMMIT, PAGE_READWRITE).is_null() {
            return CONTINUE_SEARCH;
        }
        CONTINUE_EXECUTION
    }

    pub fn open_sdl() -> Pointer {
        let text = CString::new("SDL3.dll").unwrap();
        unsafe { LoadLibraryA(text.as_ptr()) }
    }

    pub fn symbol(library: Pointer, name: &str) -> Pointer {
        let text = CString::new(name).unwrap();
        unsafe { GetProcAddress(library, text.as_ptr()) }
    }

    pub fn reserve_memory() -> *mut u8 {
        // The guard is reserved with it and never committed: `commit_on_fault` leaves
        // addresses past guest memory alone, so a write there faults.
        let memory = unsafe { VirtualAlloc(std::ptr::null_mut(), MEMORY_SIZE + GUARD_SIZE, MEM_RESERVE, PAGE_NOACCESS) };
        assert!(!memory.is_null(), "couldn't reserve the game's memory");
        BASE.store(memory as usize, Ordering::Relaxed);
        unsafe { AddVectoredExceptionHandler(FIRST_HANDLER, commit_on_fault) };
        memory as *mut u8
    }
}

pub use os::{crash_log, free_space, open_sdl, protect_null_page, reserve_memory, symbol};

/// Notes where the game calls the runtime from, for a crash report.
#[inline(always)]
pub fn note_call(caller: u32) {
    #[cfg(unix)]
    os::LAST_CALLER.store(caller as usize, std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(unix))]
    let _ = caller;
}

/// Reports crashes of the runtime with their address (Linux; Windows has its
/// own reports).
pub fn catch_faults() {
    #[cfg(unix)]
    os::catch_faults();
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// The access of the mapping that holds `address`, as /proc/self/maps gives it ("rw-p").
    fn access_at(address: usize) -> String {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        maps.lines()
            .find_map(|line| {
                let (range, rest) = line.split_once(' ')?;
                let (start, end) = range.split_once('-')?;
                let (start, end) = (usize::from_str_radix(start, 16).ok()?, usize::from_str_radix(end, 16).ok()?);
                (start..end).contains(&address).then(|| rest[..4].to_string())
            })
            .unwrap_or_default()
    }

    #[test]
    fn nothing_can_be_written_right_after_guest_memory() {
        let memory = reserve_memory() as usize;
        assert_eq!(access_at(memory + MEMORY_SIZE - 1), "rw-p");
        // The whole guard: a 32-bit size from anywhere in guest memory ends inside it.
        assert_eq!(access_at(memory + MEMORY_SIZE), "---p");
        assert_eq!(access_at(memory + MEMORY_SIZE + GUARD_SIZE - 1), "---p");
    }

    /// As on Windows: the game writing through a NULL faults, with a report.
    #[test]
    fn the_first_64_kib_of_guest_memory_fault_once_protected() {
        let memory = reserve_memory();
        assert_eq!(access_at(memory as usize), "rw-p", "unit tests may use low addresses");
        protect_null_page(memory);
        assert_eq!(access_at(memory as usize), "---p");
        assert_eq!(access_at(memory as usize + NULL_PAGE - 1), "---p");
        assert_eq!(access_at(memory as usize + NULL_PAGE), "rw-p");
    }
}
