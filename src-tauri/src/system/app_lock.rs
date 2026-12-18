use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub const MIN_PASSWORD_CHARS: usize = 6;
pub const MAX_PASSWORD_CHARS: usize = 128;
pub const MAX_AUTO_LOCK_MINUTES: i64 = 1440;

/// `0` means auto-lock is disabled.
pub fn is_valid_auto_lock_minutes(minutes: i64) -> bool {
    (0..=MAX_AUTO_LOCK_MINUTES).contains(&minutes)
}

/// Whether the app must show the lock screen when it starts. A lock that only
/// lives in memory can be bypassed by killing the process, so a locked state
/// recorded at exit keeps the app locked on the next start even when
/// "lock on startup" is disabled.
pub fn should_start_locked(
    lock_enabled: bool,
    lock_on_startup: bool,
    locked_at_exit: bool,
) -> bool {
    lock_enabled && (lock_on_startup || locked_at_exit)
}

/// Validates a password chosen by the user. The password is never trimmed:
/// leading and trailing spaces are part of what the user typed.
pub fn validate_new_password(password: &str) -> Result<(), &'static str> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_CHARS {
        return Err("Password must be at least 6 characters");
    }
    if len > MAX_PASSWORD_CHARS {
        return Err("Password is too long");
    }
    Ok(())
}

/// Hashes a password with Argon2id. The returned PHC string carries the salt
/// and parameters, so the database only needs this single value.
pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, encoded: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(encoded) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashed_passwords_verify_only_with_the_original() {
        let hash = hash_password("correct horse battery staple").unwrap();
        assert!(verify_password("correct horse battery staple", &hash));
        assert!(!verify_password("wrong password", &hash));
    }

    #[test]
    fn hashes_are_salted_per_call() {
        let first = hash_password("same password").unwrap();
        let second = hash_password("same password").unwrap();
        assert_ne!(first, second);
        assert!(verify_password("same password", &first));
        assert!(verify_password("same password", &second));
    }

    #[test]
    fn length_rules_count_characters_not_bytes() {
        assert!(validate_new_password("12345").is_err());
        assert!(validate_new_password("123456").is_ok());
        assert!(validate_new_password("密码密码密码").is_ok());
        assert!(validate_new_password(&"a".repeat(MAX_PASSWORD_CHARS + 1)).is_err());
    }

    #[test]
    fn malformed_hashes_never_verify() {
        assert!(!verify_password("anything", "not-a-phc-string"));
    }

    #[test]
    fn startup_locks_when_configured_or_when_the_app_exited_locked() {
        assert!(!should_start_locked(false, true, true));
        assert!(should_start_locked(true, true, false));
        assert!(should_start_locked(true, false, true));
        assert!(should_start_locked(true, true, true));
        assert!(!should_start_locked(true, false, false));
    }

    #[test]
    fn auto_lock_minutes_allow_disabled_and_bounded_values() {
        assert!(is_valid_auto_lock_minutes(0));
        assert!(is_valid_auto_lock_minutes(15));
        assert!(is_valid_auto_lock_minutes(MAX_AUTO_LOCK_MINUTES));
        assert!(!is_valid_auto_lock_minutes(-1));
        assert!(!is_valid_auto_lock_minutes(MAX_AUTO_LOCK_MINUTES + 1));
    }
}
