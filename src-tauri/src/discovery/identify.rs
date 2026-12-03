//! Device identity on top of the raw discovery signals.
//!
//! A LAN scan is a pile of weak hints: an OUI prefix, an mDNS service type, an
//! SSDP device class, a page title, an open port. Each one alone is a guess, so
//! every conclusion this module reaches comes with the evidence that produced
//! it, and a device whose evidence is thin is reported as such instead of being
//! labelled "unknown".

use super::{os, oui};
use crate::models::{DiscoveredDevice, DiscoveryOsEvidence};

fn ev(kind: &str, value: impl Into<String>) -> DiscoveryOsEvidence {
    DiscoveryOsEvidence {
        kind: kind.into(),
        value: value.into(),
    }
}

/// Words that name a vendor in a self-announced string (page title, mDNS
/// instance name, TLS subject). OUI stays the primary source; this only helps
/// devices whose MAC is unavailable, as across a router or with a randomised
/// phone address.
const VENDOR_WORDS: [(&str, &str); 12] = [
    ("miwifi", "Xiaomi"),
    ("xiaomi", "Xiaomi"),
    ("redmi", "Xiaomi"),
    ("synology", "Synology"),
    ("diskstation", "Synology"),
    ("hikvision", "Hikvision"),
    ("dahua", "Dahua"),
    ("ubiquiti", "Ubiquiti"),
    ("unifi", "Ubiquiti"),
    ("tp-link", "TP-Link"),
    ("tplink", "TP-Link"),
    ("ixsystems", "iXsystems"),
];

/// Service types that name a device kind by themselves.
const MDNS_CATEGORIES: [(&str, &str); 14] = [
    ("_ipp", "printer"),
    ("_ipps", "printer"),
    ("_printer", "printer"),
    ("_scanner", "printer"),
    ("_airplay", "media"),
    ("_raop", "media"),
    ("_googlecast", "media"),
    ("_daap", "media"),
    ("_hap", "iot"),
    ("_homekit", "iot"),
    ("_smb", "computer"),
    ("_afpovertcp", "computer"),
    ("_workstation", "computer"),
    ("_rdp", "computer"),
];

/// SSDP `ST` values, matched on their device class segment.
const SSDP_CATEGORIES: [(&str, &str); 8] = [
    ("internetgatewaydevice", "router"),
    ("wandevice", "router"),
    ("mediarenderer", "media"),
    ("mediaserver", "media"),
    ("printer", "printer"),
    ("scanner", "printer"),
    ("basic", "network"),
    ("mediacenter", "media"),
];

/// Ports that strongly suggest one kind of device when several are open.
const PORT_CATEGORIES: [(&str, &str); 6] = [
    ("9100", "printer"),
    ("631", "printer"),
    ("32400", "media"),
    ("5000", "nas"),
    ("5001", "nas"),
    ("5900", "computer"),
];

fn lower(value: &str) -> String {
    value.to_ascii_lowercase()
}

fn contains_word(haystacks: &[String], needle: &str) -> bool {
    haystacks.iter().any(|text| text.contains(needle))
}

/// Every self-announced string this device gave us, in the order they were
/// collected. Used for both vendor and category matching.
fn announced(device: &DiscoveredDevice) -> Vec<String> {
    let mut texts = Vec::new();
    if !device.name.is_empty() {
        texts.push(lower(&device.name));
    }
    for service in &device.services {
        if !service.name.is_empty() {
            texts.push(lower(&service.name));
        }
        if let Some(hint) = &service.protocol_hint {
            texts.push(lower(hint));
        }
    }
    let signals = &device.signals;
    for value in [
        signals.http_title.as_deref(),
        signals.tls.as_deref(),
        signals.ssdp.as_deref(),
        signals.vnc.as_deref(),
        signals.http.as_deref(),
        signals.ssh.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        texts.push(lower(value));
    }
    texts
}

fn vendor_of(
    device: &DiscoveredDevice,
    texts: &[String],
    evidence: &mut Vec<DiscoveryOsEvidence>,
) -> Option<String> {
    if let Some(mac) = device.mac.as_deref() {
        evidence.push(ev("mac", mac.to_string()));
        if let Some(vendor) = oui::vendor(mac) {
            evidence.push(ev("oui", vendor.to_string()));
            return Some(vendor.into());
        }
    }
    for (word, vendor) in VENDOR_WORDS {
        if contains_word(texts, word) {
            evidence.push(ev("announcedVendor", vendor.to_string()));
            return Some(vendor.into());
        }
    }
    None
}

fn category_of(
    device: &DiscoveredDevice,
    texts: &[String],
    evidence: &mut Vec<DiscoveryOsEvidence>,
) -> Option<&'static str> {
    // A service type or SSDP class is the device describing itself; ports and
    // titles come next, and the port set alone is the weakest.
    for (needle, category) in MDNS_CATEGORIES {
        if contains_word(texts, needle) {
            evidence.push(ev("mdns", needle.trim_start_matches('_').to_string()));
            return Some(category);
        }
    }
    for (needle, category) in SSDP_CATEGORIES {
        if contains_word(texts, needle) {
            evidence.push(ev("ssdp", needle.to_string()));
            return Some(category);
        }
    }
    let open: Vec<&str> = device
        .services
        .iter()
        .filter(|service| service.verification == "tcpReachable")
        .map(|service| service.protocol_hint.as_deref().unwrap_or("tcp"))
        .collect();
    for (port, category) in PORT_CATEGORIES {
        if device.services.iter().any(|service| {
            service.verification == "tcpReachable" && service.port.to_string() == port
        }) {
            evidence.push(ev("port", port.to_string()));
            return Some(category);
        }
    }
    // "SMB + printer + web UI" is a computer even without a self-announced
    // type: the combination is characteristic and the evidence is explicit.
    if device
        .services
        .iter()
        .any(|service| matches!(service.port, 445 | 139) && service.verification == "tcpReachable")
    {
        evidence.push(ev("ports", open.join(",")));
        return Some("computer");
    }
    None
}

/// Fills `vendor` and `category` plus the evidence behind them. Runs after the
/// probe phase, when every signal is available.
pub fn finalize(device: &mut DiscoveredDevice) {
    let texts = announced(device);
    let mut evidence: Vec<DiscoveryOsEvidence> = Vec::new();
    if let Some(vendor) = vendor_of(device, &texts, &mut evidence) {
        device.vendor = Some(vendor);
    }
    if let Some(category) = category_of(device, &texts, &mut evidence) {
        device.category = Some(category.into());
    }
    if let Some(title) = device.signals.http_title.clone() {
        evidence.push(ev("httpTitle", title));
    }
    if let Some(tls) = device.signals.tls.clone() {
        evidence.push(ev("tls", os::sanitize(&tls, 96).unwrap_or(tls)));
    }
    for item in evidence {
        if device
            .evidence
            .iter()
            .any(|existing| existing.kind == item.kind && existing.value == item.value)
        {
            continue;
        }
        device.evidence.push(item);
        if device.evidence.len() >= 8 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DiscoveredService, DiscoverySignals};

    fn device(mac: Option<&str>) -> DiscoveredDevice {
        DiscoveredDevice {
            id: "test".into(),
            scope_id: "scope".into(),
            name: String::new(),
            addresses: vec![],
            sources: vec!["neighbor".into()],
            last_seen_at: String::new(),
            services: vec![],
            expires_at: None,
            expired: false,
            mac: mac.map(str::to_string),
            vendor: None,
            category: None,
            evidence: vec![],
            os: None,
            signals: DiscoverySignals::default(),
        }
    }

    fn service(port: u16, hint: &str) -> DiscoveredService {
        DiscoveredService {
            id: format!("test:{}", port),
            name: String::new(),
            instance_names: vec![],
            target_address: "192.168.4.9".into(),
            zone_id: None,
            port,
            transport: "tcp".into(),
            protocol_hint: Some(hint.into()),
            protocol_evidence: None,
            sources: vec!["tcpProbe".into()],
            verification: "tcpReachable".into(),
            last_seen_at: String::new(),
            expires_at: None,
            expired: false,
            proxy_disabled_reason: None,
        }
    }

    #[test]
    fn oui_vendor_wins_and_is_recorded_as_evidence() {
        let mut d = device(Some("b8:27:eb:11:22:33"));
        finalize(&mut d);
        assert_eq!(d.vendor.as_deref(), Some("Raspberry Pi"));
        assert!(d.evidence.iter().any(|e| e.kind == "oui"));
    }

    #[test]
    fn without_mac_a_device_is_identified_by_its_announcements() {
        let mut d = device(None);
        d.signals.http_title = Some("Synology DiskStation".into());
        d.services.push(service(5000, "nas"));
        finalize(&mut d);
        assert_eq!(d.vendor.as_deref(), Some("Synology"));
        assert_eq!(d.category.as_deref(), Some("nas"));
        assert!(d.evidence.iter().any(|e| e.kind == "httpTitle"));
    }

    #[test]
    fn printer_service_names_its_category() {
        let mut d = device(None);
        d.services.push(service(631, "ipp"));
        finalize(&mut d);
        assert_eq!(d.category.as_deref(), Some("printer"));
    }

    #[test]
    fn thin_evidence_leaves_the_category_empty() {
        let mut d = device(None);
        d.services.push(service(12345, "tcp"));
        finalize(&mut d);
        assert_eq!(d.category, None);
        assert_eq!(d.vendor, None);
    }
}
