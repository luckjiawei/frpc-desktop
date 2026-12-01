//! TLS certificate identity for 443/8443. The handshake is only used to read
//! the certificate: verification is deliberately skipped because the point is
//! to describe a LAN device, not to trust it.
use std::{
    net::IpAddr,
    sync::{Arc, OnceLock},
    time::Duration,
};
use tokio::net::TcpStream;

#[derive(Debug)]
struct AcceptAny(Arc<rustls::crypto::CryptoProvider>);

impl rustls::client::danger::ServerCertVerifier for AcceptAny {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.0
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn config() -> Option<Arc<rustls::ClientConfig>> {
    static CONFIG: OnceLock<Option<Arc<rustls::ClientConfig>>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let provider = rustls::crypto::ring::default_provider();
            let verifier = AcceptAny(Arc::new(provider.clone()));
            let config = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
                .with_safe_default_protocol_versions()
                .ok()?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(verifier))
                .with_no_client_auth();
            Some(Arc::new(config))
        })
        .clone()
}

/// Reads the server certificate and returns "O=..., CN=..." (whichever parts
/// the certificate actually has). `None` means no usable certificate, which is
/// reported as unknown rather than guessed.
pub async fn read_certificate(
    stream: TcpStream,
    ip: IpAddr,
    timeout: Duration,
) -> Option<String> {
    let Some(config) = config() else {
        return None;
    };
    let name = rustls::pki_types::ServerName::IpAddress(ip.into());
    let connector = tokio_rustls::TlsConnector::from(config);
    let handshake = connector.connect(name, stream);
    let connection = match tokio::time::timeout(timeout, handshake).await {
        Ok(Ok(connection)) => connection,
        _ => return None,
    };
    let (_, session) = connection.get_ref();
    let certificate = session.peer_certificates()?.first()?;
    let (organization, common_name) = subject_names(certificate.as_ref());
    let parts: Vec<String> = [
        organization.map(|v| format!("O={v}")),
        common_name.map(|v| format!("CN={v}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        None
    } else {
        Some(super::os::sanitize(&parts.join(", "), 96)?)
    }
}

/// Minimal DER walk: Certificate -> tbsCertificate -> subject RDNSequence.
/// Only the two attributes used for device identity are read.
fn subject_names(der: &[u8]) -> (Option<String>, Option<String>) {
    let Some((_, body)) = tlv(der, 0) else {
        return (None, None);
    };
    let Some((_, tbs)) = tlv(body, 0) else {
        return (None, None);
    };
    let mut offset = 0;
    let mut sequences = 0;
    let mut subject = None;
    while let Some((tag, value, next)) = tlv_at(tbs, offset) {
        offset = next;
        if tag == 0x30 {
            sequences += 1;
            // tbs: [0] version?, serial, signature, issuer, validity, subject
            // (the version tag is 0xa0, so subject is the 4th SEQUENCE)
            if sequences == 4 {
                subject = Some(value);
                break;
            }
        }
    }
    let Some(subject) = subject else {
        return (None, None);
    };
    let mut organization = None;
    let mut common_name = None;
    let mut offset = 0;
    while let Some((tag, rdn, next)) = tlv_at(subject, offset) {
        offset = next;
        if tag != 0x31 {
            continue;
        }
        let mut inner = 0;
        while let Some((_, attribute, attribute_next)) = tlv_at(rdn, inner) {
            inner = attribute_next;
            let Some((oid_tag, oid, oid_next)) = tlv_at(attribute, 0) else {
                continue;
            };
            if oid_tag != 0x06 {
                continue;
            }
            let Some((value_tag, value, _)) = tlv_at(attribute, oid_next) else {
                continue;
            };
            let text = match value_tag {
                0x0c | 0x13 | 0x16 => super::os::sanitize(&String::from_utf8_lossy(value), 64),
                0x1e => super::os::sanitize(&utf16(value), 64),
                _ => None,
            };
            match oid {
                [0x55, 0x04, 0x0a] => organization = organization.or(text),
                [0x55, 0x04, 0x03] => common_name = common_name.or(text),
                _ => {}
            }
        }
    }
    (organization, common_name)
}

fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

fn tlv(input: &[u8], offset: usize) -> Option<(u8, &[u8])> {
    tlv_at(input, offset).map(|(tag, value, _)| (tag, value))
}

fn tlv_at(input: &[u8], offset: usize) -> Option<(u8, &[u8], usize)> {
    let tag = *input.get(offset)?;
    let first = *input.get(offset + 1)?;
    let (length, header) = if first & 0x80 == 0 {
        (usize::from(first), 2)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 2 {
            return None;
        }
        let mut length = 0usize;
        for index in 0..count {
            length = (length << 8) | usize::from(*input.get(offset + 2 + index)?);
        }
        (length, 2 + count)
    };
    let start = offset.checked_add(header)?;
    let end = start.checked_add(length)?;
    Some((tag, input.get(start..end)?, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_walk_rejects_truncated_input() {
        assert!(tlv(&[0x30, 0x05, 0x00], 0).is_none());
        assert!(tlv(&[0x30], 0).is_none());
        assert!(subject_names(&[0x30, 0x00]).0.is_none());
    }

    #[test]
    fn utf16_strings_are_decoded() {
        // "NAS"
        assert_eq!(utf16(&[0x00, b'N', 0x00, b'A', 0x00, b'S']), "NAS");
    }
}
