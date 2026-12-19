//! Built-in knowledge: stop codes, exception codes, and well-known modules.
//! Human-readable explanations live in the locale files under the keys
//! `bug.<code>` and `exc.<code>`; this file only holds facts.

use crate::model::Category;

pub struct BugCheck {
    pub code: u32,
    pub name: &'static str,
    pub category: Category,
}

macro_rules! bc {
    ($code:expr, $name:expr, $cat:ident) => {
        BugCheck { code: $code, name: $name, category: Category::$cat }
    };
}

pub const BUGCHECKS: &[BugCheck] = &[
    bc!(0x0A, "IRQL_NOT_LESS_OR_EQUAL", Driver),
    bc!(0x19, "BAD_POOL_HEADER", Driver),
    bc!(0x1A, "MEMORY_MANAGEMENT", Memory),
    bc!(0x1E, "KMODE_EXCEPTION_NOT_HANDLED", Driver),
    bc!(0x24, "NTFS_FILE_SYSTEM", Disk),
    bc!(0x3B, "SYSTEM_SERVICE_EXCEPTION", Driver),
    bc!(0x4E, "PFN_LIST_CORRUPT", Memory),
    bc!(0x50, "PAGE_FAULT_IN_NONPAGED_AREA", Memory),
    bc!(0x7A, "KERNEL_DATA_INPAGE_ERROR", Disk),
    bc!(0x7B, "INACCESSIBLE_BOOT_DEVICE", Disk),
    bc!(0x7E, "SYSTEM_THREAD_EXCEPTION_NOT_HANDLED", Driver),
    bc!(0x7F, "UNEXPECTED_KERNEL_MODE_TRAP", Hardware),
    bc!(0x9C, "MACHINE_CHECK_EXCEPTION", Hardware),
    bc!(0x9F, "DRIVER_POWER_STATE_FAILURE", Power),
    bc!(0xBE, "ATTEMPTED_WRITE_TO_READONLY_MEMORY", Driver),
    bc!(0xC2, "BAD_POOL_CALLER", Driver),
    bc!(0xD1, "DRIVER_IRQL_NOT_LESS_OR_EQUAL", Driver),
    bc!(0xEA, "THREAD_STUCK_IN_DEVICE_DRIVER", Gpu),
    bc!(0xEF, "CRITICAL_PROCESS_DIED", System),
    bc!(0xF4, "CRITICAL_OBJECT_TERMINATION", Disk),
    bc!(0xFC, "ATTEMPTED_EXECUTE_OF_NOEXECUTE_MEMORY", Driver),
    bc!(0x101, "CLOCK_WATCHDOG_TIMEOUT", Hardware),
    bc!(0x109, "CRITICAL_STRUCTURE_CORRUPTION", Memory),
    bc!(0x113, "VIDEO_DXGKRNL_FATAL_ERROR", Gpu),
    bc!(0x116, "VIDEO_TDR_FAILURE", Gpu),
    bc!(0x117, "VIDEO_TDR_TIMEOUT_DETECTED", Gpu),
    bc!(0x119, "VIDEO_SCHEDULER_INTERNAL_ERROR", Gpu),
    bc!(0x124, "WHEA_UNCORRECTABLE_ERROR", Hardware),
    bc!(0x133, "DPC_WATCHDOG_VIOLATION", Driver),
    bc!(0x139, "KERNEL_SECURITY_CHECK_FAILURE", Driver),
    bc!(0x13A, "KERNEL_MODE_HEAP_CORRUPTION", Driver),
    bc!(0x154, "UNEXPECTED_STORE_EXCEPTION", Disk),
    bc!(0x1D3, "DRIVER_PNP_WATCHDOG", Driver),
    bc!(0xC000021A, "STATUS_SYSTEM_PROCESS_TERMINATED", System),
];

/// Codes with the 0x10000000 flag (e.g. 0x1000007E) mean the same as the base code.
pub fn normalize_bugcheck(code: u32) -> u32 {
    if code & 0xF000_0000 == 0x1000_0000 { code & 0x0FFF_FFFF } else { code }
}

pub fn bugcheck(code: u32) -> Option<&'static BugCheck> {
    let code = normalize_bugcheck(code);
    BUGCHECKS.iter().find(|b| b.code == code)
}

pub fn bugcheck_name(code: u32) -> String {
    bugcheck(code)
        .map(|b| b.name.to_string())
        .unwrap_or_else(|| format!("0x{:08X}", code))
}

/// Locale key for a bug check explanation.
pub fn bugcheck_key(code: u32) -> String {
    format!("bug.x{:02X}", normalize_bugcheck(code))
}

pub struct ExceptionCode {
    pub code: u32,
    pub name: &'static str,
    pub category: Category,
}

macro_rules! ex {
    ($code:expr, $name:expr, $cat:ident) => {
        ExceptionCode { code: $code, name: $name, category: Category::$cat }
    };
}

pub const EXCEPTIONS: &[ExceptionCode] = &[
    ex!(0xC0000005, "ACCESS_VIOLATION", App),
    ex!(0xC0000409, "STACK_BUFFER_OVERRUN", App),
    ex!(0xC0000374, "HEAP_CORRUPTION", App),
    ex!(0xC00000FD, "STACK_OVERFLOW", App),
    ex!(0xC000001D, "ILLEGAL_INSTRUCTION", Hardware),
    ex!(0xC0000135, "DLL_NOT_FOUND", App),
    ex!(0xC0000142, "DLL_INIT_FAILED", App),
    ex!(0xC0000006, "IN_PAGE_ERROR", Disk),
    ex!(0xE0434352, "CLR_EXCEPTION", App),
    ex!(0xE06D7363, "CPP_EXCEPTION", App),
    ex!(0x80000003, "BREAKPOINT", App),
    ex!(0xC0000602, "FAIL_FAST_EXCEPTION", App),
    ex!(0xC000041D, "FATAL_USER_CALLBACK_EXCEPTION", App),
    ex!(0xCFFFFFFF, "APPLICATION_HANG", App),
];

pub fn exception(code: u32) -> Option<&'static ExceptionCode> {
    EXCEPTIONS.iter().find(|e| e.code == code)
}

pub fn exception_key(code: u32) -> String {
    format!("exc.x{:X}", code)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Realtek,
}

impl Vendor {
    pub fn name(self) -> &'static str {
        match self {
            Vendor::Nvidia => "NVIDIA",
            Vendor::Amd => "AMD",
            Vendor::Intel => "Intel",
            Vendor::Realtek => "Realtek",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleRole {
    /// Graphics driver (user or kernel mode).
    Gpu(Vendor),
    /// Network adapter driver.
    Network(Vendor),
    /// Audio driver.
    Audio(Vendor),
    /// Core Windows library: the crash happened inside, but the cause is usually the caller.
    WindowsCore,
    /// C/C++ runtime.
    Runtime,
    /// .NET runtime.
    DotNet,
    /// Direct3D / DXGI.
    Graphics,
}

/// Recognise a module or driver file name (`nvwgf2umx.dll`, `nvlddmkm.sys`, `nvlddmkm`).
pub fn module_role(name: &str) -> Option<ModuleRole> {
    let n = name.rsplit(['\\', '/']).next().unwrap_or(name).to_ascii_lowercase();
    let stem = n
        .strip_suffix(".dll")
        .or_else(|| n.strip_suffix(".sys"))
        .unwrap_or(&n);
    use ModuleRole::*;
    use Vendor::*;
    let starts = |p: &[&str]| p.iter().any(|p| stem.starts_with(p));
    Some(if starts(&["nvlddmkm", "nvwgf2um", "nvd3dum", "nvoglv", "nvgpucomp", "nvcuda", "nvapi", "nvldumd", "nvvk"]) {
        Gpu(Nvidia)
    } else if starts(&["atikmdag", "amdkmdag", "atikmpag", "amdkmpfd", "atidxx", "amdxx", "atiumd", "amdvlk", "atio6axx", "aticfx", "amduw"]) {
        Gpu(Amd)
    } else if starts(&["igdkmd", "igd10", "igd12", "igdumd", "igc64", "igxelp", "ig9icd", "igvk", "igdgmm", "igdml"]) {
        Gpu(Intel)
    } else if starts(&["netwtw", "netwbw", "netwlv", "e1d", "e1r", "ibtusb"]) {
        Network(Intel)
    } else if starts(&["rt640", "rtwlan", "rtux64", "rtkvhd", "rtcore", "rt25cx"]) {
        if stem.starts_with("rtkvhd") { Audio(Realtek) } else { Network(Realtek) }
    } else if matches!(stem, "ntdll" | "kernelbase" | "kernel32" | "user32" | "combase" | "win32u" | "gdi32full" | "ntoskrnl" | "unknown") {
        WindowsCore
    } else if starts(&["ucrtbase", "msvcp", "vcruntime", "msvcr"]) {
        Runtime
    } else if starts(&["clr", "coreclr", "clrjit", "mscorwks"]) {
        DotNet
    } else if matches!(stem, "d3d11" | "d3d12" | "d3d12core" | "dxgi" | "d3d9" | "dxgkrnl" | "dxgmms2" | "watchdog" | "opengl32" | "vulkan-1") {
        Graphics
    } else {
        return None;
    })
}

pub fn gpu_vendor(name: &str) -> Option<Vendor> {
    match module_role(name) {
        Some(ModuleRole::Gpu(v)) => Some(v),
        _ => None,
    }
}

/// Parse "0x00000116", "116", "c0000005" or decimal ("278") into a number.
pub fn parse_code(s: &str, hex_default: bool) -> Option<u32> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u64::from_str_radix(h, 16).ok().map(|v| v as u32);
    }
    if hex_default {
        u64::from_str_radix(s, 16).ok().map(|v| v as u32)
    } else {
        s.parse::<u64>().ok().map(|v| v as u32)
    }
}

pub fn parse_u64(s: &str) -> u64 {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).unwrap_or(0)
    } else {
        s.parse().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_flagged_codes() {
        assert_eq!(normalize_bugcheck(0x1000007E), 0x7E);
        assert_eq!(normalize_bugcheck(0xC000021A), 0xC000021A);
        assert_eq!(bugcheck_name(0x1000007E), "SYSTEM_THREAD_EXCEPTION_NOT_HANDLED");
        assert_eq!(bugcheck_name(0x12345), "0x00012345");
        assert_eq!(bugcheck_key(0x116), "bug.x116");
        assert_eq!(bugcheck_key(0xA), "bug.x0A");
    }

    #[test]
    fn recognises_modules() {
        assert_eq!(module_role("nvwgf2umx.dll"), Some(ModuleRole::Gpu(Vendor::Nvidia)));
        assert_eq!(module_role("C:\\Windows\\System32\\drivers\\nvlddmkm.sys"), Some(ModuleRole::Gpu(Vendor::Nvidia)));
        assert_eq!(module_role("amdkmdag"), Some(ModuleRole::Gpu(Vendor::Amd)));
        assert_eq!(module_role("igdkmdn64.sys"), Some(ModuleRole::Gpu(Vendor::Intel)));
        assert_eq!(module_role("KERNELBASE.dll"), Some(ModuleRole::WindowsCore));
        assert_eq!(module_role("Netwtw10.sys"), Some(ModuleRole::Network(Vendor::Intel)));
        assert_eq!(module_role("coreclr.dll"), Some(ModuleRole::DotNet));
        assert_eq!(module_role("myplugin.dll"), None);
    }

    #[test]
    fn parses_codes() {
        assert_eq!(parse_code("0x00000116", false), Some(0x116));
        assert_eq!(parse_code("278", false), Some(278));
        assert_eq!(parse_code("c0000005", true), Some(0xC0000005));
        assert_eq!(parse_u64("0xffff"), 0xffff);
    }
}
