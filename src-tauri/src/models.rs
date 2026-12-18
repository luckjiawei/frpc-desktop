use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Discovery is an in-memory snapshot; none of these models are persisted.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryAddress {
    pub address: String,
    pub family: String,
    pub zone_id: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryInterfaceAddress {
    pub address: String,
    pub family: String,
    pub zone_id: Option<u32>,
    pub prefix_length: u8,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryScope {
    pub scope_id: String,
    pub network_version: String,
    pub name: String,
    pub interface_index: u32,
    pub addresses: Vec<DiscoveryInterfaceAddress>,
    pub prefixes: Vec<String>,
    pub is_default: bool,
    pub is_virtual: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryScopes {
    pub scopes: Vec<DiscoveryScope>,
    pub default_scope_id: Option<String>,
    pub network_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredService {
    pub id: String,
    pub name: String,
    pub instance_names: Vec<String>,
    pub target_address: String,
    pub zone_id: Option<u32>,
    pub port: u16,
    pub transport: String,
    pub protocol_hint: Option<String>,
    pub protocol_evidence: Option<String>,
    pub sources: Vec<String>,
    pub verification: String,
    pub last_seen_at: String,
    pub expires_at: Option<String>,
    pub expired: bool,
    pub proxy_disabled_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryOsEvidence {
    pub kind: String,
    pub value: String,
}

/// Best-effort operating system guess. `version` is only filled when the device
/// reports it itself (never inferred from an open port), and it names the
/// release rather than the raw build number.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryOs {
    pub family: String,
    pub name: Option<String>,
    pub version: Option<String>,
    pub confidence: String,
    pub evidence: Vec<DiscoveryOsEvidence>,
}

/// Raw answers collected during the TCP probe. Not serialized: the UI only
/// needs the derived `DiscoveryOs`, and raw banners can contain device names.
#[derive(Debug, Clone, Default)]
pub struct DiscoverySignals {
    pub ssh: Option<String>,
    pub http: Option<String>,
    pub http_title: Option<String>,
    pub smb: Option<(u8, u8, u16)>,
    pub ssdp: Option<String>,
    /// Subject of the TLS certificate on 443/8443, as "O=..., CN=...".
    pub tls: Option<String>,
    /// Version line from a VNC server on 5900.
    pub vnc: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDevice {
    pub id: String,
    pub scope_id: String,
    pub name: String,
    pub addresses: Vec<DiscoveryAddress>,
    pub sources: Vec<String>,
    pub last_seen_at: String,
    pub services: Vec<DiscoveredService>,
    pub expires_at: Option<String>,
    pub expired: bool,
    /// Link-layer address of the host, lower-case colon separated. Only
    /// available inside the same broadcast domain; empty when the neighbour
    /// table has no entry for it.
    pub mac: Option<String>,
    /// Manufacturer derived from the MAC OUI or a self-announced name.
    pub vendor: Option<String>,
    /// Device kind (router, nas, printer, ...) derived from services, ports
    /// and announced names. `None` when the evidence is not enough.
    pub category: Option<String>,
    /// What the vendor and category were derived from. Empty when the scan had
    /// nothing to go on, which the UI presents as insufficient evidence.
    pub evidence: Vec<DiscoveryOsEvidence>,
    pub os: Option<DiscoveryOs>,
    #[serde(skip)]
    pub signals: DiscoverySignals,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoverySource {
    pub source: String,
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryBudget {
    pub candidate_addresses: usize,
    /// Probes planned for this scan, so the UI can show "x / y".
    pub probes_planned: usize,
    pub probes_started: usize,
    pub probes_completed: usize,
    pub rejected_addresses: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoverySnapshot {
    pub scan_id: String,
    pub request_id: String,
    pub scope_id: String,
    pub network_version: String,
    pub revision: u64,
    pub status: String,
    pub phase: String,
    pub started_at: String,
    pub updated_at: String,
    pub devices: Vec<DiscoveredDevice>,
    pub sources: Vec<DiscoverySource>,
    pub budget: DiscoveryBudget,
    /// Addresses with a single-host deep scan in flight, so the UI can show a
    /// per-device loading state without replacing the whole snapshot.
    pub deep_scans: Vec<String>,
    pub truncated: bool,
    pub partial: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    #[serde(rename = "bizCode")]
    pub biz_code: String,
    pub data: Option<T>,
    pub message: String,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            biz_code: "A1000".to_string(),
            data: Some(data),
            message: "successful.".to_string(),
        }
    }

    pub fn fail(biz_code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            biz_code: biz_code.into(),
            data: None,
            message: message.into(),
        }
    }

    /// A failure that still carries context, e.g. which tunnel failed.
    pub fn fail_with_data(
        biz_code: impl Into<String>,
        message: impl Into<String>,
        data: T,
    ) -> Self {
        Self {
            biz_code: biz_code.into(),
            data: Some(data),
            message: message.into(),
        }
    }

    pub fn internal_error(message: impl Into<String>) -> Self {
        Self {
            biz_code: "B1000".to_string(),
            data: None,
            message: message.into(),
        }
    }
}

impl ApiResponse<serde_json::Value> {
    pub fn success_empty() -> Self {
        Self {
            biz_code: "A1000".to_string(),
            data: Some(serde_json::Value::Null),
            message: "successful.".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LogConfig {
    #[serde(default)]
    pub to: String,
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "default_max_days")]
    pub max_days: i64,
    #[serde(default)]
    pub disable_print_color: bool,
}

fn default_log_level() -> String {
    "info".to_string()
}
fn default_max_days() -> i64 {
    3
}

/// OIDC client settings. frpc v0.52.0 carries these modern TOML fields, and
/// the app treats 0.52.0 as its support floor for this config; that is not a
/// claim about when OIDC authentication itself appeared.
/// The JSON keys keep frpc's spelling (`clientID`, `tokenEndpointURL`) so the
/// stored blob, the generated TOML and the TypeScript type all use the same
/// names.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OidcConfig {
    #[serde(default, rename = "clientID")]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default, rename = "tokenEndpointURL")]
    pub token_endpoint_url: String,
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub additional_endpoint_params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AuthConfig {
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub oidc: OidcConfig,
}

fn default_web_enable() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WebServerConfig {
    #[serde(default = "default_web_enable")]
    pub enable: bool,
    #[serde(default)]
    pub addr: String,
    #[serde(default)]
    pub port: i64,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub pprof_enable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransportTlsConfig {
    #[serde(default)]
    pub enable: bool,
    #[serde(default)]
    pub cert_file: String,
    #[serde(default)]
    pub key_file: String,
    #[serde(default)]
    pub trusted_ca_file: String,
    #[serde(default)]
    pub server_name: String,
    #[serde(
        rename = "disableCustomTLSFirstByte",
        alias = "disableCustomTlsFirstByte",
        default
    )]
    pub disable_custom_tls_first_byte: bool,
}

/// frpc's own `[transport]` defaults. The struct must not derive `Default`:
/// `#[serde(default = ...)]` only applies while deserializing, so a derived
/// `Default` would hand `false`/`0`/`""` to `create_default_server()` and to
/// `from_json_lenient` for unreadable columns. A `tcpMux = false` written that
/// way breaks every connection to an frps that keeps its default
/// `transport.tcpMux = true` (the client sends the raw protocol, the server
/// parses yamux frames and drops the connection: EOF right after connect).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransportConfig {
    #[serde(default = "default_dial_timeout")]
    pub dial_server_timeout: i64,
    #[serde(default = "default_dial_keepalive")]
    pub dial_server_keepalive: i64,
    #[serde(default)]
    pub pool_count: i64,
    #[serde(default = "default_true")]
    pub tcp_mux: bool,
    #[serde(default = "default_mux_interval")]
    pub tcp_mux_keepalive_interval: i64,
    #[serde(default = "default_protocol")]
    pub protocol: String,
    /// Internal frpc/frps wire protocol: `v1` (default) or `v2`. An empty
    /// value is treated as frpc's default `v1` and is omitted from generated
    /// config, because older frpc builds reject unknown fields.
    #[serde(default)]
    pub wire_protocol: String,
    #[serde(
        rename = "connectServerLocalIP",
        alias = "connectServerLocalIp",
        default
    )]
    pub connect_server_local_ip: String,
    #[serde(rename = "proxyURL", alias = "proxyUrl", default)]
    pub proxy_url: String,
    #[serde(default)]
    pub tls: TransportTlsConfig,
    #[serde(default)]
    pub heartbeat_interval: i64,
    #[serde(default)]
    pub heartbeat_timeout: i64,
}

fn default_dial_timeout() -> i64 {
    10
}
fn default_dial_keepalive() -> i64 {
    7200
}
fn default_mux_interval() -> i64 {
    30
}
fn default_true() -> bool {
    true
}
fn default_protocol() -> String {
    "tcp".to_string()
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            dial_server_timeout: default_dial_timeout(),
            dial_server_keepalive: default_dial_keepalive(),
            pool_count: 0,
            tcp_mux: default_true(),
            tcp_mux_keepalive_interval: default_mux_interval(),
            protocol: default_protocol(),
            wire_protocol: String::new(),
            connect_server_local_ip: String::new(),
            proxy_url: String::new(),
            tls: TransportTlsConfig::default(),
            heartbeat_interval: 0,
            heartbeat_timeout: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrpcSystemConfiguration {
    #[serde(default)]
    pub launch_at_startup: bool,
    #[serde(default)]
    pub silent_startup: bool,
    #[serde(default)]
    pub auto_connect_on_startup: bool,
    #[serde(default = "default_language")]
    pub language: String,
    /// Verbosity of the application log, independent of instance log levels.
    #[serde(default = "default_app_log_level")]
    pub app_log_level: String,
    /// Whether the app asks for the lock password on the next start. Ignored
    /// when no password is set.
    #[serde(default = "default_lock_on_startup")]
    pub lock_on_startup: bool,
    /// Inactivity period in minutes before the app locks itself. `0` disables
    /// auto-lock. Ignored when no password is set.
    #[serde(default)]
    pub auto_lock_minutes: i64,
}

fn default_lock_on_startup() -> bool {
    true
}

/// App-lock state exposed to the renderer. The password hash itself never
/// leaves the backend.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppLockStatus {
    pub enabled: bool,
    pub lock_on_startup: bool,
    pub auto_lock_minutes: i64,
    /// Current backend lock state; at launch this already includes the
    /// "locked at last exit" flag, so the renderer can trust it as the
    /// initial lock decision.
    #[serde(default)]
    pub locked: bool,
}

fn default_language() -> String {
    "en-US".to_string()
}

pub(crate) fn default_app_log_level() -> String {
    if cfg!(debug_assertions) {
        "debug".to_string()
    } else {
        "info".to_string()
    }
}

impl Default for FrpcSystemConfiguration {
    fn default() -> Self {
        Self {
            launch_at_startup: false,
            silent_startup: false,
            auto_connect_on_startup: false,
            language: default_language(),
            app_log_level: default_app_log_level(),
            lock_on_startup: default_lock_on_startup(),
            auto_lock_minutes: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenSourceFrpcDesktopServer {
    #[serde(rename = "_id", default = "default_server_id")]
    pub id: String,
    #[serde(default)]
    pub frpc_version: Option<i64>,
    #[serde(default)]
    pub custom_frpc_path: String,
    #[serde(default)]
    pub multiuser: bool,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub server_addr: String,
    #[serde(default = "default_server_port")]
    pub server_port: i64,
    #[serde(default)]
    pub login_fail_exit: bool,
    #[serde(default = "default_udp_packet_size")]
    pub udp_packet_size: i64,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub log: LogConfig,
    #[serde(default)]
    pub web_server: WebServerConfig,
    #[serde(default)]
    pub transport: TransportConfig,
    #[serde(default)]
    pub metadatas: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub system: FrpcSystemConfiguration,
}

fn default_server_id() -> String {
    "1".to_string()
}
fn default_server_port() -> i64 {
    7000
}
fn default_udp_packet_size() -> i64 {
    1500
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrpcProxyTransportConfig {
    #[serde(default)]
    pub use_encryption: bool,
    #[serde(default)]
    pub use_compression: bool,
    #[serde(default)]
    pub proxy_protocol_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrpcProxy {
    #[serde(rename = "_id", default)]
    pub id: String,
    /// Owning tunnel (`t_frpcd_proxies.server_id`).
    #[serde(default = "default_server_id")]
    pub server_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type")]
    pub proxy_type: String,
    #[serde(rename = "localIP", default)]
    pub local_ip: String,
    #[serde(default)]
    pub local_port: serde_json::Value,
    #[serde(default)]
    pub remote_port: serde_json::Value,
    #[serde(default)]
    pub custom_domains: Vec<String>,
    #[serde(default)]
    pub locations: Vec<String>,
    #[serde(default)]
    pub host_header_rewrite: String,
    #[serde(default = "default_visitors_model")]
    pub visitors_model: String,
    #[serde(default)]
    pub server_user: String,
    #[serde(default)]
    pub server_name: String,
    #[serde(default)]
    pub secret_key: String,
    #[serde(default)]
    pub bind_addr: String,
    #[serde(default)]
    pub bind_port: Option<i64>,
    #[serde(default)]
    pub subdomain: String,
    #[serde(default)]
    pub basic_auth: bool,
    #[serde(default)]
    pub http_user: String,
    #[serde(default)]
    pub http_password: String,
    #[serde(default)]
    pub fallback_to: String,
    #[serde(default = "default_fallback_timeout")]
    pub fallback_timeout_ms: i64,
    #[serde(default)]
    pub https2http: bool,
    #[serde(default)]
    pub https2http_ca_file: String,
    #[serde(default)]
    pub https2http_key_file: String,
    #[serde(default)]
    pub tls2raw: bool,
    #[serde(default)]
    pub tls2raw_ca_file: String,
    #[serde(default)]
    pub tls2raw_key_file: String,
    #[serde(default)]
    pub keep_tunnel_open: bool,
    #[serde(default = "default_proxy_status")]
    pub status: i64,
    #[serde(default)]
    pub transport: FrpcProxyTransportConfig,
}

fn default_visitors_model() -> String {
    "visitors".to_string()
}
fn default_fallback_timeout() -> i64 {
    500
}
fn default_proxy_status() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrpcVersion {
    #[serde(rename = "_id", default)]
    pub id: String,
    pub github_release_id: i64,
    pub github_asset_id: i64,
    pub github_created_at: String,
    pub name: String,
    pub asset_name: String,
    #[serde(default)]
    pub version_download_count: i64,
    #[serde(default)]
    pub asset_download_count: i64,
    pub browser_download_url: String,
    #[serde(default = "default_true")]
    pub downloaded: bool,
    #[serde(default)]
    pub local_path: Option<String>,
    #[serde(default)]
    pub size: String,
    /// `frpc` or `cloudflared`; rows written before migration 005 are frpc.
    #[serde(default = "default_provider")]
    pub provider: String,
}

fn default_provider() -> String {
    "frpc".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GithubAsset {
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub download_count: i64,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GithubRelease {
    pub id: i64,
    #[serde(default)]
    pub name: String,
    pub tag_name: Option<String>,
    pub body: Option<String>,
    pub html_url: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<GithubAsset>,
}

/// A tunnel instance (`t_frpcd_tunnels`). Provider-specific settings live in
/// their own tables, e.g. `t_frpcd_servers` for frpc.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tunnel {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub auto_start: bool,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Tunnel list item for the dashboard; never contains tokens or passwords.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelSummary {
    #[serde(flatten)]
    pub tunnel: Tunnel,
    /// Whether the required provider settings are filled in (frpc server
    /// address, cloudflared token).
    pub configured: bool,
    pub server_addr: String,
    pub server_port: i64,
    pub proxy_total: usize,
    pub proxy_enabled: usize,
}

/// cloudflared settings of a tunnel (`t_frpcd_cloudflared_tunnels`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudflaredSettings {
    pub tunnel_id: String,
    #[serde(default)]
    pub cloudflared_version: Option<i64>,
    #[serde(default)]
    pub custom_cloudflared_path: String,
    #[serde(default)]
    pub token: String,
    #[serde(default = "default_cloudflared_protocol")]
    pub protocol: String,
    #[serde(default = "default_cloudflared_edge_ip_version")]
    pub edge_ip_version: String,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

fn default_cloudflared_protocol() -> String {
    "auto".to_string()
}
fn default_cloudflared_edge_ip_version() -> String {
    "auto".to_string()
}

impl CloudflaredSettings {
    pub fn new(tunnel_id: &str) -> Self {
        Self {
            tunnel_id: tunnel_id.to_string(),
            cloudflared_version: None,
            custom_cloudflared_path: String::new(),
            token: String::new(),
            protocol: default_cloudflared_protocol(),
            edge_ip_version: default_cloudflared_edge_ip_version(),
            log_level: default_log_level(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelStatus {
    pub tunnel_id: String,
    pub provider: String,
    pub running: bool,
    pub connection_error: Option<String>,
    pub last_start_time: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMemoryUsage {
    /// Combined resident memory of the app process tree, in MiB.
    pub used: u64,
    /// Process-tree resident memory as a percentage of physical system memory.
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemUsage {
    pub cpu: f32,
    pub memory: SystemMemoryUsage,
}
