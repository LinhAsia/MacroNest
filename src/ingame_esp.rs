//! In-Game DirectX Present Hook IPC + DLL injector bridge.
//! Shares 0ms pointer chains and fallback 2D shapes over `Local\MacroNest_InGameEsp_<pid>`.

use std::{
    collections::HashMap,
    ffi::c_void,
    mem::size_of,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use parking_lot::Mutex;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, HMODULE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
    Security::{
        InitializeSecurityDescriptor, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES,
        SECURITY_DESCRIPTOR, SetSecurityDescriptorDacl,
    },
    System::{
        LibraryLoader::{GetModuleHandleW, GetProcAddress},
        Memory::{
            FILE_MAP_ALL_ACCESS, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, MapViewOfFile,
            OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile, VirtualAllocEx, VirtualFreeEx,
            CreateFileMappingW,
        },
        Threading::{
            CreateRemoteThread, OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION,
            PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, WaitForSingleObject,
        },
    },
};
use windows::core::{PCSTR, PCWSTR};
use windows_sys::Win32::System::{
    Diagnostics::Debug::WriteProcessMemory,
    Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
        TH32CS_SNAPMODULE32,
    },
};

unsafe extern "system" {
    fn GetTickCount64() -> u64;
}

pub const INGAME_MAGIC: u32 = 0x4749_4E4D;
pub const INGAME_VERSION: u32 = 5;
pub const MAX_INGAME_PRESETS: usize = 8;
pub const MAX_INGAME_SHAPES: usize = 512;
pub const MAX_INGAME_TEXT: usize = 64;
pub const MAX_CHAIN_OFFSETS: usize = 8;

pub const IG_STATUS_WAITING: u32 = 0;
pub const IG_STATUS_HOOKED_DX11: u32 = 1;
pub const IG_STATUS_HOOKED_DX9: u32 = 2;
pub const IG_STATUS_ERROR: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct InGameValueSource {
    pub kind: u8,         // 0=Empty, 1=Static, 2=Chain
    pub value_type: u8,   // 0=I8, 1=I16, 2=I32, 3=F32, 4=I64, 5=F64
    pub deref_first: u8,  // 0/1
    pub offset_count: u8, // 0..8
    pub static_val: f32,
    pub base_addr: u64,
    pub offsets: [i64; MAX_CHAIN_OFFSETS],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InGamePresetSpec {
    pub id: u32,
    pub enabled: u8,
    pub entity_list_enabled: u8,
    pub stride_varying_idx: i8,
    pub orientation_source: u8,

    pub yaw_unit: u8,
    pub pitch_unit: u8,
    pub pitch_input: u8,
    pub fov_mode: u8,
    pub swap_dir_pair: u8,
    pub inv_dir_a: u8,
    pub inv_dir_b: u8,
    pub inv_cam_yaw: u8,

    pub inv_cam_pitch: u8,
    pub inv_vert: u8,
    pub inv_yaw: u8,
    pub inv_pitch: u8,
    pub dist_filter_enabled: u8,
    pub marker_kind: u8,
    pub filled: u8,
    pub show_tracer: u8,

    pub tracer_from_top: u8,
    pub clamp_offscreen_tracer: u8,
    pub show_distance: u8,
    pub scale_with_distance: u8,
    pub color: [u8; 4],

    pub entity_count: u32,
    pub yaw_multiplier: f32,

    pub entity_stride: i64,
    pub entity_x_off: i64,
    pub entity_y_off: i64,
    pub entity_z_off: i64,

    pub dist_min: f32,
    pub dist_max: f32,
    pub distance_reference: f32,
    pub distance_scale_strength_percent: f32,
    pub marker_size_offset_percent: f32,
    pub marker_offset_x: f32,
    pub marker_offset_y: f32,
    pub dot_radius: f32,
    pub box_width: f32,
    pub box_height: f32,
    pub world_box_width: f32,
    pub world_box_height: f32,
    pub world_box_depth: f32,
    pub distance_font_size: f32,
    pub thickness: f32,
    pub text_font_size: f32,
    pub text_offset_x: f32,
    pub text_offset_y: f32,

    pub entity_root: InGameValueSource,
    pub cam_x: InGameValueSource,
    pub cam_y: InGameValueSource,
    pub cam_z: InGameValueSource,
    pub cam_yaw: InGameValueSource,
    pub cam_pitch: InGameValueSource,
    pub cam_dir_a: InGameValueSource,
    pub cam_dir_b: InGameValueSource,
    pub view_proj_matrix: InGameValueSource,
    pub target_x: InGameValueSource,
    pub target_y: InGameValueSource,
    pub target_z: InGameValueSource,

    pub fov_expr: InGameValueSource,
    pub yaw_off_expr: InGameValueSource,
    pub pitch_off_expr: InGameValueSource,
    pub pitch_mul_expr: InGameValueSource,
    pub dir_mul_expr: InGameValueSource,
    pub target_voff_expr: InGameValueSource,
    pub height_scale_expr: InGameValueSource,
    pub hproj_mul_expr: InGameValueSource,
    pub vproj_mul_expr: InGameValueSource,
    pub scr_x_expr: InGameValueSource,
    pub scr_y_expr: InGameValueSource,

    pub custom_color_count: u32,
    pub entity_label_enabled: u8,
    pub entity_label_value_type: u8,
    pub _pad0: [u8; 2],
    pub entity_label_offset: i64,
    pub entity_label_format: [u8; 48],
    pub custom_colors: [[u8; 4]; 16],
    pub marker_text: [u8; 48],
}

impl Default for InGamePresetSpec {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InGameDrawCmd {
    pub kind: u8, // 0=Line, 1=Rect, 2=Circle, 3=Text
    pub filled: u8,
    pub thickness: u8,
    pub _pad: u8,
    pub color: [u8; 4],
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub r: f32,
    pub font_size: f32,
    pub text: [u8; MAX_INGAME_TEXT],
}

impl Default for InGameDrawCmd {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InGameEspShared {
    pub magic: u32,
    pub version: u32,
    pub active: u32,
    pub unload: u32,
    pub seq: u32,
    pub hook_status: u32,
    pub hook_pid: u32,
    pub last_error: u32,
    pub present_frames: u64,
    pub heartbeat_ms: u64,
    pub preset_count: u32,
    pub shape_count: u32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub presets: [InGamePresetSpec; MAX_INGAME_PRESETS],
    pub shapes: [InGameDrawCmd; MAX_INGAME_SHAPES],
}

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn ingame_dll_filename() -> String {
    format!("mn_ingame_esp64_v{INGAME_VERSION}.dll")
}

pub fn default_ingame_dll_path() -> Option<PathBuf> {
    if let Ok(paths) = crate::storage::AppPaths::discover() {
        if paths.ingame_esp_dll.exists() {
            return Some(paths.ingame_esp_dll);
        }
        let _ = paths.ensure_dirs_and_assets();
        if paths.ingame_esp_dll.exists() {
            return Some(paths.ingame_esp_dll);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let exe_dir = exe.parent().unwrap_or(Path::new(""));
        let versioned = exe_dir.join(ingame_dll_filename());
        if versioned.exists() {
            return Some(versioned);
        }
        let beside = exe_dir.join("mn_ingame_esp64.dll");
        if beside.exists() {
            return Some(beside);
        }
    }
    None
}

fn is_module_loaded(pid: u32, module_name: &str) -> bool {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
        if snap == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE || snap.is_null() {
            return false;
        }
        let mut entry: MODULEENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<MODULEENTRY32W>() as u32;
        let mut ok = Module32FirstW(snap, &mut entry) != 0;
        let mut found = false;
        while ok {
            let end = entry.szModule.iter().position(|&c| c == 0).unwrap_or(entry.szModule.len());
            let name = String::from_utf16_lossy(&entry.szModule[..end]);
            if name.eq_ignore_ascii_case(module_name) {
                found = true;
                break;
            }
            ok = Module32NextW(snap, &mut entry) != 0;
        }
        windows_sys::Win32::Foundation::CloseHandle(snap);
        found
    }
}

fn inject_dll_blocking(pid: u32, dll_path: &Path) -> Result<(), String> {
    if matches!(crate::memory_debugger::debugger::process_pointer_width(pid), Ok(4)) {
        return Err("32-bit target not supported for 64-bit hook".to_owned());
    }
    let fallback_dll = ingame_dll_filename();
    let dll_name = dll_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&fallback_dll);
    if is_module_loaded(pid, dll_name) {
        return Ok(());
    }
    let clean_path = dll_path
        .canonicalize()
        .unwrap_or_else(|_| dll_path.to_path_buf());
    let path_str = clean_path.to_string_lossy();
    let stripped = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
    let wide = to_wide_nul(stripped);
    let byte_len = wide.len() * size_of::<u16>();

    unsafe {
        let proc_h = OpenProcess(
            PROCESS_CREATE_THREAD
                | PROCESS_QUERY_INFORMATION
                | PROCESS_VM_OPERATION
                | PROCESS_VM_WRITE
                | PROCESS_VM_READ,
            false,
            pid,
        )
        .map_err(|_| "OpenProcess denied (run MacroNest as Administrator)".to_owned())?;

        let remote = VirtualAllocEx(
            proc_h,
            None,
            byte_len,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if remote.is_null() {
            let _ = CloseHandle(proc_h);
            return Err("VirtualAllocEx failed".to_owned());
        }
        let mut written = 0usize;
        if WriteProcessMemory(
            proc_h.0,
            remote,
            wide.as_ptr() as *const c_void,
            byte_len,
            &mut written,
        ) == 0
        {
            let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
            let _ = CloseHandle(proc_h);
            return Err("WriteProcessMemory failed".to_owned());
        }
        let k32: HMODULE = GetModuleHandleW(PCWSTR(to_wide_nul("kernel32.dll").as_ptr()))
            .map_err(|_| {
                let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
                let _ = CloseHandle(proc_h);
                "GetModuleHandleW(kernel32) failed".to_owned()
            })?;
        let Some(entry) = GetProcAddress(k32, PCSTR(b"LoadLibraryW\0".as_ptr())) else {
            let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
            let _ = CloseHandle(proc_h);
            return Err("LoadLibraryW export not found".to_owned());
        };
        let start_fn: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(entry);
        let thread = CreateRemoteThread(
            proc_h,
            None,
            0,
            Some(start_fn),
            Some(remote),
            0,
            None,
        );
        match thread {
            Ok(th) => {
                let wait_rc = WaitForSingleObject(th, 2500);
                let _ = CloseHandle(th);
                if wait_rc == WAIT_OBJECT_0 {
                    let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
                }
                let _ = CloseHandle(proc_h);
            }
            Err(_) => {
                let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
                let _ = CloseHandle(proc_h);
                return Err("CreateRemoteThread failed".to_owned());
            }
        }
    }
    Ok(())
}

pub struct InGameEspSession {
    pid: u32,
    h_map: HANDLE,
    view: *mut InGameEspShared,
    last_inject_at: Option<Instant>,
    inject_in_flight: Arc<AtomicBool>,
    last_inject_err: Arc<Mutex<Option<String>>>,
    last_sent_hash: Option<u64>,
}

unsafe impl Send for InGameEspSession {}

impl InGameEspSession {
    fn signal_legacy_mapping_unload(name_str: &str) {
        let legacy_name = to_wide_nul(name_str);
        unsafe {
            if let Ok(h_old) = OpenFileMappingW(FILE_MAP_ALL_ACCESS.0, false, PCWSTR(legacy_name.as_ptr())) {
                let ptr = MapViewOfFile(h_old, FILE_MAP_ALL_ACCESS, 0, 0, 0);
                if !ptr.Value.is_null() {
                    let hdr = ptr.Value as *mut u32;
                    if std::ptr::read_volatile(hdr) == INGAME_MAGIC {
                        // active (+8) = 0, unload (+12) = 1
                        std::ptr::write_volatile(hdr.add(2), 0);
                        std::ptr::write_volatile(hdr.add(3), 1);
                    }
                    let _ = UnmapViewOfFile(ptr);
                }
                let _ = CloseHandle(h_old);
            }
        }
    }

    pub fn open_or_create(pid: u32) -> Result<Self, String> {
        Self::signal_legacy_mapping_unload(&format!("Local\\MacroNest_InGameEsp_{pid}"));
        for old_v in 2..INGAME_VERSION {
            Self::signal_legacy_mapping_unload(&format!("Local\\MacroNest_InGameEsp_v{old_v}_{pid}"));
        }
        let name = to_wide_nul(&format!("Local\\MacroNest_InGameEsp_v{INGAME_VERSION}_{pid}"));
        unsafe {
            let mut sd = SECURITY_DESCRIPTOR::default();
            let _ = InitializeSecurityDescriptor(PSECURITY_DESCRIPTOR(&mut sd as *mut _ as *mut c_void), 1);
            let _ = SetSecurityDescriptorDacl(PSECURITY_DESCRIPTOR(&mut sd as *mut _ as *mut c_void), true, None, false);
            let sa = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: &mut sd as *mut _ as *mut c_void,
                bInheritHandle: false.into(),
            };
            let h_map = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                Some(&sa),
                PAGE_READWRITE,
                0,
                size_of::<InGameEspShared>() as u32,
                PCWSTR(name.as_ptr()),
            )
            .or_else(|_| OpenFileMappingW(FILE_MAP_ALL_ACCESS.0, false, PCWSTR(name.as_ptr())))
            .map_err(|e| format!("CreateFileMappingW failed: {e}"))?;

            let view_ptr = MapViewOfFile(h_map, FILE_MAP_ALL_ACCESS, 0, 0, size_of::<InGameEspShared>());
            if view_ptr.Value.is_null() {
                let err = std::io::Error::last_os_error();
                let _ = CloseHandle(h_map);
                return Err(format!("MapViewOfFile failed: {err}"));
            }
            let view = view_ptr.Value as *mut InGameEspShared;
            if std::ptr::read_volatile(&(*view).magic) != INGAME_MAGIC {
                std::ptr::write_bytes(view, 0, 1);
                std::ptr::write_volatile(&mut (*view).magic, INGAME_MAGIC);
                std::ptr::write_volatile(&mut (*view).version, INGAME_VERSION);
            } else {
                std::ptr::write_volatile(&mut (*view).unload, 0);
            }
            std::ptr::write_volatile(&mut (*view).heartbeat_ms, GetTickCount64());
            Ok(Self {
                pid,
                h_map,
                view,
                last_inject_at: None,
                inject_in_flight: Arc::new(AtomicBool::new(false)),
                last_inject_err: Arc::new(Mutex::new(None)),
                last_sent_hash: None,
            })
        }
    }

    pub fn ensure_injected(&mut self) {
        let status = self.hook_status();
        if status == IG_STATUS_HOOKED_DX11 || status == IG_STATUS_HOOKED_DX9 {
            return;
        }
        if self.inject_in_flight.load(Ordering::Acquire) {
            return;
        }
        if self
            .last_inject_at
            .is_some_and(|at| at.elapsed() < Duration::from_secs(3))
        {
            return;
        }
        let Some(dll_path) = default_ingame_dll_path() else {
            *self.last_inject_err.lock() = Some("Missing mn_ingame_esp64.dll".to_owned());
            return;
        };
        self.last_inject_at = Some(Instant::now());
        self.inject_in_flight.store(true, Ordering::Release);
        let in_flight = Arc::clone(&self.inject_in_flight);
        let err_slot = Arc::clone(&self.last_inject_err);
        let pid = self.pid;
        std::thread::spawn(move || {
            let res = inject_dll_blocking(pid, &dll_path);
            *err_slot.lock() = res.err();
            in_flight.store(false, Ordering::Release);
        });
    }

    pub fn hook_status(&self) -> u32 {
        unsafe { std::ptr::read_volatile(&(*self.view).hook_status) }
    }

    pub fn is_hooked(&self) -> bool {
        matches!(self.hook_status(), IG_STATUS_HOOKED_DX11 | IG_STATUS_HOOKED_DX9)
            && unsafe { std::ptr::read_volatile(&(*self.view).hook_pid) } == self.pid
    }

    pub fn status_text(&self) -> String {
        if let Some(err) = self.last_inject_err.lock().clone() {
            return format!("Hook err: {err}");
        }
        match self.hook_status() {
            IG_STATUS_HOOKED_DX11 => {
                let frames = unsafe { std::ptr::read_volatile(&(*self.view).present_frames) };
                format!("In-Game Hooked (DX11 · {frames})")
            }
            IG_STATUS_HOOKED_DX9 => {
                let frames = unsafe { std::ptr::read_volatile(&(*self.view).present_frames) };
                format!("In-Game Hooked (DX9 · {frames})")
            }
            IG_STATUS_ERROR => {
                let code = unsafe { std::ptr::read_volatile(&(*self.view).last_error) };
                format!("In-Game Hook error (0x{code:X})")
            }
            _ => "Injecting In-Game Hook...".to_owned(),
        }
    }

    fn frame_hash(active: bool, presets: &[InGamePresetSpec], shapes: &[InGameDrawCmd]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mix = |h: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *h ^= b as u64;
                *h = h.wrapping_mul(0x100000001b3);
            }
        };
        let p_cnt = presets.len().min(MAX_INGAME_PRESETS);
        let s_cnt = shapes.len().min(MAX_INGAME_SHAPES);
        mix(&mut h, &[u8::from(active), p_cnt as u8, (s_cnt & 0xff) as u8, (s_cnt >> 8) as u8]);
        unsafe {
            if p_cnt > 0 {
                let p_bytes = std::slice::from_raw_parts(
                    presets.as_ptr() as *const u8,
                    p_cnt * size_of::<InGamePresetSpec>(),
                );
                mix(&mut h, p_bytes);
            }
            if s_cnt > 0 {
                let s_bytes = std::slice::from_raw_parts(
                    shapes.as_ptr() as *const u8,
                    s_cnt * size_of::<InGameDrawCmd>(),
                );
                mix(&mut h, s_bytes);
            }
        }
        h
    }

    pub fn write_frame(&mut self, active: bool, presets: &[InGamePresetSpec], shapes: &[InGameDrawCmd]) {
        let hash = Self::frame_hash(active, presets, shapes);
        unsafe {
            let s = &mut *self.view;
            if self.last_sent_hash == Some(hash) && std::ptr::read_volatile(&s.seq) > 0 {
                std::ptr::write_volatile(&mut s.heartbeat_ms, GetTickCount64());
                return;
            }
            let seq = (std::ptr::read_volatile(&s.seq).wrapping_add(1)) | 1;
            std::ptr::write_volatile(&mut s.seq, seq);
            std::sync::atomic::fence(Ordering::Release);

            let p_cnt = presets.len().min(MAX_INGAME_PRESETS);
            let s_cnt = shapes.len().min(MAX_INGAME_SHAPES);
            std::ptr::write_volatile(&mut s.active, u32::from(active));
            std::ptr::write_volatile(&mut s.unload, 0);
            std::ptr::write_volatile(&mut s.heartbeat_ms, GetTickCount64());
            std::ptr::write_volatile(&mut s.preset_count, p_cnt as u32);
            std::ptr::write_volatile(&mut s.shape_count, s_cnt as u32);

            if p_cnt > 0 {
                std::ptr::copy_nonoverlapping(presets.as_ptr(), s.presets.as_mut_ptr(), p_cnt);
            }
            if s_cnt > 0 {
                std::ptr::copy_nonoverlapping(shapes.as_ptr(), s.shapes.as_mut_ptr(), s_cnt);
            }

            std::sync::atomic::fence(Ordering::Release);
            std::ptr::write_volatile(&mut s.seq, seq.wrapping_add(1));
            self.last_sent_hash = Some(hash);
        }
    }

    pub fn set_inactive(&mut self) {
        self.write_frame(false, &[], &[]);
    }
}

impl Drop for InGameEspSession {
    fn drop(&mut self) {
        unsafe {
            if !self.view.is_null() {
                std::ptr::write_volatile(&mut (*self.view).active, 0);
                std::ptr::write_volatile(&mut (*self.view).unload, 1);
                let _ = UnmapViewOfFile(windows::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS {
                    Value: self.view as *mut c_void,
                });
            }
            if !self.h_map.0.is_null() {
                let _ = CloseHandle(self.h_map);
            }
        }
    }
}

pub struct InGameEspManager {
    sessions: HashMap<u32, InGameEspSession>,
}

impl InGameEspManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn is_pid_hooked(&self, pid: u32) -> bool {
        self.sessions.get(&pid).is_some_and(InGameEspSession::is_hooked)
    }

    pub fn update_pid(
        &mut self,
        pid: u32,
        presets: &[InGamePresetSpec],
        shapes: &[InGameDrawCmd],
    ) -> (bool, String) {
        if !self.sessions.contains_key(&pid) {
            match InGameEspSession::open_or_create(pid) {
                Ok(sess) => {
                    self.sessions.insert(pid, sess);
                }
                Err(err) => return (false, format!("Shared mem error: {err}")),
            }
        }
        let sess = self.sessions.get_mut(&pid).unwrap();
        sess.ensure_injected();
        sess.write_frame(!presets.is_empty() || !shapes.is_empty(), presets, shapes);
        (sess.is_hooked(), sess.status_text())
    }

    pub fn deactivate_unused(&mut self, active_pids: &[u32]) {
        for (&pid, sess) in self.sessions.iter_mut() {
            if !active_pids.contains(&pid) {
                sess.set_inactive();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;

    #[test]
    fn ingame_abi_matches_cpp_layout() {
        assert_eq!(size_of::<InGameValueSource>(), 80);
        assert_eq!(size_of::<InGamePresetSpec>(), 2160);
        assert_eq!(size_of::<InGameDrawCmd>(), 96);
        assert_eq!(size_of::<InGameEspShared>(), 66496);
        assert_eq!(offset_of!(InGameEspShared, presets), 64);
        assert_eq!(offset_of!(InGameEspShared, shapes), 17344);
    }
}
