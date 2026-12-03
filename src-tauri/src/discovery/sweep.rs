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
/// Explicitly requested extra ranges are bounded like the reference scan: the
/// first 256 addresses keep the sweep comparable to a normal refusal result.
const MAX_EXTRA_TARGETS: usize = 256;

/// Every usable IPv4 host address of the scope, at most one /24 per local
/// network plus the first 256 addresses of the extra ranges. A wider local
/// interface (a /16, a VPN /20) is deliberately cut down to its own /24: the
/// product scans the local segment, not somebody's whole site.
///
/// The bool is true when a cap was hit, so the caller can report a warning.
pub fn targets(scope: &Scope) -> (Vec<Ipv4Addr>, bool) {
    let mut out: Vec<Ipv4Addr> = Vec::new();
    let mut limited = false;
    let own: Vec<Ipv4Addr> = scope
        .networks
        .iter()
        .filter_map(|n| match n.addr() {
            IpAddr::V4(address) => Some(address),
            IpAddr::V6(_) => None,
        })
        .collect();
    for network in &scope.networks {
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
                limited = true;
                break;
            }
            out.push(address);
        }
    }
    let mut extra = 0;
    'extra: for network in &scope.extra_networks {
        let netdev::ipnet::IpNet::V4(net) = network else {
            continue;
        };
        let start = u32::from(net.network());
        let end = u32::from(net.broadcast());
        let (first, last) = if net.prefix_len() >= 31 {
            (start, end)
        } else {
            (start + 1, end - 1)
        };
        for value in first..=last {
            if extra >= MAX_EXTRA_TARGETS || out.len() >= MAX_TARGETS {
                limited = true;
                break 'extra;
            }
            let address = Ipv4Addr::from(value);
            if own.contains(&address) || !scope.allows(IpAddr::V4(address)) {
                continue;
            }
            out.push(address);
            extra += 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    (out, limited)
}

fn observe(address: IpAddr, mac: Option<String>) -> Observation {
    Observation {
        address,
        name: String::new(),
        source: "active",
        ttl: None,
        service: None,
        os_hint: None,
        mac,
    }
}

pub async fn sweep(
    scope: Scope,
    tx: mpsc::Sender<Observation>,
    cancel: watch::Receiver<bool>,
) -> SourceReport {
    let (targets, targets_limited) = targets(&scope);
    if targets.is_empty() {
        return SourceReport {
            source: "active",
            available: true,
            limited: false,
            reason: None,
        };
    }
    let mut limited = targets_limited;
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
    if !pending.is_empty() {
        let mut probes = FuturesUnordered::new();
        for address in pending {
            let scope_ref = scope.clone();
            let probe_cancel = cancel.clone();
            probes.push(async move {
                let alive = alive(&scope_ref, address, probe_cancel).await;
                (address, alive)
            });
        }
        while let Some((address, alive)) = probes.next().await {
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
    for port in LIVENESS_PORTS {
        if *cancel.borrow() {
            return false;
        }
        if connect_ok(scope, IpAddr::V4(address), port, cancel.clone()).await {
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
    if sockets::bind_interface(&socket, scope, false).is_err()
        || socket.set_nonblocking(true).is_err()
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
        let (targets, limited) = targets(&scope);
        assert!(!limited);
        assert_eq!(targets.len(), 253);
        assert!(!targets.contains(&"192.168.4.2".parse().unwrap()));
        assert!(targets.contains(&"192.168.4.1".parse().unwrap()));
        assert!(!targets.contains(&"192.168.4.0".parse().unwrap()));
        assert!(!targets.contains(&"192.168.4.255".parse().unwrap()));
        assert!(targets.iter().all(|address| !address.is_broadcast()));
    }

    #[test]
    fn a_wider_interface_is_cut_down_to_its_own_slash_24() {
        let mut scope = interfaces::test_scope();
        scope.networks = vec!["10.20.30.40/16".parse().unwrap()];
        let (targets, limited) = targets(&scope);
        assert!(!limited);
        assert_eq!(targets.len(), 253);
        assert!(!targets.contains(&"10.20.30.40".parse().unwrap()));
        assert!(targets.iter().all(|address| {
            let octets = address.octets();
            octets[0] == 10 && octets[1] == 20 && octets[2] == 30
        }));
    }

    #[test]
    fn extra_networks_are_swept_with_a_cap() {
        let mut scope = interfaces::test_scope();
        scope.extra_networks = vec!["192.168.200.0/24".parse().unwrap()];
        let (extra_24, limited) = targets(&scope);
        assert!(!limited);
        assert!(extra_24.contains(&"192.168.200.1".parse().unwrap()));
        assert!(extra_24.contains(&"192.168.200.254".parse().unwrap()));
        assert!(!extra_24.contains(&"192.168.200.0".parse().unwrap()));
        assert!(!extra_24.contains(&"192.168.200.255".parse().unwrap()));

        // The first 256 addresses of a /16 are swept, then the cap is reported.
        scope.extra_networks = vec!["10.99.0.0/16".parse().unwrap()];
        let (capped, capped_limited) = targets(&scope);
        assert!(capped_limited);
        let extra: Vec<_> = capped
            .iter()
            .filter(|address| address.octets()[..2] == [10, 99])
            .collect();
        assert_eq!(extra.len(), MAX_EXTRA_TARGETS);
    }
}
