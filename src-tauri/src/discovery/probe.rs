use super::{interfaces::Scope, os, ports::Tier, sockets};
use crate::models::{DiscoveryBudget, DiscoverySignals, DiscoverySnapshot};
use futures_util::stream::{FuturesUnordered, StreamExt};
use std::{
    collections::HashSet,
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::{watch, Mutex},
    time::Instant,
};

/// Probes in flight at once. A /24 sweep finishes in seconds instead of the
/// old 31-per-second ceiling; each probe is a tiny socket, not a thread.
pub const CONCURRENCY: usize = 256;
/// Upper bound on hosts considered by one scan. A /24 never reaches it; it
/// stops a runaway list from turning into millions of probes.
const MAX_ADDRESSES: usize = 1024;
/// Upper bound on one scan's probe list (hosts x ports).
const MAX_PROBES: usize = 300_000;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(200);
/// Banner reading only happens on ports that answered, so a slow server never
/// holds up the rest of the scan.
const BANNER_TIMEOUT: Duration = Duration::from_millis(400);
/// A TLS handshake needs its own budget: 400ms is enough for a banner line but
/// not for key exchange on a busy NAS or router.
const TLS_TIMEOUT: Duration = Duration::from_millis(1200);
/// Default probe rate. High enough for a /24, low enough to stay polite.
pub const DEFAULT_RATE: u32 = 3000;

/// Everything the caller can tune without touching the probe code.
#[derive(Clone, Debug)]
pub struct Options {
    pub tier: Tier,
    pub connect_timeout: Duration,
    pub banner_timeout: Duration,
    /// Probes per second, spread over all hosts.
    pub rate: u32,
    /// Hard budget for the probe phase; the scan stops cleanly when it ends.
    pub budget: Duration,
    /// Single-host deep scan: only this address is planned, with every port.
    /// `None` means a whole-scope scan.
    pub target: Option<IpAddr>,
    /// Deep scans update the per-device port list only; they must not move the
    /// whole-scan budget counters or mark the snapshot partial.
    pub track_budget: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            tier: Tier::Top100,
            connect_timeout: CONNECT_TIMEOUT,
            banner_timeout: BANNER_TIMEOUT,
            rate: DEFAULT_RATE,
            budget: Duration::from_secs(8),
            target: None,
            track_budget: true,
        }
    }
}

impl Options {
    /// Reads the optional operator overrides once per scan.
    pub fn from_env() -> Self {
        let mut options = Self::default();
        if let Ok(value) = std::env::var("FRPC_DISCOVERY_RATE") {
            if let Ok(rate) = value.trim().parse::<u32>() {
                options.rate = rate.clamp(1, 200_000);
            }
        }
        if let Ok(value) = std::env::var("FRPC_DISCOVERY_TIER") {
            if let Some(tier) = Tier::parse(value.trim()) {
                options.tier = tier;
            }
        }
        options
    }
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

/// Token bucket shared by every probe, so the rate limit is global instead of
/// a per-socket sleep that used to cap the whole scan at 31 probes/second.
struct RateLimiter {
    rate: f64,
    burst: f64,
    inner: Mutex<Bucket>,
}

impl RateLimiter {
    fn new(rate: u32) -> Self {
        let rate = f64::from(rate.max(1));
        let burst = (rate / 4.0).max(1.0);
        Self {
            rate,
            burst,
            inner: Mutex::new(Bucket {
                tokens: burst,
                last: Instant::now(),
            }),
        }
    }

    /// Returns false when the caller should stop waiting (cancelled).
    async fn acquire(&self, cancel: &mut watch::Receiver<bool>) -> bool {
        loop {
            if *cancel.borrow() {
                return false;
            }
            let wait = {
                let mut bucket = self.inner.lock().await;
                let now = Instant::now();
                let elapsed = now.saturating_duration_since(bucket.last).as_secs_f64();
                bucket.last = now;
                bucket.tokens = (bucket.tokens + elapsed * self.rate).min(self.burst);
                if bucket.tokens >= 1.0 {
                    bucket.tokens -= 1.0;
                    return true;
                }
                Duration::from_secs_f64(((1.0 - bucket.tokens) / self.rate).min(1.0))
            };
            tokio::select! {
                _ = tokio::time::sleep(wait) => {}
                _ = cancel.changed() => return false,
            }
        }
    }
}

/// Value for the HTTP `Host` header. IPv6 literals need brackets, and the port
/// must not be used here: a wrong host makes some servers answer 400/501.
fn http_authority(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("[{address}]"),
    }
}

fn http_probe_request(ip: IpAddr) -> String {
    format!(
        "GET / HTTP/1.0\r\nHost: {}\r\nUser-Agent: frpc-desktop\r\nConnection: close\r\n\r\n",
        http_authority(ip)
    )
}

/// Minimal SMB2 NEGOTIATE request. The response carries the Windows build in
/// its NTLMSSP challenge, which is the only reliable version source.
fn smb_negotiate() -> Vec<u8> {
    let dialects: [u16; 5] = [0x0202, 0x0210, 0x0300, 0x0302, 0x0311];
    let body_len = 36 + dialects.len() * 2;
    let total = 64 + body_len;
    let mut packet = Vec::with_capacity(4 + total);
    packet.extend_from_slice(&[0, (total >> 16) as u8, (total >> 8) as u8, total as u8]);
    packet.extend_from_slice(b"\xfeSMB");
    packet.extend_from_slice(&64u16.to_le_bytes());
    packet.extend_from_slice(&0u16.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&0u16.to_le_bytes());
    packet.extend_from_slice(&1u16.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&0u64.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&0u64.to_le_bytes());
    packet.extend_from_slice(&[0u8; 16]);
    packet.extend_from_slice(&36u16.to_le_bytes());
    packet.extend_from_slice(&(dialects.len() as u16).to_le_bytes());
    packet.extend_from_slice(&1u16.to_le_bytes());
    packet.extend_from_slice(&0u16.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&[0u8; 16]);
    packet.extend_from_slice(&0u64.to_le_bytes());
    for dialect in dialects {
        packet.extend_from_slice(&dialect.to_le_bytes());
    }
    packet
}

/// What can be learned from a port once it accepted a connection.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Banner {
    Ssh,
    Http,
    Tls,
    Smb,
    Vnc,
    None,
}

fn banner_kind(port: u16) -> Banner {
    match port {
        22 => Banner::Ssh,
        80 | 81 | 631 | 3000 | 5000 | 5001 | 8000 | 8008 | 8080 | 8081 | 8086 | 8090 | 8888
        | 9000 | 9090 | 32400 => Banner::Http,
        443 | 8443 | 9443 | 7443 => Banner::Tls,
        445 | 139 => Banner::Smb,
        5900 => Banner::Vnc,
        _ => Banner::None,
    }
}

/// Builds the probe list for the current snapshot. Hosts come from whatever
/// the passive sources and the active sweep already found; a port tier decides
/// how many ports each host gets.
fn plan(
    snapshot: &mut DiscoverySnapshot,
    tier: Tier,
    target: Option<IpAddr>,
    track_budget: bool,
) -> (Vec<(IpAddr, u16)>, HashSet<(IpAddr, u16)>) {
    let mut candidates: Vec<IpAddr> = snapshot
        .devices
        .iter()
        .flat_map(|d| d.addresses.iter().filter_map(|a| a.address.parse().ok()))
        .filter(|address| target.is_none_or(|only| only == *address))
        .collect();
    candidates.sort_by_key(|ip| ip.to_string());
    candidates.dedup();
    // A deep scan starts from a host card, so the target must be planned even
    // when this round's sources did not independently observe it.
    if let Some(only) = target {
        if !candidates.contains(&only) {
            candidates.push(only);
        }
    }
    if track_budget {
        snapshot.budget.candidate_addresses = candidates.len();
    }
    if candidates.len() > MAX_ADDRESSES {
        candidates.truncate(MAX_ADDRESSES);
        if track_budget {
            super::merge::truncated(snapshot, "candidateLimit");
        }
    }

    let mut unique = HashSet::new();
    let mut tasks: Vec<(IpAddr, u16)> = Vec::new();
    // Announced services are verified first so their evidence is never lost to
    // a budget cut.
    let mut announced: Vec<(IpAddr, u16)> = snapshot
        .devices
        .iter()
        .flat_map(|device| {
            device
                .services
                .iter()
                .filter(|service| service.transport == "tcp" && !service.expired)
                .filter_map(|service| {
                    let address = service.target_address.parse().ok()?;
                    if target.is_some_and(|only| only != address) {
                        return None;
                    }
                    Some((address, service.port))
                })
        })
        .collect();
    announced.sort_by_key(|(ip, port)| (ip.to_string(), *port));
    for target in announced {
        if unique.insert(target) {
            tasks.push(target);
        }
    }
    let announced_targets: HashSet<(IpAddr, u16)> = tasks.iter().copied().collect();

    let ports = tier.ports();
    'hosts: for ip in &candidates {
        if tier == Tier::All {
            for port in 1u16..=65535 {
                if tasks.len() >= MAX_PROBES {
                    super::merge::truncated(snapshot, "probeLimit");
                    break 'hosts;
                }
                if unique.insert((*ip, port)) {
                    tasks.push((*ip, port));
                }
            }
        } else {
            for port in ports {
                if tasks.len() >= MAX_PROBES {
                    super::merge::truncated(snapshot, "probeLimit");
                    break 'hosts;
                }
                if unique.insert((*ip, *port)) {
                    tasks.push((*ip, *port));
                }
            }
        }
    }
    (tasks, announced_targets)
}

pub async fn run(
    scope: Scope,
    snapshot: &Mutex<DiscoverySnapshot>,
    cancel: watch::Receiver<bool>,
    options: Options,
) {
    let (tasks, announced) = {
        let mut snapshot = snapshot.lock().await;
        let planned = plan(
            &mut snapshot,
            options.tier,
            options.target,
            options.track_budget,
        );
        if options.track_budget {
            snapshot.budget.probes_planned = planned.0.len();
        }
        planned
    };
    if tasks.is_empty() {
        return;
    }
    let total = tasks.len();
    let track_budget = options.track_budget;
    let deadline = Instant::now() + options.budget;
    let mut watcher = cancel.clone();
    let reason = if *watcher.borrow() {
        Some("stopped")
    } else {
        // Dropping the worker also drops its pending sockets. Apply one deadline
        // to rate waits, connection attempts and banner reads alike.
        tokio::select! {
            biased;
            _ = watcher.changed() => Some("stopped"),
            _ = tokio::time::sleep_until(deadline) => Some("probeBudget"),
            _ = run_tasks(scope, snapshot, cancel, options, tasks, announced) => None,
        }
    };
    let mut snapshot = snapshot.lock().await;
    if track_budget {
        if let Some(reason) = reason {
            super::merge::warn(&mut snapshot, reason);
        }
        if snapshot.budget.probes_completed < total {
            snapshot.partial = true;
        }
    }
}

async fn run_tasks(
    scope: Scope,
    snapshot: &Mutex<DiscoverySnapshot>,
    mut cancel: watch::Receiver<bool>,
    options: Options,
    tasks: Vec<(IpAddr, u16)>,
    announced: HashSet<(IpAddr, u16)>,
) {
    let limiter = RateLimiter::new(options.rate);
    let mut futures = FuturesUnordered::new();
    for (ip, port) in tasks {
        // The number of in-flight probes is the concurrency limit: a finished
        // probe is recorded before the next one is pushed.
        while futures.len() >= CONCURRENCY {
            let Some((ip, port, result, signals)) = futures.next().await else {
                return;
            };
            let mut guard = snapshot.lock().await;
            record(&mut guard, ip, port, result, signals, &announced, &scope);
            if options.track_budget {
                guard.budget.probes_completed += 1;
            }
        }
        if !limiter.acquire(&mut cancel).await {
            return;
        }
        let scope_ref = scope.clone();
        let timeout = options.connect_timeout;
        let banner_timeout = options.banner_timeout;
        let probe_cancel = cancel.clone();
        futures.push(async move {
            let outcome =
                connect(&scope_ref, ip, port, timeout, banner_timeout, probe_cancel).await;
            (ip, port, outcome.0, outcome.1)
        });
        if options.track_budget {
            snapshot.lock().await.budget.probes_started += 1;
        }
    }

    while let Some((ip, port, result, signals)) = futures.next().await {
        let mut guard = snapshot.lock().await;
        record(&mut guard, ip, port, result, signals, &announced, &scope);
        if options.track_budget {
            guard.budget.probes_completed += 1;
        }
    }
}

async fn connect(
    scope: &Scope,
    ip: IpAddr,
    port: u16,
    timeout: Duration,
    banner_timeout: Duration,
    mut cancel: watch::Receiver<bool>,
) -> (&'static str, DiscoverySignals) {
    let empty = DiscoverySignals::default;
    if !scope.allows(ip) {
        return ("unreachable", empty());
    }
    let Some(source) = scope.source(ip) else {
        return ("unreachable", empty());
    };
    let ipv6 = ip.is_ipv6();
    let domain = if ipv6 {
        socket2::Domain::IPV6
    } else {
        socket2::Domain::IPV4
    };
    let socket =
        match socket2::Socket::new(domain, socket2::Type::STREAM, Some(socket2::Protocol::TCP)) {
            Ok(s) => s,
            Err(_) => return ("unreachable", empty()),
        };
    // IPv4: IP_UNICAST_IF already pins the egress interface. Binding the source
    // address as well made every connect wait for neighbour resolution
    // (~20ms per probe, measured on a /24), which alone destroyed the scan
    // budget. IPv6 link-local still needs the explicit source for its zone.
    let bound = !ipv6 || socket.bind(&source.into()).is_ok();
    if sockets::bind_interface(&socket, scope, ipv6).is_err()
        || !bound
        || socket.set_nonblocking(true).is_err()
    {
        return ("unreachable", empty());
    }
    let target: SocketAddr = scope.socket_address(ip, port);
    if let Err(error) = socket.connect(&target.into()) {
        if error.kind() != std::io::ErrorKind::WouldBlock
            && error.kind() != std::io::ErrorKind::Interrupted
            && error.raw_os_error() != Some(libc::EINPROGRESS)
        {
            return if error.kind() == std::io::ErrorKind::ConnectionRefused {
                ("refused", empty())
            } else {
                ("unreachable", empty())
            };
        }
    }
    let stream = match TcpStream::from_std(socket.into()) {
        Ok(s) => s,
        Err(_) => return ("unreachable", empty()),
    };
    let outcome = tokio::select! {
        _ = tokio::time::sleep(timeout) => return ("timeout", empty()),
        _ = cancel.changed() => return ("unreachable", empty()),
        result = stream.writable() => result,
    };
    if outcome.is_err() {
        return ("unreachable", empty());
    }
    match stream.take_error() {
        Ok(Some(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => ("refused", empty()),
        Ok(Some(_)) => ("unreachable", empty()),
        Ok(None) => (
            "tcpReachable",
            banner(stream, ip, port, banner_timeout, cancel).await,
        ),
        Err(_) => ("unreachable", empty()),
    }
}

/// Reads at most one short answer per reachable port. Only called for ports
/// that accepted a connection, so open services cost a few milliseconds and
/// closed ones cost nothing.
async fn banner(
    mut stream: TcpStream,
    ip: IpAddr,
    port: u16,
    timeout: Duration,
    mut cancel: watch::Receiver<bool>,
) -> DiscoverySignals {
    let mut signals = DiscoverySignals::default();
    let kind = banner_kind(port);
    if kind == Banner::None || *cancel.borrow() {
        return signals;
    }
    if kind == Banner::Tls {
        // The TLS handshake speaks for itself: no plaintext read first.
        signals.tls = super::tls::read_certificate(stream, ip, TLS_TIMEOUT).await;
        return signals;
    }
    match kind {
        Banner::Http => {
            let request = http_probe_request(ip);
            let _ = tokio::time::timeout(timeout, stream.write_all(request.as_bytes())).await;
        }
        Banner::Smb => {
            let _ = tokio::time::timeout(timeout, stream.write_all(&smb_negotiate())).await;
        }
        _ => {}
    }
    let mut buffer = vec![0u8; 8192];
    let mut read = 0usize;
    let deadline = Instant::now() + timeout;
    while read < buffer.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let outcome = tokio::select! {
            _ = cancel.changed() => break,
            result = tokio::time::timeout(remaining, stream.read(&mut buffer[read..])) => result,
        };
        match outcome {
            Ok(Ok(0)) | Err(_) => break,
            Ok(Ok(count)) => {
                read += count;
                if kind == Banner::Smb && read >= 4 {
                    let declared = 4
                        + ((usize::from(buffer[1]) << 16)
                            | (usize::from(buffer[2]) << 8)
                            | usize::from(buffer[3]));
                    if read >= declared.min(buffer.len()) {
                        break;
                    }
                }
                if kind == Banner::Http {
                    // Stop at the header block, or once a small body arrived:
                    // the title lives in the first kilobytes.
                    if buffer[..read]
                        .windows(4)
                        .any(|window| window == b"\r\n\r\n")
                        && read >= 512
                    {
                        break;
                    }
                    if read == buffer.len() {
                        break;
                    }
                } else if kind == Banner::Vnc && read >= 12 {
                    break;
                } else if kind != Banner::Smb && buffer[..read].contains(&b'\n') {
                    break;
                }
            }
            Ok(Err(_)) => break,
        }
    }
    if read == 0 {
        return signals;
    }
    match kind {
        Banner::Ssh => {
            let text = String::from_utf8_lossy(&buffer[..read]);
            signals.ssh = text.lines().next().and_then(|line| os::sanitize(line, 120));
        }
        Banner::Http => {
            let text = String::from_utf8_lossy(&buffer[..read]);
            signals.http = os::parse_http_server(&text);
            signals.http_title = os::parse_http_title(&text);
        }
        Banner::Smb => signals.smb = os::parse_smb_version(&buffer[..read]),
        // TLS is handled before reading any plaintext.
        Banner::Tls => {}
        Banner::Vnc => {
            let text = String::from_utf8_lossy(&buffer[..read]);
            signals.vnc = os::sanitize(text.lines().next().unwrap_or_default(), 32);
        }
        Banner::None => {}
    }
    signals
}

fn record(
    snapshot: &mut DiscoverySnapshot,
    ip: IpAddr,
    port: u16,
    result: &'static str,
    signals: DiscoverySignals,
    announced: &HashSet<(IpAddr, u16)>,
    scope: &Scope,
) {
    if let Some(device) = snapshot.devices.iter_mut().find(|device| {
        device
            .addresses
            .iter()
            .any(|address| address.address.parse::<IpAddr>().ok() == Some(ip))
    }) {
        if signals.ssh.is_some() {
            device.signals.ssh = signals.ssh;
        }
        if signals.http.is_some() {
            device.signals.http = signals.http;
        }
        if signals.http_title.is_some() {
            device.signals.http_title = signals.http_title;
        }
        if signals.smb.is_some() {
            device.signals.smb = signals.smb;
        }
        if signals.vnc.is_some() {
            device.signals.vnc = signals.vnc;
        }
        if signals.tls.is_some() {
            device.signals.tls = signals.tls;
        }
    }
    if let Some(service) = snapshot
        .devices
        .iter_mut()
        .flat_map(|d| d.services.iter_mut())
        .find(|s| {
            s.target_address.parse::<IpAddr>().ok() == Some(ip)
                && s.port == port
                && s.transport == "tcp"
        })
    {
        service.verification = result.into();
    } else if result == "tcpReachable" && !announced.contains(&(ip, port)) {
        let existing = snapshot.devices.iter().position(|d| {
            d.addresses
                .iter()
                .any(|a| a.address.parse::<IpAddr>().ok() == Some(ip))
        });
        let index = match existing {
            Some(index) => index,
            None if snapshot.devices.len() < super::merge::MAX_DEVICES => {
                let address = crate::models::DiscoveryAddress {
                    address: ip.to_string(),
                    family: super::interfaces::family(ip).into(),
                    zone_id: super::interfaces::zone(ip, scope.public.interface_index),
                };
                let id = format!(
                    "{}:{}:{}",
                    scope.public.scope_id,
                    ip,
                    address.zone_id.unwrap_or(0)
                );
                snapshot.devices.push(crate::models::DiscoveredDevice {
                    id: id.clone(),
                    scope_id: scope.public.scope_id.clone(),
                    name: ip.to_string(),
                    addresses: vec![address],
                    sources: vec!["tcpProbe".into()],
                    last_seen_at: super::merge::now(),
                    services: vec![],
                    expires_at: None,
                    expired: false,
                    mac: None,
                    vendor: None,
                    category: None,
                    evidence: Vec::new(),
                    os: None,
                    signals: DiscoverySignals::default(),
                });
                snapshot.devices.len() - 1
            }
            None => return,
        };
        let device = &mut snapshot.devices[index];
        {
            let name = format!("TCP {}", port);
            device.services.push(crate::models::DiscoveredService {
                id: format!("{}:tcp:{}", device.id, port),
                name: name.clone(),
                instance_names: vec![],
                target_address: ip.to_string(),
                zone_id: super::interfaces::zone(ip, scope.public.interface_index),
                port,
                transport: "tcp".into(),
                protocol_hint: port_hint(port).map(str::to_string),
                protocol_evidence: Some("portHint".into()),
                sources: vec!["tcpProbe".into()],
                verification: result.into(),
                last_seen_at: super::merge::now(),
                expires_at: None,
                expired: false,
                proxy_disabled_reason: match ip {
                    IpAddr::V6(address) => Some(if super::interfaces::link_local(address) {
                        "ipv6LinkLocal".into()
                    } else {
                        "ipv6NotValidated".into()
                    }),
                    IpAddr::V4(_) => None,
                },
            });
        }
    }
}

fn port_hint(port: u16) -> Option<&'static str> {
    match port {
        443 | 8443 => Some("https"),
        80 | 8080 => Some("http"),
        22 => Some("ssh"),
        445 => Some("smb"),
        631 => Some("ipp"),
        5900 => Some("vnc"),
        5000 | 5001 => Some("nas"),
        3306 => Some("mysql"),
        6379 => Some("redis"),
        32400 => Some("plex"),
        2375 => Some("docker"),
        _ => None,
    }
}

pub fn initial_budget() -> DiscoveryBudget {
    DiscoveryBudget::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::interfaces;

    #[test]
    fn tiers_and_scheduling_constants_are_documented() {
        assert_eq!(CONCURRENCY, 256);
        assert_eq!(CONNECT_TIMEOUT, Duration::from_millis(200));
        assert_eq!(BANNER_TIMEOUT, Duration::from_millis(400));
        assert_eq!(DEFAULT_RATE, 3000);
        assert_eq!(Options::default().tier, Tier::Top100);
    }

    #[test]
    fn http_probe_uses_the_target_address_as_host_and_reads_a_title() {
        let request = http_probe_request("10.0.0.2".parse::<IpAddr>().unwrap());
        assert!(request.starts_with("GET / HTTP/1.0\r\n"));
        assert!(request.contains("\r\nHost: 10.0.0.2\r\n"));
        assert!(request.ends_with("\r\n\r\n"));
        assert!(!request.contains("Host: 80"));
    }

    #[test]
    fn plan_covers_every_host_and_port_of_the_tier() {
        let scope = interfaces::test_scope();
        let mut snapshot = crate::discovery::new_snapshot("test", &scope);
        for address in ["192.168.4.3", "192.168.4.4"] {
            crate::discovery::merge::observe(
                &mut snapshot,
                &scope,
                crate::discovery::merge::Observation {
                    address: address.parse().unwrap(),
                    name: String::new(),
                    source: "neighbor",
                    ttl: None,
                    service: None,
                    os_hint: None,
                    mac: None,
                },
            );
        }
        let (tasks, _) = plan(&mut snapshot, Tier::Fast, None, true);
        assert_eq!(tasks.len(), 2 * super::super::ports::FAST.len());
        assert_eq!(snapshot.budget.candidate_addresses, 2);
        // IPv6 link-local hosts of the test scope are never planned twice.
        let mut unique = tasks.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), tasks.len());
    }

    #[test]
    fn a_deep_scan_plans_one_host_with_every_port() {
        let scope = interfaces::test_scope();
        let mut snapshot = crate::discovery::new_snapshot("test", &scope);
        for address in ["192.168.4.3", "192.168.4.4"] {
            crate::discovery::merge::observe(
                &mut snapshot,
                &scope,
                crate::discovery::merge::Observation {
                    address: address.parse().unwrap(),
                    name: String::new(),
                    source: "neighbor",
                    ttl: None,
                    service: None,
                    os_hint: None,
                    mac: None,
                },
            );
        }
        let only: IpAddr = "192.168.4.4".parse().unwrap();
        let (tasks, _) = plan(&mut snapshot, Tier::All, Some(only), true);
        assert_eq!(snapshot.budget.candidate_addresses, 1);
        assert_eq!(tasks.len(), 65535);
        assert!(tasks.iter().all(|(address, _)| *address == only));

        // The target may only be known from the card the user clicked, so it
        // is planned even when no source of this round observed it.
        let absent: IpAddr = "192.168.4.9".parse().unwrap();
        let (tasks, _) = plan(&mut snapshot, Tier::All, Some(absent), true);
        assert_eq!(snapshot.budget.candidate_addresses, 1);
        assert_eq!(tasks.len(), 65535);
        assert!(tasks.iter().all(|(address, _)| *address == absent));
    }

    #[test]
    fn token_bucket_allows_a_burst_then_paces() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        runtime.block_on(async {
            let limiter = RateLimiter::new(1000);
            let (tx, rx) = watch::channel(false);
            let mut cancel = rx.clone();
            let start = Instant::now();
            for _ in 0..250 {
                assert!(limiter.acquire(&mut cancel).await);
            }
            // 250 probes at 1000/s: the first 250 come out of the burst, so
            // this must stay far below the old 32ms-per-probe pace (8s).
            assert!(start.elapsed() < Duration::from_millis(500));
            drop(tx);
        });
    }

    #[tokio::test]
    async fn a_cancelled_scan_starts_no_probe_and_returns_at_once() {
        let scope = interfaces::test_scope();
        let mut snapshot = crate::discovery::new_snapshot("test", &scope);
        for address in ["192.168.4.3", "192.168.4.4", "192.168.4.5"] {
            crate::discovery::merge::observe(
                &mut snapshot,
                &scope,
                crate::discovery::merge::Observation {
                    address: address.parse().unwrap(),
                    name: String::new(),
                    source: "neighbor",
                    ttl: None,
                    service: None,
                    os_hint: None,
                    mac: None,
                },
            );
        }
        let snapshot = Mutex::new(snapshot);
        let (cancel, receiver) = watch::channel(true);
        let began = Instant::now();
        run(scope, &snapshot, receiver, Options::default()).await;
        assert!(began.elapsed() < Duration::from_millis(200));
        let snapshot = snapshot.lock().await;
        assert_eq!(snapshot.budget.probes_started, 0);
        assert!(snapshot.warnings.iter().any(|w| w == "stopped"));
        drop(cancel);
    }

    #[tokio::test]
    async fn the_rate_limiter_stops_waiting_when_cancelled() {
        let limiter = RateLimiter::new(1);
        let (cancel, mut receiver) = watch::channel(false);
        cancel.send_replace(true);
        assert!(!limiter.acquire(&mut receiver).await);
    }

    async fn interrupted_rate_wait(user_cancel: bool) {
        let scope = interfaces::test_scope();
        let mut snapshot = crate::discovery::new_snapshot("test", &scope);
        crate::discovery::merge::observe(
            &mut snapshot,
            &scope,
            crate::discovery::merge::Observation {
                address: "192.168.4.3".parse().unwrap(),
                name: String::new(),
                source: "neighbor",
                ttl: None,
                service: None,
                os_hint: None,
                mac: None,
            },
        );
        let snapshot = Mutex::new(snapshot);
        let (cancel, receiver) = watch::channel(false);
        let options = Options {
            rate: 1,
            budget: if user_cancel {
                Duration::from_secs(10)
            } else {
                Duration::from_millis(30)
            },
            ..Options::default()
        };
        let scan = run(scope, &snapshot, receiver, options);
        let signal = async {
            if user_cancel {
                tokio::time::sleep(Duration::from_millis(30)).await;
                cancel.send_replace(true);
            }
        };
        tokio::time::timeout(Duration::from_millis(500), async {
            tokio::join!(scan, signal);
        })
        .await
        .expect("rate wait must respect cancellation and the scan budget");
        let snapshot = snapshot.lock().await;
        assert_eq!(snapshot.budget.probes_started, 1);
        assert!(snapshot.budget.probes_completed < snapshot.budget.probes_planned);
        assert!(snapshot.partial);
        let reason = if user_cancel {
            "stopped"
        } else {
            "probeBudget"
        };
        assert!(snapshot.warnings.iter().any(|warning| warning == reason));
    }

    #[tokio::test]
    async fn budget_interrupts_an_in_progress_rate_wait() {
        interrupted_rate_wait(false).await;
    }

    #[tokio::test]
    async fn cancellation_interrupts_an_in_progress_rate_wait() {
        interrupted_rate_wait(true).await;
    }
}
