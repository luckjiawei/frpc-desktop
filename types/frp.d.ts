type LogConfig = {
  to: string;
  level: string;
  maxDays: number;
  disablePrintColor: boolean;
};

type OidcAuthConfig = {
  clientID: string;
  clientSecret: string;
  tokenEndpointURL: string;
  audience: string;
  scope: string;
  additionalEndpointParams: Record<string, string>;
};

type AuthConfig = {
  method: string;
  token: string;
  oidc: OidcAuthConfig;
};

type WebServerConfig = {
  enable?: boolean;
  addr: string;
  port: number;
  user: string;
  password: string;
  pprofEnable: boolean;
};

type TransportTlsConfig = {
  enable: boolean;
  certFile: string;
  keyFile: string;
  trustedCaFile: string;
  serverName: string;
  disableCustomTLSFirstByte: boolean;
};

type TransportConfig = {
  dialServerTimeout: number;
  dialServerKeepalive: number;
  poolCount: number;
  tcpMux: boolean;
  tcpMuxKeepaliveInterval: number;
  protocol: string;
  wireProtocol: string;
  connectServerLocalIP: string;
  proxyURL: string;
  tls: TransportTlsConfig;
  heartbeatInterval: number;
  heartbeatTimeout: number;
};

interface FrpcCommonConfig {
  user: string;
  serverAddr: string;
  serverPort: number;
  loginFailExit: boolean;
  log: LogConfig;
  auth: AuthConfig;
  webServer: WebServerConfig;
  transport: TransportConfig;
  udpPacketSize: number;
  metadatas: Record<string, any>;
}

interface FrpcProxyTransportConfig {
  useEncryption: boolean;
  useCompression: boolean;
  proxyProtocolVersion: string;
}

interface FrpcProxyConfig {
  name: string;
  type: string;
  localIP: string;
  localPort: any;
  remotePort: any;
  customDomains: string[];
  locations: string[];
  hostHeaderRewrite: string;
  visitorsModel: string;
  serverUser: string;
  serverName: string;
  secretKey: string;
  bindAddr: string;
  bindPort: number;
  subdomain: string;
  basicAuth: boolean;
  httpUser: string;
  httpPassword: string;
  fallbackTo: string;
  fallbackTimeoutMs: number;
  https2http: boolean;
  https2httpCaFile: string;
  https2httpKeyFile: string;
  tls2raw: boolean;
  tls2rawCaFile: string;
  tls2rawKeyFile: string;
  keepTunnelOpen: boolean;
  transport: FrpcProxyTransportConfig;
}
