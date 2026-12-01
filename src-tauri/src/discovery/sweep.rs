//! Active host discovery for the local /24.
//!
//! Two cheap passes, no external scanner and no raw-socket privilege:
//!
//! 1. One UDP datagram per address. The kernel has to resolve the link-layer
//!    address before it can send it, which populates the ARP table even when
//!    the host answers nothing else.
//! 2. A TCP connect on a handful of ports that almost every powered-on device
//!    answers somewhere (web UI, SMB, SSH, WSD).
//!
//! Only addresses that answer are reported, so the port scan that follows
//! never wastes a probe on a dead address: that is what keeps a full /24 scan
//! inside its budget.

use super::{interfaces::Scope, merge::Observation, neighbors, sockets, SourceReport};
use futures_util::stream::{FuturesUnordered, StreamExt};
use std::{
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};
use tokio::{
    net::TcpStream,
    sync::{mpsc, watch},
};

/// Ports tried on every address until one answers. A live host with no open
/// port at all is still caught by the ARP pass; this list only has to cover
/// the common case quickly.
pub const LIVENESS_PORTS: [u16; 6] = [80, 443, 445, 22, 8080, 5357];
/// Per-port connect wait. A shut port on a live host rejects immediately, so
/// this only bounds the silent case.
const ALIVE_TIMEOUT: Duration = Duration::from_millis(150);
/// Time for the kernel to fill the ARP table after the UDP poke.
const ARP_SETTLE: Duration = Duration::from_millis(150);
/// One /24 is 254 hosts; the cap only matters when several networks overlap.
const MAX_TARGETS: usize = 1024;
/// Addresses checked in parallel. Each one holds six liveness sockets, so 32
/// means 192 descriptors: macOS ships a soft limit of 256 and an unbounded
/// pass over several /24s would run out of sockets and silently lose hosts,
/// while 32 still clears 1024 addresses inside the extra-range window.
const MAX_LIVE_CHECKS: usize = 32;

/// Every usable IPv4 host address of the scope, at most one /24 per network.
/// A wider interface (a /16, a VPN /20) is deliberately cut down to its own
/// /24: the product scans the local segment, not somebody's whole site. Extra
/// ranges the user added by hand are walked the same way, one /24 each.
pub fn targets(scope: &Scope) -> Vec<Ipv4Addr> {
    collect(scope).0
}

/// True when the address cap dropped extra-range hosts. Only hand-added ranges
/// can be cut, because the local segment is always queued first; the caller
/// uses this to warn the user instead of silently scanning fewer addresses.
pub fn extra_ranges_truncated(scope: &Scope) -> bool {
    !scope.extra_networks.is_empty() && collect(scope).1
}

fn collect(scope: &Scope) -> (Vec<Ipv4Addr>, bool) {
    let mut out: Vec<Ipv4Addr> = Vec::new();
    let mut truncated = false;
    let own: Vec<Ipv4Addr> = scope
        .networks
        .iter()
        .filter_map(|n| match n.addr() {
            IpAddr::V4(address) => Some(address),
            IpAddr::V6(_) => None,
        })
        .collect();
    for network in scope.networks.iter().chain(scope.extra_networks.iter()) {
        let netdev::ipnet::IpNet::V4(net) = network else {
            continue;
        };
        let [a, b, c, _] = net.addr().octets();
        for host in 1u8..=254 {
            let address = Ipv4Addr::new(a, b, c, host);
            if own.contains(&address) || !scope.allows(IpAddr::V4(address)) {
                continue;
            }
            if out.len() >= MAX_TARGETS {
                truncated = true;
                break;
            }
            out.push(address);
        }
        if truncated {
            break;
        }
    }
    out.sort_unstable();
    out.dedup();
    (out, truncated)
}

fn observe(address: IpAddr, mac: Option<String>) -> Observation {
    Observation {
        address,
        name: String::new(),
        source: "active",
        ttl: None,
        service: None,
        os_hint: None,
        model: None,
        mac,
    }
}

pub async fn sweep(
    scope: Scope,
    tx: mpsc::Sender<Observation>,
    cancel: watch::Receiver<bool>,
) -> SourceReport {
    let targets = targets(&scope);
    if targets.is_empty() {
        return SourceReport {
            source: "active",
            available: true,
            limited: false,
            reason: None,
        };
    }
    let mut limited = false;
    // The neighbour collector reads the ARP table in parallel; the poke below
    // only makes sure silent hosts leave an ARP entry for it to find.
    poke(&scope, &targets, &cancel);
    // Give the kernel a moment to turn the queued datagrams into ARP entries,
    // then read the table: a host that answers ARP but no TCP port is still a
    // live host, and dropping it would cost recall.
    if wait(ARP_SETTLE, &cancel).await {
        return SourceReport {
            source: "active",
            available: true,
            limited: true,
            reason: Some("sourceLimit"),
        };
    }
    let mut found: Vec<Ipv4Addr> = Vec::new();
    match neighbors::table(&scope, cancel.clone()).await {
        Ok((entries, arp_limited)) => {
            limited |= arp_limited;
            for (address, _stale, mac) in entries {
                let IpAddr::V4(address) = address else {
                    continue;
                };
                if found.contains(&address) {
                    continue;
                }
                found.push(address);
                emit(&tx, IpAddr::V4(address), mac, &mut limited).await;
            }
        }
        Err(_) => limited = true,
    }
    let pending: Vec<Ipv4Addr> = targets
        .iter()
        .copied()
        .filter(|address| !found.contains(address))
        .collect();
    // Batches, not an unbounded push: every pending address would open up to
    // MAX_LIVE_CHECKS sockets at once and exhaust the descriptor limit on
    // macOS, while a semaphore would deadlock here because the futures are
    // only polled after the queue is filled.
    for batch in pending.chunks(MAX_LIVE_CHECKS) {
        let mut probes = FuturesUnordered::new();
        for address in batch {
            let scope_ref = scope.clone();
            let probe_cancel = cancel.clone();
            probes.push(async move {
                let alive = alive(&scope_ref, *address, probe_cancel).await;
                (*address, alive)
            });
        }
        while let Some((address, alive)) = probes.next().await {
            if *cancel.borrow() {
                return SourceReport {
                    source: "active",
                    available: true,
                    limited: true,
                    reason: Some("sourceLimit"),
                };
            }
            if alive {
                // A TCP answer proves the host is up but says nothing about
                // its link-layer address, so the MAC stays empty.
                emit(&tx, IpAddr::V4(address), None, &mut limited).await;
            }
        }
    }
    SourceReport {
        source: "active",
        available: true,
        limited,
        reason: if limited { Some("sourceLimit") } else { None },
    }
}

/// One datagram per address. Failures are not fatal: a host that cannot be
/// ARP-resolved is still covered by the TCP pass.
fn poke(scope: &Scope, targets: &[Ipv4Addr], cancel: &watch::Receiver<bool>) {
    use std::net::UdpSocket;
    // Non-blocking on purpose: awaiting every datagram makes the kernel's ARP
    // queue the bottleneck (3s for a /24), and losing one is harmless.
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else {
        return;
    };
    let _ = socket.set_nonblocking(true);
    let _ = sockets::bind_interface(&socket2_of(&socket), scope, false);
    for address in targets {
        if *cancel.borrow() {
            return;
        }
        let target = scope.socket_address(IpAddr::V4(*address), 5353);
        let _ = socket.send_to(&[0u8], target);
    }
}

/// `bind_interface` takes a socket2 socket; duplicate the descriptor so the
/// tokio socket stays owned by tokio.
fn socket2_of(socket: &std::net::UdpSocket) -> socket2::Socket {
    use std::os::fd::{AsRawFd, FromRawFd};
    let fd = socket.as_raw_fd();
    let duplicated = unsafe { libc::dup(fd) };
    if duplicated < 0 {
        return socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None)
            .expect("udp socket");
    }
    unsafe { socket2::Socket::from_raw_fd(duplicated) }
}

async fn emit(
    tx: &mpsc::Sender<Observation>,
    address: IpAddr,
    mac: Option<String>,
    limited: &mut bool,
) {
    if tx.try_send(observe(address, mac)).is_err() {
        *limited = true;
    }
}

/// Returns true when the wait was cancelled.
async fn wait(duration: Duration, cancel: &watch::Receiver<bool>) -> bool {
    let mut cancel = cancel.clone();
    if *cancel.borrow() {
        return true;
    }
    tokio::select! {
        _ = tokio::time::sleep(duration) => false,
        _ = cancel.changed() => true,
    }
}

async fn alive(scope: &Scope, address: Ipv4Addr, cancel: watch::Receiver<bool>) -> bool {
    if *cancel.borrow() {
        return false;
    }
    // All ports at once, first answer wins. Sequentially a dead address costs
    // one timeout per port, which is what pushes several /24s past their
    // collection window; the concurrency budget above keeps the socket count
    // bounded.
    let mut probes = FuturesUnordered::new();
    for port in LIVENESS_PORTS {
        probes.push(connect_ok(scope, IpAddr::V4(address), port, cancel.clone()));
    }
    while let Some(answered) = probes.next().await {
        if answered {
            return true;
        }
    }
    false
}

async fn connect_ok(
    scope: &Scope,
    ip: IpAddr,
    port: u16,
    mut cancel: watch::Receiver<bool>,
) -> bool {
    let socket = match socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::STREAM,
        Some(socket2::Protocol::TCP),
    ) {
        Ok(socket) => socket,
        Err(_) => return false,
    };
    if sockets::bind_interface(&socket, scope, false).is_err() || socket.set_nonblocking(true).is_err()
    {
        return false;
    }
    // A liveness check must not leave a connection behind: reset on close.
    let _ = socket.set_linger(Some(Duration::ZERO));
    let target = scope.socket_address(ip, port);
    if let Err(error) = socket.connect(&target.into()) {
        if error.kind() != std::io::ErrorKind::WouldBlock
            && error.raw_os_error() != Some(libc::EINPROGRESS)
        {
            return false;
        }
    }
    let stream = match TcpStream::from_std(socket.into()) {
        Ok(stream) => stream,
        Err(_) => return false,
    };
    tokio::select! {
        _ = tokio::time::sleep(ALIVE_TIMEOUT) => false,
        _ = cancel.changed() => false,
        result = stream.writable() => match result {
            Ok(()) => stream.take_error().ok().flatten().is_none(),
            Err(_) => false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::interfaces;

    #[test]
    fn targets_cover_one_slash_24_and_skip_own_address() {
        let scope = interfaces::test_scope();
        let targets = targets(&scope);
        assert_eq!(targets.len(), 253);
        assert!(!targets.contains(&"192.168.4.2".parse().unwrap()));
        assert!(targets.contains(&"192.168.4.1".parse().unwrap()));
        assert!(!targets.contains(&"192.168.4.0".parse().unwrap()));
        assert!(!targets.contains(&"192.168.4.255".parse().unwrap()));
        assert!(targets.iter().all(|address| !address.is_broadcast()));
    }

    #[test]
    fn extra_ranges_are_walked_and_warn_when_capped() {
        let mut scope = interfaces::test_scope();
        scope.extra_networks = interfaces::parse_extra_networks(&["192.168.200.0/24".into()]).unwrap();
        let wide = targets(&scope);
        assert_eq!(wide.len(), 253 + 254);
        assert!(wide.contains(&"192.168.200.10".parse().unwrap()));
        assert!(!wide.contains(&"192.168.200.0".parse().unwrap()));
        assert!(!extra_ranges_truncated(&scope));

        // Four extra /24s plus the local one exceed the 1024 address cap.
        scope.extra_networks = interfaces::parse_extra_networks(&[
            "192.168.200.0/24".into(),
            "192.168.201.0/24".into(),
            "192.168.202.0/24".into(),
            "192.168.203.0/24".into(),
        ])
        .unwrap();
        assert_eq!(targets(&scope).len(), MAX_TARGETS);
        assert!(extra_ranges_truncated(&scope));
    }

    #[test]
    fn a_wider_interface_is_cut_down_to_its_own_slash_24() {
        let mut scope = interfaces::test_scope();
        scope.networks = vec!["10.20.30.40/16".parse().unwrap()];
        let targets = targets(&scope);
        assert_eq!(targets.len(), 253);
        assert!(!targets.contains(&"10.20.30.40".parse().unwrap()));
        assert!(targets.iter().all(|address| {
            let octets = address.octets();
            octets[0] == 10 && octets[1] == 20 && octets[2] == 30
        }));
    }
}
