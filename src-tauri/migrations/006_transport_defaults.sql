-- 006_transport_defaults.sql
-- Repairs instances created before the transport defaults fix.
--
-- `TransportConfig` used to derive `Default`, so `create_default_server()`
-- stored `{"tcpMux":false,"tcpMuxKeepaliveInterval":0,"protocol":"",
-- "dialServerTimeout":0,"dialServerKeepalive":0}` for every tunnel created
-- through `tunnel/create`. frpc then generated `tcpMux = false` while frps
-- keeps its own default `transport.tcpMux = true`, so the server parsed the
-- raw client connection as yamux frames and dropped it: frpc logged EOF right
-- after "try to connect to server".
--
-- Only rows carrying that exact broken fingerprint are rewritten: a user who
-- deliberately disabled TCP mux keeps `protocol = "tcp"` and a non-zero
-- keepalive interval, because the config drawer only stores what it loaded and
-- the interval field is hidden (not cleared) while the switch is off.
-- `json_valid` guards old columns written by Electron before the transport
-- JSON was normalized.

UPDATE t_frpcd_servers
SET transport_json = json_set(
    transport_json,
    '$.tcpMux', json('true'),
    '$.tcpMuxKeepaliveInterval', 30,
    '$.protocol', 'tcp',
    '$.dialServerTimeout', CASE
        WHEN COALESCE(json_extract(transport_json, '$.dialServerTimeout'), 0) > 0
            THEN json_extract(transport_json, '$.dialServerTimeout')
        ELSE 10
    END,
    '$.dialServerKeepalive', CASE
        WHEN COALESCE(json_extract(transport_json, '$.dialServerKeepalive'), 0) > 0
            THEN json_extract(transport_json, '$.dialServerKeepalive')
        ELSE 7200
    END
)
WHERE json_valid(transport_json)
  AND COALESCE(json_extract(transport_json, '$.tcpMux'), 1) = 0
  AND COALESCE(json_extract(transport_json, '$.tcpMuxKeepaliveInterval'), 0) = 0
  AND COALESCE(json_extract(transport_json, '$.protocol'), '') = '';
