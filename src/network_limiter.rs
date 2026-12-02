#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NetworkDirectionConfig {
    pub delay_ms: u32,
    pub loss_percent: f32,
    pub bandwidth_kbps: u32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WeakNetworkConfig {
    pub process_name: String,
    pub inbound: NetworkDirectionConfig,
    pub outbound: NetworkDirectionConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkProcessOption {
    pub exe_name: String,
    pub active_sockets: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransportProto {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ParsedIpPacket {
    pub is_loopback: bool,
    pub proto: Option<TransportProto>,
    pub local_port: Option<u16>,
}

pub(crate) fn normalize_process_match_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let base = trimmed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(trimmed)
        .trim();
    if base.is_empty() {
        return String::new();
    }
    let lower = base.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        lower
    } else {
        format!("{lower}.exe")
    }
}

pub(crate) fn parse_ip_packet(pkt: &[u8], inbound: bool) -> ParsedIpPacket {
    if pkt.is_empty() {
        return ParsedIpPacket {
            is_loopback: false,
            proto: None,
            local_port: None,
        };
    }

    let version = pkt[0] >> 4;
    match version {
        4 if pkt.len() >= 20 => {
            let ihl = ((pkt[0] & 0x0f) as usize) * 4;
            if ihl < 20 || ihl > pkt.len() {
                return ParsedIpPacket {
                    is_loopback: false,
                    proto: None,
                    local_port: None,
                };
            }
            let is_loopback = pkt[12] == 127 || pkt[16] == 127;
            let (proto, local_port) = parse_transport_header(pkt[9], &pkt[ihl..], inbound);
            ParsedIpPacket {
                is_loopback,
                proto,
                local_port,
            }
        }
        6 if pkt.len() >= 40 => {
            let is_ipv6_loopback =
                |addr: &[u8]| addr.len() == 16 && addr[..15].iter().all(|&b| b == 0) && addr[15] == 1;
            let is_loopback = is_ipv6_loopback(&pkt[8..24]) || is_ipv6_loopback(&pkt[24..40]);
            let mut next_hdr = pkt[6];
            let mut offset = 40usize;
            for _ in 0..8 {
                match next_hdr {
                    0 | 43 | 60 => {
                        if offset + 2 > pkt.len() {
                            return ParsedIpPacket {
                                is_loopback,
                                proto: None,
                                local_port: None,
                            };
                        }
                        let hdr_len = (pkt[offset + 1] as usize + 1) * 8;
                        next_hdr = pkt[offset];
                        offset = offset.saturating_add(hdr_len);
                    }
                    44 => {
                        if offset + 8 > pkt.len() {
                            return ParsedIpPacket {
                                is_loopback,
                                proto: None,
                                local_port: None,
                            };
                        }
                        next_hdr = pkt[offset];
                        offset = offset.saturating_add(8);
                    }
                    51 => {
                        if offset + 2 > pkt.len() {
                            return ParsedIpPacket {
                                is_loopback,
                                proto: None,
                                local_port: None,
                            };
                        }
                        let hdr_len = (pkt[offset + 1] as usize + 2) * 4;
                        next_hdr = pkt[offset];
                        offset = offset.saturating_add(hdr_len);
                    }
                    _ => break,
                }
            }
            let transport = pkt.get(offset..).unwrap_or(&[]);
            let (proto, local_port) = parse_transport_header(next_hdr, transport, inbound);
            ParsedIpPacket {
                is_loopback,
                proto,
                local_port,
            }
        }
        _ => ParsedIpPacket {
            is_loopback: false,
            proto: None,
            local_port: None,
        },
    }
}

fn parse_transport_header(
    proto_num: u8,
    payload: &[u8],
    inbound: bool,
) -> (Option<TransportProto>, Option<u16>) {
    let proto = match proto_num {
        6 => TransportProto::Tcp,
        17 => TransportProto::Udp,
        _ => return (None, None),
    };
    if payload.len() < 4 {
        return (Some(proto), None);
    }
    let src_port = u16::from_be_bytes([payload[0], payload[1]]);
    let dst_port = u16::from_be_bytes([payload[2], payload[3]]);
    let local_port = if inbound { dst_port } else { src_port };
    (Some(proto), Some(local_port))
}

#[cfg(windows)]
mod windows_limiter {
    use super::*;
    use std::{
        cmp::Reverse,
        collections::{BinaryHeap, HashMap, HashSet},
        ffi::CString,
        path::Path,
        sync::{
            Arc, Condvar, Mutex,
            atomic::{AtomicBool, Ordering},
        },
        thread::{self, JoinHandle},
        time::{Duration, Instant},
    };

    use anyhow::{Context, Result, bail};
    use once_cell::sync::Lazy;
    use windows::Win32::{
        NetworkManagement::IpHelper::{
            GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6TABLE_OWNER_PID,
            MIB_TCPTABLE_OWNER_PID, MIB_UDP6TABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID,
            TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
        },
        Networking::WinSock::{AF_INET, AF_INET6},
    };

    const WINDIVERT_LAYER_NETWORK: i32 = 0;
    const WINDIVERT_PARAM_QUEUE_LEN: i32 = 0;
    const WINDIVERT_PARAM_QUEUE_TIME: i32 = 1;
    const WINDIVERT_DIRECTION_INBOUND: u8 = 1;
    const INVALID_HANDLE_VALUE: isize = -1;
    const MAX_QUEUED_PACKETS: usize = 4096;
    const PACKET_BUFFER_SIZE: usize = 65536;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct WinDivertAddress {
        if_idx: u32,
        sub_if_idx: u32,
        direction: u8,
    }

    struct WinDivertApi {
        _lib: libloading::Library,
        open: unsafe extern "system" fn(*const i8, i32, i16, u64) -> isize,
        recv: unsafe extern "system" fn(isize, *mut u8, u32, *mut WinDivertAddress, *mut u32) -> i32,
        send: unsafe extern "system" fn(
            isize,
            *const u8,
            u32,
            *const WinDivertAddress,
            *mut u32,
        ) -> i32,
        close: unsafe extern "system" fn(isize) -> i32,
        calc_checksums: unsafe extern "system" fn(*mut u8, u32, u64) -> u32,
        set_param: unsafe extern "system" fn(isize, i32, u64) -> i32,
    }

    unsafe impl Send for WinDivertApi {}
    unsafe impl Sync for WinDivertApi {}

    impl WinDivertApi {
        fn load(dll_path: &Path) -> Result<Self> {
            let lib = unsafe { libloading::Library::new(dll_path) }.with_context(|| {
                format!("Failed to load WinDivert library at {}", dll_path.display())
            })?;
            unsafe {
                let open = *lib.get::<unsafe extern "system" fn(*const i8, i32, i16, u64) -> isize>(b"WinDivertOpen")?;
                let recv = *lib.get::<unsafe extern "system" fn(isize, *mut u8, u32, *mut WinDivertAddress, *mut u32) -> i32>(b"WinDivertRecv")?;
                let send = *lib.get::<unsafe extern "system" fn(isize, *const u8, u32, *const WinDivertAddress, *mut u32) -> i32>(b"WinDivertSend")?;
                let close = *lib.get::<unsafe extern "system" fn(isize) -> i32>(b"WinDivertClose")?;
                let calc_checksums = *lib.get::<unsafe extern "system" fn(*mut u8, u32, u64) -> u32>(b"WinDivertHelperCalcChecksums")?;
                let set_param = *lib.get::<unsafe extern "system" fn(isize, i32, u64) -> i32>(b"WinDivertSetParam")?;
                Ok(Self {
                    _lib: lib,
                    open,
                    recv,
                    send,
                    close,
                    calc_checksums,
                    set_param,
                })
            }
        }
    }

    #[derive(Clone)]
    struct PortBitset([u64; 1024]);

    impl Default for PortBitset {
        fn default() -> Self {
            Self([0u64; 1024])
        }
    }

    impl PortBitset {
        fn clear(&mut self) {
            self.0.fill(0);
        }

        #[inline]
        fn insert(&mut self, port: u16) {
            let idx = (port as usize) >> 6;
            let bit = 1u64 << (port & 63);
            self.0[idx] |= bit;
        }

        #[inline]
        fn contains(&self, port: u16) -> bool {
            let idx = (port as usize) >> 6;
            let bit = 1u64 << (port & 63);
            (self.0[idx] & bit) != 0
        }
    }

    struct ProcessPortMatcher {
        normalized_exe: String,
        tcp_ports: PortBitset,
        udp_ports: PortBitset,
        last_refresh: Instant,
    }

    impl ProcessPortMatcher {
        fn new(process_name: &str) -> Self {
            let mut matcher = Self {
                normalized_exe: normalize_process_match_name(process_name),
                tcp_ports: PortBitset::default(),
                udp_ports: PortBitset::default(),
                last_refresh: Instant::now() - Duration::from_secs(10),
            };
            if !matcher.normalized_exe.is_empty() {
                matcher.refresh();
            }
            matcher
        }

        fn set_target(&mut self, process_name: &str) {
            let normalized = normalize_process_match_name(process_name);
            if normalized != self.normalized_exe {
                self.normalized_exe = normalized;
                self.tcp_ports.clear();
                self.udp_ports.clear();
                self.last_refresh = Instant::now() - Duration::from_secs(10);
                if !self.normalized_exe.is_empty() {
                    self.refresh();
                }
            }
        }

        fn refresh(&mut self) {
            self.last_refresh = Instant::now();
            self.tcp_ports.clear();
            self.udp_ports.clear();
            if self.normalized_exe.is_empty() {
                return;
            }

            let Ok(processes) = crate::memory_debugger::debugger::list_processes() else {
                return;
            };
            let target_pids: HashSet<u32> = processes
                .into_iter()
                .filter(|(_, name)| normalize_process_match_name(name) == self.normalized_exe)
                .map(|(pid, _)| pid)
                .collect();
            if target_pids.is_empty() {
                return;
            }

            for_each_socket_owner(|proto, pid, port| {
                if target_pids.contains(&pid) {
                    match proto {
                        TransportProto::Tcp => self.tcp_ports.insert(port),
                        TransportProto::Udp => self.udp_ports.insert(port),
                    }
                }
            });
        }

        fn matches_packet(&mut self, parsed: ParsedIpPacket) -> bool {
            if self.normalized_exe.is_empty() {
                return true;
            }
            let (Some(proto), Some(port)) = (parsed.proto, parsed.local_port) else {
                return false;
            };
            if port == 0 {
                return false;
            }
            let age = self.last_refresh.elapsed();
            if age >= Duration::from_millis(40) {
                self.refresh();
            }
            let owned = match proto {
                TransportProto::Tcp => self.tcp_ports.contains(port),
                TransportProto::Udp => self.udp_ports.contains(port),
            };
            if owned {
                return true;
            }
            // Fast fallback refresh on brand-new ephemeral connections so the very first SYN/UDP packet is caught.
            if age >= Duration::from_millis(2) {
                self.refresh();
                return match proto {
                    TransportProto::Tcp => self.tcp_ports.contains(port),
                    TransportProto::Udp => self.udp_ports.contains(port),
                };
            }
            false
        }
    }

    fn for_each_socket_owner<F>(mut visit: F)
    where
        F: FnMut(TransportProto, u32, u16),
    {
        unsafe {
            let mut size = 0u32;
            let _ = GetExtendedTcpTable(
                None,
                &mut size,
                false,
                AF_INET.0 as u32,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );
            if size > 0 {
                let mut buf = vec![0u8; size as usize + 64];
                let mut actual = buf.len() as u32;
                if GetExtendedTcpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut actual,
                    false,
                    AF_INET.0 as u32,
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                ) == 0
                {
                    let table = &*(buf.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>());
                    let rows = std::slice::from_raw_parts(
                        table.table.as_ptr(),
                        table.dwNumEntries as usize,
                    );
                    for row in rows {
                        let port = u16::from_be(row.dwLocalPort as u16);
                        visit(TransportProto::Tcp, row.dwOwningPid, port);
                    }
                }
            }

            let mut size6 = 0u32;
            let _ = GetExtendedTcpTable(
                None,
                &mut size6,
                false,
                AF_INET6.0 as u32,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );
            if size6 > 0 {
                let mut buf = vec![0u8; size6 as usize + 64];
                let mut actual = buf.len() as u32;
                if GetExtendedTcpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut actual,
                    false,
                    AF_INET6.0 as u32,
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                ) == 0
                {
                    let table = &*(buf.as_ptr().cast::<MIB_TCP6TABLE_OWNER_PID>());
                    let rows = std::slice::from_raw_parts(
                        table.table.as_ptr(),
                        table.dwNumEntries as usize,
                    );
                    for row in rows {
                        let port = u16::from_be(row.dwLocalPort as u16);
                        visit(TransportProto::Tcp, row.dwOwningPid, port);
                    }
                }
            }

            let mut udp_size = 0u32;
            let _ = GetExtendedUdpTable(
                None,
                &mut udp_size,
                false,
                AF_INET.0 as u32,
                UDP_TABLE_OWNER_PID,
                0,
            );
            if udp_size > 0 {
                let mut buf = vec![0u8; udp_size as usize + 64];
                let mut actual = buf.len() as u32;
                if GetExtendedUdpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut actual,
                    false,
                    AF_INET.0 as u32,
                    UDP_TABLE_OWNER_PID,
                    0,
                ) == 0
                {
                    let table = &*(buf.as_ptr().cast::<MIB_UDPTABLE_OWNER_PID>());
                    let rows = std::slice::from_raw_parts(
                        table.table.as_ptr(),
                        table.dwNumEntries as usize,
                    );
                    for row in rows {
                        let port = u16::from_be(row.dwLocalPort as u16);
                        visit(TransportProto::Udp, row.dwOwningPid, port);
                    }
                }
            }

            let mut udp_size6 = 0u32;
            let _ = GetExtendedUdpTable(
                None,
                &mut udp_size6,
                false,
                AF_INET6.0 as u32,
                UDP_TABLE_OWNER_PID,
                0,
            );
            if udp_size6 > 0 {
                let mut buf = vec![0u8; udp_size6 as usize + 64];
                let mut actual = buf.len() as u32;
                if GetExtendedUdpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut actual,
                    false,
                    AF_INET6.0 as u32,
                    UDP_TABLE_OWNER_PID,
                    0,
                ) == 0
                {
                    let table = &*(buf.as_ptr().cast::<MIB_UDP6TABLE_OWNER_PID>());
                    let rows = std::slice::from_raw_parts(
                        table.table.as_ptr(),
                        table.dwNumEntries as usize,
                    );
                    for row in rows {
                        let port = u16::from_be(row.dwLocalPort as u16);
                        visit(TransportProto::Udp, row.dwOwningPid, port);
                    }
                }
            }
        }
    }

    pub fn list_running_network_processes() -> Vec<NetworkProcessOption> {
        let Ok(processes) = crate::memory_debugger::debugger::list_processes() else {
            return Vec::new();
        };
        let mut pid_counts: HashMap<u32, usize> = HashMap::new();
        for_each_socket_owner(|_, pid, _| {
            *pid_counts.entry(pid).or_insert(0) += 1;
        });

        let mut merged: HashMap<String, (String, usize)> = HashMap::new();
        for (pid, exe_name) in processes {
            let trimmed = exe_name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_ascii_lowercase();
            let count = pid_counts.get(&pid).copied().unwrap_or(0);
            merged
                .entry(key)
                .and_modify(|entry| entry.1 += count)
                .or_insert_with(|| (trimmed.to_owned(), count));
        }

        let mut list: Vec<NetworkProcessOption> = merged
            .into_values()
            .map(|(exe_name, active_sockets)| NetworkProcessOption {
                exe_name,
                active_sockets,
            })
            .collect();
        list.sort_by(|a, b| {
            let a_active = a.active_sockets > 0;
            let b_active = b.active_sockets > 0;
            b_active
                .cmp(&a_active)
                .then_with(|| a.exe_name.to_ascii_lowercase().cmp(&b.exe_name.to_ascii_lowercase()))
        });
        list
    }

    struct QueuedPacket {
        due: Instant,
        seq: u64,
        data: Vec<u8>,
        addr: WinDivertAddress,
    }

    impl PartialEq for QueuedPacket {
        fn eq(&self, other: &Self) -> bool {
            self.due == other.due && self.seq == other.seq
        }
    }

    impl Eq for QueuedPacket {}

    impl PartialOrd for QueuedPacket {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for QueuedPacket {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.due.cmp(&other.due).then_with(|| self.seq.cmp(&other.seq))
        }
    }

    struct PacketQueueState {
        heap: BinaryHeap<Reverse<QueuedPacket>>,
    }

    struct ActiveWeakNetworkSession {
        api: Arc<WinDivertApi>,
        handle: isize,
        stop_flag: Arc<AtomicBool>,
        config: Arc<parking_lot::Mutex<WeakNetworkConfig>>,
        queue_pair: Arc<(Mutex<PacketQueueState>, Condvar)>,
        send_thread: Option<JoinHandle<()>>,
        recv_thread: Option<JoinHandle<()>>,
    }

    impl ActiveWeakNetworkSession {
        fn stop_and_join(mut self) {
            self.stop_flag.store(true, Ordering::Release);
            {
                let (lock, cvar) = &*self.queue_pair;
                if let Ok(mut guard) = lock.lock() {
                    guard.heap.clear();
                }
                cvar.notify_all();
            }
            if let Some(handle) = self.send_thread.take() {
                let _ = handle.join();
            }
            unsafe {
                let _ = (self.api.close)(self.handle);
            }
            if let Some(handle) = self.recv_thread.take() {
                let _ = handle.join();
            }
        }
    }

    static ACTIVE_SESSION: Lazy<parking_lot::Mutex<Option<ActiveWeakNetworkSession>>> =
        Lazy::new(|| parking_lot::Mutex::new(None));

    pub fn is_weak_network_active() -> bool {
        ACTIVE_SESSION.lock().is_some()
    }

    pub fn stop_weak_network() {
        let session = ACTIVE_SESSION.lock().take();
        if let Some(session) = session {
            session.stop_and_join();
        }
    }

    #[inline]
    fn xorshift64(state: &mut u64) -> u64 {
        let mut x = *state;
        if x == 0 {
            x = 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        x
    }

    pub fn start_or_update_weak_network(config: WeakNetworkConfig) -> Result<()> {
        let mut session_guard = ACTIVE_SESSION.lock();
        if let Some(session) = session_guard.as_ref() {
            *session.config.lock() = config;
            return Ok(());
        }

        if !crate::platform::is_running_as_admin() {
            bail!("Packet filter (WinDivert) requires running MacroNest as Administrator.");
        }

        let paths = crate::storage::AppPaths::discover()?;
        #[cfg(target_arch = "x86_64")]
        paths.ensure_windivert_runtime_files()?;
        if !paths.windivert_dll.exists() {
            bail!(
                "WinDivert64.dll was not found at {}.",
                paths.windivert_dll.display()
            );
        }

        let api = Arc::new(WinDivertApi::load(&paths.windivert_dll)?);
        let filter = CString::new("true").expect("valid static filter");
        let handle = unsafe { (api.open)(filter.as_ptr(), WINDIVERT_LAYER_NETWORK, 0, 0) };
        if handle == INVALID_HANDLE_VALUE || handle == 0 {
            let err = std::io::Error::last_os_error();
            bail!("WinDivertOpen failed: {err}");
        }
        unsafe {
            let _ = (api.set_param)(handle, WINDIVERT_PARAM_QUEUE_LEN, 4096);
            let _ = (api.set_param)(handle, WINDIVERT_PARAM_QUEUE_TIME, 2000);
        }

        let stop_flag = Arc::new(AtomicBool::new(false));
        let shared_config = Arc::new(parking_lot::Mutex::new(config));
        let queue_pair = Arc::new((
            Mutex::new(PacketQueueState {
                heap: BinaryHeap::new(),
            }),
            Condvar::new(),
        ));

        let send_thread = {
            let api = Arc::clone(&api);
            let stop_flag = Arc::clone(&stop_flag);
            let queue_pair = Arc::clone(&queue_pair);
            thread::spawn(move || {
                let (lock, cvar) = &*queue_pair;
                loop {
                    let mut guard = match lock.lock() {
                        Ok(g) => g,
                        Err(_) => break,
                    };
                    loop {
                        if stop_flag.load(Ordering::Acquire) {
                            return;
                        }
                        if let Some(Reverse(top)) = guard.heap.peek() {
                            let now = Instant::now();
                            if top.due <= now {
                                break;
                            }
                            let wait = top.due - now;
                            let (next_guard, _) = match cvar.wait_timeout(guard, wait) {
                                Ok(res) => res,
                                Err(_) => return,
                            };
                            guard = next_guard;
                        } else {
                            guard = match cvar.wait(guard) {
                                Ok(g) => g,
                                Err(_) => return,
                            };
                        }
                    }
                    let Some(Reverse(mut pkt)) = guard.heap.pop() else {
                        continue;
                    };
                    drop(guard);
                    unsafe {
                        let _ = (api.calc_checksums)(pkt.data.as_mut_ptr(), pkt.data.len() as u32, 0);
                        let mut sent = 0u32;
                        let _ = (api.send)(
                            handle,
                            pkt.data.as_ptr(),
                            pkt.data.len() as u32,
                            &pkt.addr,
                            &mut sent,
                        );
                    }
                }
            })
        };

        let recv_thread = {
            let api = Arc::clone(&api);
            let stop_flag = Arc::clone(&stop_flag);
            let shared_config = Arc::clone(&shared_config);
            let queue_pair = Arc::clone(&queue_pair);
            thread::spawn(move || {
                let mut buf = vec![0u8; PACKET_BUFFER_SIZE];
                let mut seq = 0u64;
                let mut next_in_slot = Instant::now();
                let mut next_out_slot = Instant::now();
                let mut rng_state = 0x4D41_4352_4F4E_4553u64
                    ^ (Instant::now().elapsed().as_nanos() as u64);
                let mut matcher = {
                    let cfg = shared_config.lock();
                    ProcessPortMatcher::new(&cfg.process_name)
                };

                while !stop_flag.load(Ordering::Acquire) {
                    let mut read_len = 0u32;
                    let mut addr = WinDivertAddress {
                        if_idx: 0,
                        sub_if_idx: 0,
                        direction: 0,
                    };
                    let ok = unsafe {
                        (api.recv)(
                            handle,
                            buf.as_mut_ptr(),
                            buf.len() as u32,
                            &mut addr,
                            &mut read_len,
                        )
                    };
                    if ok == 0 || read_len == 0 {
                        if stop_flag.load(Ordering::Acquire) {
                            break;
                        }
                        continue;
                    }
                    if stop_flag.load(Ordering::Acquire) {
                        break;
                    }

                    let pkt_slice = &buf[..read_len as usize];
                    let inbound = addr.direction == WINDIVERT_DIRECTION_INBOUND;
                    let parsed = parse_ip_packet(pkt_slice, inbound);

                    // Always forward loopback untouched so local IPC / ADB / MacroNest bridge is unaffected.
                    if parsed.is_loopback {
                        unsafe {
                            let mut sent = 0u32;
                            let _ = (api.send)(handle, pkt_slice.as_ptr(), read_len, &addr, &mut sent);
                        }
                        continue;
                    }

                    let cfg = shared_config.lock().clone();
                    matcher.set_target(&cfg.process_name);
                    if !matcher.matches_packet(parsed) {
                        unsafe {
                            let mut sent = 0u32;
                            let _ = (api.send)(handle, pkt_slice.as_ptr(), read_len, &addr, &mut sent);
                        }
                        continue;
                    }

                    let dir_cfg = if inbound { cfg.inbound } else { cfg.outbound };
                    let loss = dir_cfg.loss_percent.clamp(0.0, 100.0);
                    if loss >= 100.0 {
                        continue;
                    }
                    if loss > 0.0 {
                        let sample = (xorshift64(&mut rng_state) as f64 / u64::MAX as f64) * 100.0;
                        if sample < loss as f64 {
                            continue;
                        }
                    }

                    if dir_cfg.delay_ms == 0 && dir_cfg.bandwidth_kbps == 0 {
                        unsafe {
                            let mut sent = 0u32;
                            let _ = (api.send)(handle, pkt_slice.as_ptr(), read_len, &addr, &mut sent);
                        }
                        continue;
                    }

                    let now = Instant::now();
                    let mut due = now + Duration::from_millis(dir_cfg.delay_ms as u64);
                    if dir_cfg.bandwidth_kbps > 0 {
                        let next_slot = if inbound {
                            &mut next_in_slot
                        } else {
                            &mut next_out_slot
                        };
                        if due < *next_slot {
                            due = *next_slot;
                        }
                        let tx_secs = (read_len as f64 * 8.0)
                            / (dir_cfg.bandwidth_kbps as f64 * 1000.0);
                        *next_slot = due + Duration::from_secs_f64(tx_secs);
                    }

                    seq = seq.wrapping_add(1);
                    let (lock, cvar) = &*queue_pair;
                    if let Ok(mut guard) = lock.lock() {
                        if guard.heap.len() < MAX_QUEUED_PACKETS {
                            guard.heap.push(Reverse(QueuedPacket {
                                due,
                                seq,
                                data: pkt_slice.to_vec(),
                                addr,
                            }));
                            cvar.notify_one();
                        }
                    }
                }
            })
        };

        *session_guard = Some(ActiveWeakNetworkSession {
            api,
            handle,
            stop_flag,
            config: shared_config,
            queue_pair,
            send_thread: Some(send_thread),
            recv_thread: Some(recv_thread),
        });
        Ok(())
    }
}

#[cfg(not(windows))]
mod windows_limiter {
    use super::*;
    use anyhow::{Result, bail};

    pub fn list_running_network_processes() -> Vec<NetworkProcessOption> {
        Vec::new()
    }

    pub fn is_weak_network_active() -> bool {
        false
    }

    pub fn stop_weak_network() {}

    pub fn start_or_update_weak_network(_config: WeakNetworkConfig) -> Result<()> {
        bail!("Packet filter is only supported on Windows.")
    }
}

pub use windows_limiter::{
    is_weak_network_active, list_running_network_processes, start_or_update_weak_network,
    stop_weak_network,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_process_match_name() {
        assert_eq!(normalize_process_match_name(""), "");
        assert_eq!(normalize_process_match_name("  chrome  "), "chrome.exe");
        assert_eq!(
            normalize_process_match_name("C:\\Games\\RobloxPlayerBeta.EXE"),
            "robloxplayerbeta.exe"
        );
    }

    #[test]
    fn test_parse_ipv4_tcp_udp_and_loopback() {
        // Minimal 20-byte IPv4 header + 4 bytes TCP ports (src 50123 -> dst 443)
        let mut pkt = vec![0u8; 24];
        pkt[0] = 0x45; // v4, ihl=5 (20 bytes)
        pkt[9] = 6; // TCP
        pkt[12..16].copy_from_slice(&[192, 168, 1, 10]);
        pkt[16..20].copy_from_slice(&[1, 1, 1, 1]);
        pkt[20..22].copy_from_slice(&50123u16.to_be_bytes());
        pkt[22..24].copy_from_slice(&443u16.to_be_bytes());

        let out = parse_ip_packet(&pkt, false);
        assert!(!out.is_loopback);
        assert_eq!(out.proto, Some(TransportProto::Tcp));
        assert_eq!(out.local_port, Some(50123));

        let inc = parse_ip_packet(&pkt, true);
        assert!(!inc.is_loopback);
        assert_eq!(inc.proto, Some(TransportProto::Tcp));
        assert_eq!(inc.local_port, Some(443));

        // Loopback source 127.0.0.1 + UDP
        pkt[9] = 17;
        pkt[12..16].copy_from_slice(&[127, 0, 0, 1]);
        let lo = parse_ip_packet(&pkt, false);
        assert!(lo.is_loopback);
        assert_eq!(lo.proto, Some(TransportProto::Udp));
    }

    #[test]
    fn test_parse_ipv6_udp_and_loopback() {
        // 40-byte IPv6 header + 4 bytes UDP ports (src 12000 -> dst 3478)
        let mut pkt = vec![0u8; 44];
        pkt[0] = 0x60; // IPv6
        pkt[6] = 17; // UDP
        pkt[8..24].copy_from_slice(&[0x20, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]);
        pkt[24..40].copy_from_slice(&[0x26, 6, 0x47, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        pkt[40..42].copy_from_slice(&12000u16.to_be_bytes());
        pkt[42..44].copy_from_slice(&3478u16.to_be_bytes());

        let out = parse_ip_packet(&pkt, false);
        assert!(!out.is_loopback);
        assert_eq!(out.proto, Some(TransportProto::Udp));
        assert_eq!(out.local_port, Some(12000));

        pkt[39] = 1;
        pkt[24..39].fill(0); // ::1 dst
        let lo = parse_ip_packet(&pkt, true);
        assert!(lo.is_loopback);
    }
}
