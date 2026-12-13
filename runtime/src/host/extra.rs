//! Imports Drakan needs beyond the shared runtime: resources read from the
//! loaded modules, a few user32 and kernel32 calls, COM with DirectMusic's
//! classes alone (dmusic.rs), and Winsock that reports no network.

use super::table;
use crate::cpu::{Cpu, GuestFn};

const RT_STRING: u32 = 6;
const REGDB_E_CLASSNOTREG: u32 = 0x8004_0154;
const WSAENETDOWN: u32 = 10050;
const SOCKET_ERROR: u32 = 0xffff_ffff;

/// The resource directory of the module at `base`: its address, or 0.
fn resource_root(cpu: &Cpu, base: u32) -> u32 {
    if base == 0 || cpu.r16(base) != 0x5a4d {
        return 0;
    }
    let header = base + cpu.r32(base + 0x3c);
    let rva = cpu.r32(header + 24 + 96 + 2 * 8);
    if rva == 0 { 0 } else { base + rva }
}

/// The entry of a resource directory with this id, or with this name when
/// `id` is a pointer to a string: its offset from `root`, high bit kept.
fn directory_entry(cpu: &Cpu, root: u32, directory: u32, id: u32) -> Option<u32> {
    let named = cpu.r16(directory + 12) as u32;
    let numbered = cpu.r16(directory + 14) as u32;
    let wanted_name = (id >= 0x1_0000).then(|| cpu.string(id).trim_start_matches('#').to_uppercase());
    let wanted_number = wanted_name.as_deref().and_then(|name| name.parse::<u32>().ok()).or((id < 0x1_0000).then_some(id));
    for index in 0..named + numbered {
        let entry = directory + 16 + index * 8;
        let key = cpu.r32(entry);
        let matches = if key & 0x8000_0000 != 0 {
            let at = root + (key & 0x7fff_ffff);
            let length = cpu.r16(at) as u32;
            let name: String = (0..length).map(|i| char::from_u32(cpu.r16(at + 2 + i * 2) as u32).unwrap_or('?')).collect();
            wanted_name.as_deref() == Some(&name.to_uppercase())
        } else {
            wanted_number == Some(key)
        };
        if matches {
            return Some(cpu.r32(entry + 4));
        }
    }
    None
}

/// The data entry (offset to data, size) of a resource, in any language.
fn find_resource(cpu: &Cpu, base: u32, name: u32, kind: u32) -> u32 {
    let root = resource_root(cpu, base);
    if root == 0 {
        return 0;
    }
    let Some(types) = directory_entry(cpu, root, root, kind) else { return 0 };
    let Some(names) = directory_entry(cpu, root, root + (types & 0x7fff_ffff), name) else { return 0 };
    let languages = root + (names & 0x7fff_ffff);
    if names & 0x8000_0000 == 0 {
        return root + names;
    }
    // The first language there is.
    if cpu.r16(languages + 12) as u32 + cpu.r16(languages + 14) as u32 == 0 {
        return 0;
    }
    root + (cpu.r32(languages + 16 + 4) & 0x7fff_ffff)
}

/// The module that holds a resource handle: the one whose image contains it.
fn module_of(cpu: &Cpu, at: u32) -> u32 {
    cpu.host.modules.iter().filter(|m| m.base <= at).map(|m| m.base).max().unwrap_or(0)
}

fn load_string(cpu: &mut Cpu, module: u32, id: u32, target: u32, capacity: u32) -> u32 {
    let base = if module == 0 { cpu.host.modules.first().map_or(0, |m| m.base) } else { module };
    let entry = find_resource(cpu, base, id / 16 + 1, RT_STRING);
    if entry == 0 || capacity == 0 {
        return 0;
    }
    let mut at = base + cpu.r32(entry);
    for _ in 0..id % 16 {
        at += 2 + cpu.r16(at) as u32 * 2;
    }
    let length = cpu.r16(at) as u32;
    let count = length.min(capacity - 1);
    for index in 0..count {
        // Windows-1252 covers the German texts' characters.
        let unit = cpu.r16(at + 2 + index * 2);
        cpu.w8(target + index, if unit < 256 { unit as u8 } else { b'?' });
    }
    cpu.w8(target + count, 0);
    count
}

pub fn find_kernel32(name: &str) -> Option<GuestFn> {
    table! { name;
        "FindResourceA" 3 |cpu| { let (module, name, kind) = (cpu.arg(0), cpu.arg(1), cpu.arg(2)); find_resource(cpu, module, name, kind) }
        "LoadResource" 2 |cpu| { let entry = cpu.arg(1); if entry == 0 { 0 } else { module_of(cpu, entry) + cpu.r32(entry) } }
        "LockResource" 1 |cpu| { cpu.arg(0) }
        "SizeofResource" 2 |cpu| { let entry = cpu.arg(1); if entry == 0 { 0 } else { cpu.r32(entry + 4) } }
        "QueryPerformanceFrequency" 1 |cpu| { let at = cpu.arg(0); cpu.w64(at, 1_000_000); 1 }
        "QueryPerformanceCounter" 1 |cpu| { let at = cpu.arg(0); let now = cpu.host.started.elapsed().as_micros() as u64; cpu.w64(at, now); 1 }
        "GetSystemDefaultLCID" 0 |_cpu| { 0x407 }
        "CompareStringW" 6 |cpu| {
            let (a, b) = (cpu.wide_string(cpu.arg(2)), cpu.wide_string(cpu.arg(4)));
            match a.cmp(&b) { std::cmp::Ordering::Less => 1, std::cmp::Ordering::Equal => 2, std::cmp::Ordering::Greater => 3 }
        }
        // One thread runs the game. A thread the game asks for is refused, and
        // `docs/development.md` lists what started them and what that costs.
        "CreateThread" 6 |cpu| { println!("CreateThread refused: start {:#x}, argument {:#x}", cpu.arg(2), cpu.arg(3)); 0 }
        "ResumeThread" 1 |_cpu| { 0 }
        "TerminateThread" 2 |_cpu| { 1 }
        "ExitThread" 1 |_cpu| { panic!("ExitThread with one thread") }
        "WaitForMultipleObjects" 4 |_cpu| { 0 }
        "PeekNamedPipe" 6 |_cpu| { 0 }
        "CreateProcessA" 10 |cpu| { println!("CreateProcessA refused: {}", cpu.string(cpu.arg(1))); 0 }
        "RaiseException" 4 |cpu| { panic!("the game raised exception {:#x}", cpu.arg(0)) }
        "RtlUnwind" 4 |_cpu| { 0 }
        "UnhandledExceptionFilter" 1 |_cpu| { 1 }
    }
}

pub fn find_user32(name: &str) -> Option<GuestFn> {
    table! { name;
        "LoadStringA" 4 |cpu| { let (module, id, target, capacity) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3)); load_string(cpu, module, id, target, capacity) }
        "RegisterClassExA" 1 |cpu| { let class = cpu.arg(0); if cpu.host.window_procedure == 0 { cpu.host.window_procedure = cpu.r32(class + 8); } 1 }
        "UnregisterClassA" 2 |_cpu| { 1 }
        "GetAsyncKeyState" 1 |cpu| { if cpu.host.input.down_virtual(cpu.arg(0)) { 0x8000 } else { 0 } }
        "GetKeyState" 1 |cpu| { if cpu.host.input.down_virtual(cpu.arg(0)) { 0xff80 } else { 0 } }
        "GetClientRect" 2 |cpu| {
            let at = cpu.arg(1);
            let (width, height) = cpu.host.display;
            cpu.w32(at, 0); cpu.w32(at + 4, 0); cpu.w32(at + 8, width); cpu.w32(at + 12, height);
            1
        }
        "GetDesktopWindow" 0 |_cpu| { 0x48 }
        "AdjustWindowRectEx" 4 |_cpu| { 1 }
        "MapWindowPoints" 4 |_cpu| { 0 }
        "SetWindowLongA" 3 |_cpu| { 0 }
        "RedrawWindow" 4 |_cpu| { 1 }
        "PostMessageA" 4 |cpu| {
            let (message, wparam, lparam) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
            cpu.host.messages.push_back((message, wparam, lparam));
            1
        }
        // SystemParametersInfoA is in user32.rs now, from the shared runtime.
        "InflateRect" 3 |cpu| {
            let (at, dx, dy) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let values = [cpu.r32(at).wrapping_sub(dx), cpu.r32(at + 4).wrapping_sub(dy), cpu.r32(at + 8).wrapping_add(dx), cpu.r32(at + 12).wrapping_add(dy)];
            for (index, value) in values.iter().enumerate() { cpu.w32(at + index as u32 * 4, *value); }
            1
        }
        "IsRectEmpty" 1 |cpu| { let at = cpu.arg(0); u32::from((cpu.r32(at + 8) as i32) <= (cpu.r32(at) as i32) || (cpu.r32(at + 12) as i32) <= (cpu.r32(at + 4) as i32)) }
        "CharUpperA" 1 |cpu| {
            let at = cpu.arg(0);
            if at < 0x1_0000 { return (at as u8).to_ascii_uppercase() as u32; }
            let text = cpu.string(at).to_ascii_uppercase();
            cpu.write_string(at, &text);
            at
        }
        // The options dialog never opens: the launcher sets its values.
        "CreateDialogIndirectParamA" 5 |cpu| { println!("CreateDialogIndirectParamA refused"); 0 }
        "DefDlgProcA" 4 |_cpu| { 0 }
        "GetDlgItem" 2 |cpu| { cpu.host.handle() }
        "SetDlgItemTextA" 3 |_cpu| { 1 }
        "CheckDlgButton" 3 |_cpu| { 1 }
        "IsDlgButtonChecked" 2 |_cpu| { 0 }
    }
}

pub fn find_comctl(name: &str) -> Option<GuestFn> {
    table! { name;
        "ImageList_Destroy" 1 |_cpu| { 1 }
        "ImageList_LoadImageA" 7 |cpu| { cpu.host.handle() }
    }
}

pub fn find_advapi(name: &str) -> Option<GuestFn> {
    table! { name;
        "RegFlushKey" 1 |_cpu| { 0 }
        "GetUserNameA" 2 |cpu| {
            let (at, size) = (cpu.arg(0), cpu.arg(1));
            cpu.write_string(at, "Player");
            cpu.w32(size, 7);
            1
        }
    }
}

pub fn find_ole32(name: &str) -> Option<GuestFn> {
    table! { name;
        "CoInitialize" 1 |_cpu| { 0 }
        "CoUninitialize" 0 |_cpu| { 0 }
        // Only DirectMusic's classes exist (dmusic.rs).
        "CoCreateInstance" 5 |cpu| {
            let (class, out) = (cpu.arg(0), cpu.arg(4));
            match super::dmusic::create(cpu, class) {
                Some(object) => { cpu.w32(out, object); 0 }
                None => { cpu.w32(out, 0); REGDB_E_CLASSNOTREG }
            }
        }
    }
}

pub fn find_comdlg(name: &str) -> Option<GuestFn> {
    table! { name;
        "GetOpenFileNameA" 1 |_cpu| { 0 }
        "GetSaveFileNameA" 1 |_cpu| { 0 }
    }
}

pub fn find_mpr(name: &str) -> Option<GuestFn> {
    table! { name;
        "WNetGetConnectionA" 3 |_cpu| { 2250 } // ERROR_NOT_CONNECTED
    }
}

/// Winsock by ordinal. Startup works; every socket call fails as with no
/// network, so the single-player game runs and multiplayer finds nothing.
pub fn find_ws2(name: &str) -> Option<GuestFn> {
    table! { name;
        "#115" 2 |cpu| { // WSAStartup
            let at = cpu.arg(1);
            cpu.fill(at, 400, 0);
            cpu.w16(at, 0x0202);
            cpu.w16(at + 2, 0x0202);
            0
        }
        "#116" 0 |_cpu| { 0 }               // WSACleanup
        "#111" 0 |_cpu| { WSAENETDOWN }     // WSAGetLastError
        "#112" 1 |_cpu| { 0 }               // WSASetLastError
        "#23" 3 |_cpu| { SOCKET_ERROR }     // socket
        "#3" 1 |_cpu| { 0 }                 // closesocket
        "#2" 3 |_cpu| { SOCKET_ERROR }      // bind
        "#4" 3 |_cpu| { SOCKET_ERROR }      // connect
        "#5" 3 |_cpu| { SOCKET_ERROR }      // getsockname
        "#6" 5 |_cpu| { SOCKET_ERROR }      // getsockopt
        "#8" 1 |cpu| { cpu.arg(0).swap_bytes() } // htonl
        "#9" 1 |cpu| { (cpu.arg(0) as u16).swap_bytes() as u32 } // htons
        "#10" 3 |_cpu| { SOCKET_ERROR }     // ioctlsocket
        "#11" 1 |_cpu| { 0xffff_ffff }      // inet_addr: INADDR_NONE
        "#12" 1 |_cpu| { 0 }                // inet_ntoa
        "#13" 2 |_cpu| { SOCKET_ERROR }     // listen
        "#14" 1 |cpu| { cpu.arg(0).swap_bytes() } // ntohl
        "#15" 1 |cpu| { (cpu.arg(0) as u16).swap_bytes() as u32 } // ntohs
        "#16" 4 |_cpu| { SOCKET_ERROR }     // recv
        "#17" 6 |_cpu| { SOCKET_ERROR }     // recvfrom
        "#19" 4 |_cpu| { SOCKET_ERROR }     // send
        "#20" 6 |_cpu| { SOCKET_ERROR }     // sendto
        "#21" 5 |_cpu| { SOCKET_ERROR }     // setsockopt
        "#52" 1 |_cpu| { 0 }                // gethostbyname
        "#57" 2 |_cpu| { SOCKET_ERROR }     // gethostname
        "#101" 4 |_cpu| { SOCKET_ERROR }    // WSAAsyncSelect
        "WSAEventSelect" 3 |_cpu| { SOCKET_ERROR }
        "WSAEnumNetworkEvents" 3 |_cpu| { SOCKET_ERROR }
    }
}
