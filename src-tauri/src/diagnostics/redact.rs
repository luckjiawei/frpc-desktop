use crate::models::{FrpcProxy, OpenSourceFrpcDesktopServer};
use serde_json::Value;

pub const REDACTED: &str = "***REDACTED***";

/// Replacement context for text-level redaction. Usernames, home directories
/// and hostnames are normalized so a report can be shared without leaking the
/// local account name or absolute paths.
#[derive(Clone, Debug)]
pub struct RedactionContext {
    pub username: String,
    pub home_dir: String,
    pub hostname: String,
    pub strict_privacy: bool,
}

impl RedactionContext {
    /// Returns a field-name matcher used by [`Self::redact_value`] and the
    /// text scanners. The list is deliberately conservative: names that could
    /// plausibly carry credentials are treated as sensitive.
    fn is_sensitive_key(key: &str) -> bool {
        let lower = key.to_ascii_lowercase();
        let normalized: String = lower
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .collect();
        let exact = [
            "auth",
            "authorization",
            "password",
            "passwd",
            "token",
            "secret",
            "api_key",
            "apikey",
            "access_key",
            "accesskey",
            "private_key",
            "privatekey",
            "secret_key",
            "secretkey",
            "client_secret",
            "passphrase",
            "clientsecret",
            "credential",
            "credentials",
            "cookie",
            "webhook",
            "session_id",
            "sessionid",
        ];
        if exact.iter().any(|candidate| lower == *candidate) {
            return true;
        }
        let substrings = [
            "token",
            "secret",
            "password",
            "passwd",
            "api_key",
            "private_key",
            "credential",
            "webhook",
        ];
        substrings.iter().any(|candidate| lower.contains(candidate))
            || [
                "token",
                "secret",
                "password",
                "passwd",
                "passphrase",
                "apikey",
                "privatekey",
                "accesskey",
                "credential",
                "webhook",
            ]
            .iter()
            .any(|candidate| normalized.contains(candidate))
    }

    fn sensitive_assignment_keys() -> &'static [&'static str] {
        &[
            "token",
            "secret",
            "password",
            "passwd",
            "api_key",
            "apikey",
            "access_key",
            "access_token",
            "access-token",
            "refresh_token",
            "private_key",
            "client_secret",
            "secret_key",
            "passphrase",
            "secretkey",
            "clientsecret",
            "accesstoken",
            "refreshtoken",
            "privatekey",
            "cookie",
            "authorization",
            "auth",
            "signature",
            "sig",
            "webhook",
        ]
    }

    /// Recursively redacts a JSON value based on field names. Sensitive
    /// scalars become [`REDACTED`]; sensitive objects/arrays keep only their
    /// field names and value types. Returns the redacted value and the number
    /// of redacted fields.
    pub fn redact_value(&self, value: &Value) -> (Value, usize) {
        match value {
            Value::Object(map) => {
                let mut count = 0;
                let mut output = serde_json::Map::new();
                for (key, field) in map {
                    if Self::is_sensitive_key(key) {
                        output.insert(key.clone(), type_placeholder(field));
                        count += 1;
                        continue;
                    }
                    let (redacted, nested) = self.redact_value(field);
                    output.insert(key.clone(), redacted);
                    count += nested;
                }
                (Value::Object(output), count)
            }
            Value::Array(items) => {
                let mut count = 0;
                let output = items
                    .iter()
                    .map(|field| {
                        let (redacted, nested) = self.redact_value(field);
                        count += nested;
                        redacted
                    })
                    .collect();
                (Value::Array(output), count)
            }
            Value::String(text) => {
                let (text, count) = self.redact_text(text);
                (Value::String(text), count)
            }
            other => (other.clone(), 0),
        }
    }

    pub fn redact_toml(&self, text: &str) -> Result<(String, usize), String> {
        fn visit(ctx: &RedactionContext, value: &mut toml::Value, auth: bool) -> usize {
            match value {
                toml::Value::Table(table) => {
                    let mut count = 0;
                    for (key, field) in table.iter_mut() {
                        let is_auth = key.eq_ignore_ascii_case("auth");
                        if (auth && !key.eq_ignore_ascii_case("method") && !field.is_table())
                            || (!is_auth && RedactionContext::is_sensitive_key(key))
                        {
                            *field = toml::Value::String(REDACTED.to_string());
                            count += 1;
                        } else {
                            count += visit(ctx, field, auth || is_auth);
                        }
                    }
                    count
                }
                toml::Value::Array(items) => {
                    items.iter_mut().map(|item| visit(ctx, item, auth)).sum()
                }
                toml::Value::String(text) => {
                    let (redacted, count) = ctx.redact_text(text);
                    *text = redacted;
                    count
                }
                _ => 0,
            }
        }
        let mut value =
            toml::from_str::<toml::Value>(text).map_err(|_| "Invalid configuration".to_string())?;
        let count = visit(self, &mut value, false);
        let output =
            toml::to_string(&value).map_err(|_| "Cannot serialize configuration".to_string())?;
        Ok((output, count))
    }

    /// Redacts frpc server settings before the effective TOML is rendered.
    /// `auth.method` survives because it controls which section the report
    /// shows; every value behind it is redacted.
    pub fn redact_server(
        &self,
        server: &OpenSourceFrpcDesktopServer,
    ) -> (OpenSourceFrpcDesktopServer, usize) {
        let mut output = server.clone();
        let mut count = 0;

        if !output.auth.token.is_empty() {
            output.auth.token = REDACTED.to_string();
            count += 1;
        }
        if !output.auth.oidc.client_secret.is_empty() {
            output.auth.oidc.client_secret = REDACTED.to_string();
            count += 1;
        }
        if !output.web_server.password.is_empty() {
            output.web_server.password = REDACTED.to_string();
            count += 1;
        }
        if !output.transport.tls.key_file.is_empty() {
            output.transport.tls.key_file = REDACTED.to_string();
            count += 1;
        }
        if !output.transport.tls.trusted_ca_file.is_empty() {
            output.transport.tls.trusted_ca_file =
                self.replace_paths(&output.transport.tls.trusted_ca_file);
        }

        if !output.metadatas.is_empty() {
            let value = serde_json::to_value(output.metadatas.clone()).unwrap_or(Value::Null);
            let (redacted, nested) = self.redact_value(&value);
            if let Value::Object(map) = redacted {
                if let Ok(parsed) = serde_json::from_value::<std::collections::HashMap<String, Value>>(
                    Value::Object(map),
                ) {
                    output.metadatas = parsed;
                }
            }
            count += nested;
        }

        if self.strict_privacy {
            if !output.server_addr.is_empty() {
                output.server_addr = hash_identifier(&output.server_addr);
                count += 1;
            }
            if !output.transport.tls.server_name.is_empty() {
                output.transport.tls.server_name =
                    hash_identifier(&output.transport.tls.server_name);
                count += 1;
            }
        }

        (output, count)
    }

    pub fn redact_proxy(&self, proxy: &FrpcProxy) -> (FrpcProxy, usize) {
        let mut output = proxy.clone();
        let mut count = 0;
        if !output.secret_key.is_empty() {
            output.secret_key = REDACTED.to_string();
            count += 1;
        }
        if !output.http_password.is_empty() {
            output.http_password = REDACTED.to_string();
            count += 1;
        }
        if !output.https2http_key_file.is_empty() {
            output.https2http_key_file = REDACTED.to_string();
            count += 1;
        }
        if !output.tls2raw_key_file.is_empty() {
            output.tls2raw_key_file = REDACTED.to_string();
            count += 1;
        }
        (output, count)
    }

    /// Applies all text-level redaction rules and returns the redacted text
    /// plus the number of replacements made.
    pub fn redact_text(&self, text: &str) -> (String, usize) {
        let mut count = 0;
        let mut output = text.to_string();

        let (cookie_out, cookie_count) = redact_cookie_headers(&output);
        output = cookie_out;
        count += cookie_count;

        let (pem_out, pem_count) = redact_pem_blocks(&output);
        output = pem_out;
        count += pem_count;

        let (url_out, url_count) = redact_url_userinfo(&output);
        output = url_out;
        count += url_count;

        let (bearer_out, bearer_count) = redact_bearer_tokens(&output);
        output = bearer_out;
        count += bearer_count;

        let (jwt_out, jwt_count) = redact_jwt_tokens(&output);
        output = jwt_out;
        count += jwt_count;

        let (query_out, query_count) = redact_query_secrets(&output);
        output = query_out;
        count += query_count;

        let (assign_out, assign_count) = redact_assignments(&output);
        output = assign_out;
        count += assign_count;

        let (normalized_out, normalized_count) = redact_named_fields(&output);
        output = normalized_out;
        count += normalized_count;

        let replaced = self.replace_paths(&output);
        if replaced != output {
            count += 1;
            output = replaced;
        }

        if self.strict_privacy {
            let (host_out, host_count) = redact_hosts(&output);
            output = host_out;
            count += host_count;
        }

        (output, count)
    }

    fn replace_paths(&self, text: &str) -> String {
        let mut output = text.to_string();
        if !self.home_dir.is_empty() && self.home_dir != "~" {
            output = output.replace(&self.home_dir, "~");
        }
        if !self.hostname.is_empty() {
            output = output.replace(&self.hostname, "<host>");
        }
        if !self.username.is_empty() {
            output = output.replace(&self.username, "<user>");
        }
        output
    }
}

/// Builds a placeholder that keeps only field names and value types.
fn type_placeholder(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, field)| (key.clone(), type_placeholder(field)))
                .collect(),
        ),
        Value::Array(_) => Value::String("array".to_string()),
        Value::String(_) => Value::String("string".to_string()),
        Value::Number(_) => Value::String("number".to_string()),
        Value::Bool(_) => Value::String("boolean".to_string()),
        Value::Null => Value::Null,
    }
}

fn hash_identifier(value: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    let digest = hasher.finalize();
    format!("<sha256:{}>", hex(&digest[..8]))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn redact_cookie_headers(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = String::new();
    for line in text.split_inclusive('\n') {
        let lower = line.to_ascii_lowercase();
        if let Some(start) = lower.find("cookie:") {
            let value_start = start + "cookie:".len();
            output.push_str(&line[..value_start]);
            output.push(' ');
            output.push_str(REDACTED);
            if line.ends_with('\n') {
                output.push('\n');
            }
            count += 1;
        } else {
            output.push_str(line);
        }
    }
    (output, count)
}

fn redact_named_fields(text: &str) -> (String, usize) {
    let bytes = text.as_bytes();
    let mut cursor = 0;
    let mut copied = 0;
    let mut output = String::new();
    let mut count = 0;
    while cursor < bytes.len() {
        if !(bytes[cursor].is_ascii_alphabetic() || bytes[cursor] == b'_') {
            cursor += 1;
            continue;
        }
        let start = cursor;
        while cursor < bytes.len()
            && (bytes[cursor].is_ascii_alphanumeric() || matches!(bytes[cursor], b'_' | b'-'))
        {
            cursor += 1;
        }
        if !RedactionContext::is_sensitive_key(&text[start..cursor]) {
            continue;
        }
        let mut operator = cursor;
        if operator < bytes.len() && matches!(bytes[operator], b'"' | b'\'') {
            operator += 1;
        }
        while operator < bytes.len() && matches!(bytes[operator], b' ' | b'\t') {
            operator += 1;
        }
        if operator >= bytes.len() || !matches!(bytes[operator], b'=' | b':') {
            continue;
        }
        let mut value_start = operator + 1;
        while value_start < bytes.len() && matches!(bytes[value_start], b' ' | b'\t') {
            value_start += 1;
        }
        if value_start >= bytes.len() || matches!(bytes[value_start], b'\r' | b'\n') {
            continue;
        }
        let quote = if matches!(bytes[value_start], b'"' | b'\'') {
            let quote = bytes[value_start];
            value_start += 1;
            Some(quote)
        } else {
            None
        };
        let mut end = value_start;
        while end < bytes.len() {
            if let Some(quote) = quote {
                if bytes[end] == quote {
                    break;
                }
                if bytes[end] == b'\\' && end + 1 < bytes.len() {
                    end += 2;
                    continue;
                }
            } else if bytes[end].is_ascii_whitespace()
                || matches!(bytes[end], b',' | b']' | b'}' | b'&' | b'#' | b'"' | b'\'')
            {
                break;
            }
            end += 1;
        }
        if end > value_start && &text[value_start..end] != REDACTED {
            output.push_str(&text[copied..value_start]);
            output.push_str(REDACTED);
            copied = end;
            count += 1;
        }
        cursor = end.max(cursor);
    }
    output.push_str(&text[copied..]);
    (output, count)
}

fn redact_pem_blocks(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = String::with_capacity(text.len());
    let mut in_block = false;
    let mut block_start = 0;
    for (index, line) in text.lines().enumerate() {
        let is_begin = line.contains("-----BEGIN") && line.contains("PRIVATE KEY");
        let is_end = line.contains("-----END") && line.contains("PRIVATE KEY");
        if is_begin {
            in_block = true;
            block_start = index;
        }
        if in_block {
            if is_end {
                if !output.is_empty() {
                    output.push('\n');
                }
                output.push_str(REDACTED);
                in_block = false;
                count += 1;
            }
            continue;
        }
        if !output.is_empty() {
            output.push('\n');
        }
        output.push_str(line);
    }
    if in_block {
        // Unterminated PEM block: drop it rather than leaking the remainder.
        let kept: Vec<&str> = text.lines().take(block_start).collect();
        let mut out = kept.join("\n");
        if !kept.is_empty() {
            out.push('\n');
        }
        out.push_str(REDACTED);
        count += 1;
        (out, count)
    } else {
        (output, count)
    }
}

fn redact_url_userinfo(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = text.to_string();
    let mut offset = 0;
    while offset < output.len() {
        let Some(rel) = output[offset..].find("://") else {
            break;
        };
        let start = offset + rel;
        let after_scheme = &output[start + 3..];
        let boundary = after_scheme
            .char_indices()
            .find(|(_, ch)| matches!(ch, '/' | '\\' | ' ' | '\t' | '\r' | '\n' | '?' | '#'))
            .map(|(index, _)| index)
            .unwrap_or(after_scheme.len());
        let authority = &after_scheme[..boundary];
        let at = match authority.rfind('@') {
            Some(index) => index,
            None => {
                offset = start + 3 + boundary.max(1);
                continue;
            }
        };
        let userinfo = &authority[..at];
        if !userinfo.contains(':') {
            offset = start + 3 + boundary.max(1);
            continue;
        }
        let replace_start = start + 3;
        let replace_end = replace_start + at + 1;
        output.replace_range(replace_start..replace_end, &format!("{REDACTED}@"));
        count += 1;
        offset = replace_start + REDACTED.len() + 1;
    }
    (output, count)
}

fn redact_bearer_tokens(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = String::with_capacity(text.len());
    let lower = text.to_ascii_lowercase();
    let mut offset = 0;
    while let Some(pos) = lower[offset..].find("bearer") {
        let abs = offset + pos;
        let before_ok = abs == 0 || !lower.as_bytes()[abs - 1].is_ascii_alphanumeric();
        let after_index = abs + 6;
        let after_ok =
            after_index >= text.len() || !lower.as_bytes()[after_index].is_ascii_alphanumeric();
        if before_ok && after_ok {
            let value_start = text[after_index..]
                .char_indices()
                .find(|(_, ch)| !ch.is_ascii_whitespace())
                .map(|(index, _)| after_index + index)
                .unwrap_or(after_index);
            let value_end = text[value_start..]
                .char_indices()
                .find(|(_, ch)| {
                    ch.is_ascii_whitespace() || matches!(ch, '"' | '\'' | ',' | ']' | '}')
                })
                .map(|(index, _)| value_start + index)
                .unwrap_or(text.len());
            output.push_str(&text[offset..abs]);
            output.push_str(REDACTED);
            count += 1;
            offset = value_end;
            if offset >= text.len() {
                break;
            }
            continue;
        }
        offset = after_index;
        if offset >= text.len() {
            break;
        }
    }
    output.push_str(&text[offset..]);
    (output, count)
}

fn redact_jwt_tokens(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = text.to_string();
    let mut offset = 0;
    while let Some(rel) = output[offset..].find("eyJ") {
        let start = offset + rel;
        let mut end = start;
        for ch in output[start..].chars() {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                end += ch.len_utf8();
            } else {
                break;
            }
        }
        let token = &output[start..end];
        let dots = token.bytes().filter(|byte| *byte == b'.').count();
        if dots >= 2 && token.len() >= 12 {
            output.replace_range(start..end, REDACTED);
            count += 1;
            offset = start + REDACTED.len();
        } else {
            offset = end;
        }
        if offset >= output.len() {
            break;
        }
    }
    (output, count)
}

fn redact_query_secrets(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = text.to_string();
    for key in RedactionContext::sensitive_assignment_keys() {
        let needle = format!("{key}=");
        let mut search = 0;
        while let Some(rel) = output[search..].to_ascii_lowercase().find(&needle) {
            let key_start = search + rel;
            let value_start = key_start + needle.len();
            let before_ok =
                key_start == 0 || !output.as_bytes()[key_start - 1].is_ascii_alphanumeric();
            if before_ok
                && value_start < output.len()
                && !matches!(output.as_bytes()[value_start], b'"' | b'\'')
            {
                let value_end = output[value_start..]
                    .char_indices()
                    .find(|(_, ch)| {
                        matches!(
                            ch,
                            '&' | '#' | ' ' | '\t' | '\r' | '\n' | '\'' | '"' | ',' | ']' | '}'
                        )
                    })
                    .map(|(index, _)| value_start + index)
                    .unwrap_or(output.len());
                output.replace_range(value_start..value_end, REDACTED);
                count += 1;
                search = value_start + REDACTED.len();
            } else {
                search = value_start;
            }
            if search >= output.len() {
                break;
            }
        }
    }
    (output, count)
}

fn redact_assignments(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = text.to_string();
    for key in RedactionContext::sensitive_assignment_keys() {
        let mut offset = 0;
        while let Some(rel) = output[offset..].to_ascii_lowercase().find(key) {
            let key_start = offset + rel;
            let key_end = key_start + key.len();
            let before_ok = key_start == 0
                || !(output.as_bytes()[key_start - 1].is_ascii_alphanumeric()
                    || output.as_bytes()[key_start - 1] == b'_');
            let after_ok = key_end >= output.len()
                || !(output.as_bytes()[key_end].is_ascii_alphanumeric()
                    || output.as_bytes()[key_end] == b'_');
            if !before_ok || !after_ok {
                offset = key_end;
                if offset >= output.len() {
                    break;
                }
                continue;
            }
            let operator = output[key_end..]
                .char_indices()
                .find(|(_, ch)| matches!(ch, '=' | ':'))
                .map(|(index, _)| key_end + index);
            let Some(op_index) = operator else {
                offset = key_end;
                if offset >= output.len() {
                    break;
                }
                continue;
            };
            let between = &output[key_end..op_index];
            if !between.chars().all(|ch| ch.is_ascii_whitespace()) {
                offset = key_end;
                if offset >= output.len() {
                    break;
                }
                continue;
            }
            let value_start = output[op_index + 1..]
                .char_indices()
                .find(|(_, ch)| !ch.is_ascii_whitespace())
                .map(|(index, _)| op_index + 1 + index)
                .unwrap_or(op_index + 1);
            if value_start >= output.len() {
                offset = op_index + 1;
                if offset >= output.len() {
                    break;
                }
                continue;
            }
            let first = output[value_start..].chars().next().unwrap();
            let (replace_start, value_end) = if first == '"' || first == '\'' {
                let close = output[value_start + first.len_utf8()..]
                    .find(first)
                    .map(|index| value_start + first.len_utf8() + index);
                (
                    value_start + first.len_utf8(),
                    close.unwrap_or(output.len()),
                )
            } else {
                (
                    value_start,
                    output[value_start..]
                        .char_indices()
                        .find(|(_, ch)| {
                            ch.is_ascii_whitespace()
                                || matches!(ch, ',' | ']' | '}' | '#' | '"' | '\'')
                        })
                        .map(|(index, _)| value_start + index)
                        .unwrap_or(output.len()),
                )
            };
            output.replace_range(replace_start..value_end, REDACTED);
            count += 1;
            offset = replace_start + REDACTED.len();
            if offset >= output.len() {
                break;
            }
        }
    }
    (output, count)
}

fn redact_hosts(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(host) = next_host(rest) {
        let start = host.0;
        let end = host.1;
        output.push_str(&rest[..start]);
        let original = &rest[start..end];
        output.push_str(&hash_identifier(original));
        count += 1;
        rest = &rest[end..];
    }
    output.push_str(rest);
    (output, count)
}

fn next_host(text: &str) -> Option<(usize, usize)> {
    for (start, ch) in text.char_indices() {
        if !(ch.is_ascii_alphanumeric() || ch == '[' || ch == ':') {
            continue;
        }
        if ch == '[' {
            if let Some(close) = text[start..].find(']') {
                let end = start + close + 1;
                if text[start + 1..end - 1]
                    .parse::<std::net::Ipv6Addr>()
                    .is_ok()
                {
                    return Some((start, end));
                }
            }
            continue;
        }
        if ch.is_ascii_hexdigit() || ch == ':' {
            let end = text[start..]
                .char_indices()
                .find(|(_, c)| !(c.is_ascii_hexdigit() || *c == ':' || *c == '.'))
                .map(|(index, _)| start + index)
                .unwrap_or(text.len());
            let candidate = &text[start..end];
            if candidate.bytes().filter(|byte| *byte == b':').count() >= 2
                && candidate.parse::<std::net::Ipv6Addr>().is_ok()
                && (start == 0 || !text.as_bytes()[start - 1].is_ascii_alphanumeric())
            {
                return Some((start, end));
            }
        }
        if ch.is_ascii_digit() {
            let mut end = start;
            let mut dots = 0;
            for (index, byte) in text.as_bytes()[start..].iter().enumerate() {
                if byte.is_ascii_digit() || *byte == b'.' {
                    if *byte == b'.' {
                        dots += 1;
                    }
                    end = start + index + 1;
                } else {
                    break;
                }
            }
            if dots == 3 && text[start..end].parse::<std::net::Ipv4Addr>().is_ok() {
                return Some((start, end));
            }
            continue;
        }
        let mut end = start;
        for (index, byte) in text.as_bytes()[start..].iter().enumerate() {
            if byte.is_ascii_alphanumeric() || *byte == b'-' || *byte == b'.' {
                end = start + index + 1;
            } else {
                break;
            }
        }
        let candidate = &text[start..end];
        let extension = candidate.rsplit('.').next().unwrap_or("");
        let known_files = ["toml", "log", "json", "yaml", "yml", "txt", "zip", "conf"];
        if candidate.contains('.')
            && extension.len() >= 2
            && extension.chars().all(|c| c.is_ascii_alphabetic())
            && !known_files.contains(&extension.to_ascii_lowercase().as_str())
            && !candidate.starts_with('.')
            && !candidate.ends_with('.')
            && (start == 0 || !text.as_bytes()[start - 1].is_ascii_alphanumeric())
            && (start == 0 || text.as_bytes()[start - 1] != b'/' || text[..start].ends_with("://"))
        {
            return Some((start, end));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(strict: bool) -> RedactionContext {
        RedactionContext {
            username: "alice".to_string(),
            home_dir: "/home/alice".to_string(),
            hostname: "alice-laptop".to_string(),
            strict_privacy: strict,
        }
    }

    #[test]
    fn redacts_toml_token_assignment() {
        let ctx = context(false);
        let input =
            "serverAddr = \"1.2.3.4\"\n[auth]\nmethod = \"token\"\ntoken = \"real-token\"\n";
        let (output, count) = ctx.redact_text(input);
        assert!(!output.contains("real-token"));
        assert!(output.contains(REDACTED));
        assert_eq!(count, 1);
        assert!(output.contains("serverAddr = \"1.2.3.4\""));
        let value: toml::Value = toml::from_str(&output).unwrap();
        assert_eq!(value["auth"]["token"].as_str(), Some(REDACTED));
    }

    #[test]
    fn redacts_jwt_bearer_and_password_url() {
        let ctx = context(false);
        let input = "Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJhIn0.sig\nlogin https://user:pass@example.com\n";
        let (output, _) = ctx.redact_text(input);
        assert!(!output.contains("eyJ"));
        assert!(!output.contains("pass@example.com"));
        assert!(output.contains("https://"));
    }

    #[test]
    fn redacts_pem_private_key_block() {
        let ctx = context(false);
        let input = "before\n-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkq\n-----END PRIVATE KEY-----\nafter\n";
        let (output, count) = ctx.redact_text(input);
        assert!(!output.contains("PRIVATE KEY"));
        assert!(output.contains(REDACTED));
        assert_eq!(count, 1);
        assert!(output.contains("before"));
        assert!(output.contains("after"));
    }

    #[test]
    fn normalizes_username_home_and_hostname() {
        let ctx = context(false);
        let input = "/home/alice/frpc.toml alice@alice-laptop";
        let (output, _) = ctx.redact_text(input);
        assert!(!output.contains("/home/alice"));
        assert!(!output.contains("alice@alice-laptop"));
        assert!(output.contains("~"));
        assert!(output.contains("<user>"));
        assert!(output.contains("<host>"));
    }

    #[test]
    fn strict_privacy_hashes_host_and_ip() {
        let ctx = context(true);
        let input = "serverAddr = \"1.2.3.4\"\nserverName = \"frps.example.com\"\n";
        let (output, count) = ctx.redact_text(input);
        assert!(!output.contains("1.2.3.4"));
        assert!(!output.contains("frps.example.com"));
        assert!(count >= 2);
        assert!(output.contains("<sha256:"));
    }

    #[test]
    fn strict_mode_keeps_filenames_and_versions() {
        let (output, _) = context(true).redact_text(
            "config.toml main.log manifest.json v2.1.1 example.com 1.2.3.4 2001:db8::42",
        );
        for value in ["config.toml", "main.log", "manifest.json", "v2.1.1"] {
            assert!(output.contains(value), "{output}");
        }
        assert!(!output.contains("example.com"));
        assert!(!output.contains("1.2.3.4"));
        assert!(!output.contains("2001:db8::42"));
    }

    #[test]
    fn redacts_key_variants() {
        let input = "secret_key=one client_secret=two access_token=three refresh_token=four private_key=five passphrase=six";
        let (output, _) = context(false).redact_text(input);
        for secret in ["one", "two", "three", "four", "five", "six"] {
            assert!(!output.contains(secret), "{output}");
        }
    }

    #[test]
    fn redacts_camel_case_keys_and_entire_cookie_headers() {
        let (output, _) = context(false).redact_text(
            "customClientSecret=sampleOne\nCookie: first=sampleTwo; second=sampleThree\n",
        );
        for secret in ["sampleOne", "sampleTwo", "sampleThree"] {
            assert!(!output.contains(secret), "{output}");
        }
    }

    #[test]
    fn structured_redaction_keeps_auth_field_names_and_types() {
        let ctx = context(false);
        let value = serde_json::json!({
            "serverAddr": "1.2.3.4",
            "auth": {"method": "token", "token": "abc", "oidc": {"clientID": "id", "clientSecret": "s"}}
        });
        let (output, count) = ctx.redact_value(&value);
        assert_eq!(count, 1);
        let auth = output.get("auth").unwrap();
        assert_eq!(auth.get("method").unwrap(), "string");
        assert_eq!(auth.get("token").unwrap(), "string");
        assert_eq!(auth.get("oidc").unwrap().get("clientID").unwrap(), "string");
        assert_eq!(
            auth.get("oidc").unwrap().get("clientSecret").unwrap(),
            "string"
        );
        assert_eq!(output.get("serverAddr").unwrap(), "1.2.3.4");
    }
}
