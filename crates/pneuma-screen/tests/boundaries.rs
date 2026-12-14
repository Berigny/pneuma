//! Boundary cases for the character predicates and placeholder checks.

#![allow(clippy::unwrap_used)]

use pneuma_screen::{leftovers, scan, Class};

fn no_hit(bytes: &[u8]) {
    assert!(
        scan(bytes).is_empty(),
        "expected no hits for {:?}",
        std::str::from_utf8(bytes)
    );
}

fn one_hit(bytes: &[u8], class: Class) {
    let hits = scan(bytes);
    assert_eq!(
        hits.len(),
        1,
        "expected one hit for {:?}",
        std::str::from_utf8(bytes)
    );
    assert_eq!(hits[0].class, class);
}

#[test]
fn provider_key_rejects_invalid_body_char() {
    // Invalid byte appears just before the 32-byte minimum, so a mutant that
    // consumes it would reach the minimum and form a hit.
    no_hit(b"sk-1234567890123456789012345678?");
}

#[test]
fn bearer_rejects_invalid_value_char() {
    // Value before the invalid byte is too short for a hit.
    no_hit(b"Authorization: Bearer 1234567?");
}

#[test]
fn jwt_rejects_invalid_part_char() {
    // Invalid byte appears before the first dot, so the JWT shape is incomplete.
    no_hit(b"eyJabc!def.ghi.jkl");
}

#[test]
fn jwt_rejects_non_eyj_prefix() {
    no_hit(b"eyXhbGciOiJub25lIn0.eyJzdWIiOiIxMjMifQ.c2lnbmF0dXJl");
}

#[test]
fn secret_assign_rejects_invalid_value_char() {
    // Value before the invalid byte is below the 8-byte minimum.
    no_hit(b"password=Short:123");
}

#[test]
fn url_userinfo_rejects_space_in_password() {
    // ASCII whitespace is forbidden in the password.
    no_hit(b"https://user:pass word@host");
}

#[test]
fn url_userinfo_shell_variable_password_excluded() {
    // A shell-variable password is excluded as a placeholder; the variable
    // contains an underscore so the char-check mutant is caught.
    no_hit(b"https://user:$VAR_NAME@host");
}

#[test]
fn url_userinfo_angle_placeholder_password_excluded() {
    // An angle-bracket password is excluded as a placeholder.
    no_hit(b"https://user:<x>@host");
}

#[test]
fn shell_variable_two_char_excluded() {
    no_hit(b"password=$A");
}

#[test]
fn angle_placeholder_one_char_excluded() {
    no_hit(b"token=<x>");
}

#[test]
fn short_provider_key_is_leftover() {
    let left = leftovers(b"sk-12345678901234567");
    assert_eq!(left[&Class::ProviderKey], 1);
}

#[test]
fn short_secret_assign_is_leftover() {
    let left = leftovers(b"secret=abc12");
    assert_eq!(left[&Class::SecretAssign], 1);
}

#[test]
fn provider_key_body_underscore_is_allowed() {
    one_hit(b"sk-1234567890123456_789012345678", Class::ProviderKey);
}

#[test]
fn provider_key_body_hyphen_is_allowed() {
    one_hit(b"sk-1234567890123456-789012345678", Class::ProviderKey);
}

#[test]
fn jwt_body_underscore_is_allowed() {
    one_hit(
        b"eyJ_bGciOiJub25lIn0.eyJzdWIiOiIxMjMifQ.c2lnbmF0dXJl",
        Class::Jwt,
    );
}

#[test]
fn jwt_body_hyphen_is_allowed() {
    one_hit(
        b"eyJ-bGciOiJub25lIn0.eyJzdWIiOiIxMjMifQ.c2lnbmF0dXJl",
        Class::Jwt,
    );
}

#[test]
fn bearer_body_plus_is_allowed() {
    one_hit(b"Authorization: Bearer d2hhdGV2ZXI+", Class::Bearer);
}

#[test]
fn bearer_body_slash_is_allowed() {
    one_hit(b"Authorization: Bearer d2hhdGV2ZXIv", Class::Bearer);
}

#[test]
fn bearer_body_equals_is_allowed() {
    one_hit(b"Authorization: Bearer d2hhdGV2ZXI9", Class::Bearer);
}

#[test]
fn bearer_body_underscore_is_allowed() {
    one_hit(b"Authorization: Bearer d2hhdGV2ZXI_", Class::Bearer);
}

#[test]
fn bearer_body_hyphen_is_allowed() {
    one_hit(b"Authorization: Bearer d2hhdGV2ZXI-", Class::Bearer);
}

#[test]
fn secret_assign_value_special_chars_allowed() {
    one_hit(b"password=!@#$%^&*", Class::SecretAssign);
}

#[test]
fn shell_variable_long_excluded() {
    no_hit(b"password=$ABCDEFGH");
}

#[test]
fn angle_placeholder_long_excluded() {
    no_hit(b"token=<PLACEHOLDER>");
}

#[test]
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "a test, not the crate: it times the scan so a quadratic one fails"
)]
fn many_urls_with_no_userinfo_scan_in_linear_time() {
    // Each scheme's search for its userinfo stops at the next `/` or `@`.
    // A search to the next `@` alone made this input quadratic: about
    // 200,000 searches of the 6 MB that follow each, hours in a debug
    // build. In linear time it takes well under a minute.
    let mut b = Vec::new();
    for i in 0..200_000u32 {
        b.extend_from_slice(format!("see https://example.org/p{i} ok\n").as_bytes());
    }
    b.extend_from_slice(b"and https://ann:SecretValue123@example.com\n");
    let started = std::time::Instant::now();
    let hits = scan(&b);
    let left = leftovers(&b);
    assert!(started.elapsed() < std::time::Duration::from_secs(60));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].class, Class::UrlUserinfo);
    assert_eq!(left[&Class::UrlUserinfo], 1);
}

#[test]
fn a_pass_never_grows_its_buffer() {
    // A label longer than its hit: the pass's buffer is sized exactly, so
    // it is never reallocated, which would leave the first allocation's
    // copy of the input uncleared. `Vec::with_capacity` gives exactly the
    // capacity asked for.
    let r = pneuma_screen::redact(b"x password=SecretValue123 y");
    assert_eq!(r.bytes, b"x [redacted:secret-assign] y");
    assert_eq!(r.bytes.capacity(), r.bytes.len());
}
