#!/usr/bin/env python3
"""Generate spikes/vectors/screen/cases.json from docs/contracts/screen.md.

The contract is the source; tools/ref/screen.py is its reference in Python,
standard library only. Before anything is written this script asserts the six
classes, the placeholder exclusions, the redaction fixed-point bound, that
hashes and citations are kept, and that removing any class changes some case.

    python3 tools/make_screen_vectors.py           write the file
    python3 tools/make_screen_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract.
"""

import sys

from ref import run, screen
from ref.screen import Class, Pattern, scan, scan_without, redact, leftovers

ABOUT = "docs/contracts/screen.md"
CONTRACT = "screen"


def hexed(b: bytes, note: str = "") -> dict:
    """A utf8_hex carrier for secret-shaped bytes."""
    out = {"utf8_hex": b.hex()}
    if note:
        out["note"] = note
    return out


def hit_json(h):
    return {"class": h.class_.value, "start": str(h.start), "end": str(h.end)}


def hits_for(name: str, b: bytes) -> dict:
    """A case that expects the given bytes to scan to the hits screen.scan
    returns, with a `without` map showing how omitting each class changes the
    count."""
    base = scan(b)
    without = {}
    for p in Pattern.ALL:
        if p is Pattern.All:
            continue
        omitted = scan_without(b, p)
        without[p.value] = str(len(omitted))
    return {
        "name": name,
        "input": {"bytes": hexed(b)},
        "expect": {
            "hits": [hit_json(h) for h in base],
            "without": without,
        },
    }


def no_hit(name: str, b: bytes, note: str = "") -> dict:
    return {
        "name": name,
        "input": {"bytes": hexed(b, note)},
        "expect": {"hits": []},
    }


def redacted_case(name: str, b: bytes, expect_fixed: bool, expect_passes: int | None = None) -> dict:
    r = redact(b)
    if expect_passes is not None:
        assert r["passes"] == expect_passes, f"{name}: expected {expect_passes} passes, got {r['passes']}"
    assert r["fixed"] == expect_fixed, f"{name}: fixed={r['fixed']}"
    counts = {c.value: str(n) for c, n in r["counts"].items() if n}
    return {
        "name": name,
        "input": {"bytes": hexed(b)},
        "expect": {
            "redacted": {
                "bytes": hexed(r["bytes"]),
                "counts": counts,
                "passes": str(r["passes"]),
                "fixed": r["fixed"],
            }
        },
    }


def leftovers_case(name: str, b: bytes, expect_scan_empty: bool, expect_leftovers: dict) -> dict:
    scan_hits = scan(b)
    assert (not scan_hits) == expect_scan_empty, f"{name}: scan mismatch"
    left = leftovers(b)
    left_counts = {c.value: str(n) for c, n in left.items() if n}
    assert left_counts == expect_leftovers, f"{name}: leftovers {left_counts} != {expect_leftovers}"
    return {
        "name": name,
        "input": {"bytes": hexed(b)},
        "expect": {
            "hits": [],
            "leftovers": left_counts,
        },
    }


# ---------------------------------------------------------------------------
# Synthetic secrets

PEM_BLOCK = b"-----BEGIN RSA PRIVATE KEY-----\nMIIE...\n-----END RSA PRIVATE KEY-----\n"
PEM_MISMATCH = b"-----BEGIN RSA PRIVATE KEY-----\nMIIE...\n-----END OPENSSH PRIVATE KEY-----\n"

PROVIDER_BODY_48 = b"Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3"
PROVIDER_KEY_48 = b"sk-" + PROVIDER_BODY_48
PROVIDER_KEY_20 = b"sk-" + b"12345678901234567"

URL_WITH_PASS = b"https://alice:SecretValue123@example.com/path"
URL_NO_PASS = b"https://alice@example.com/path"

BEARER_TOKEN = b"d2hhdGV2ZXI="
BEARER_HIT = b"Authorization: Bearer " + BEARER_TOKEN
BEARER_SHORT = b"Authorization: Bearer x"

JWT_PART1 = b"eyJhbGciOiJub25lIn0"
JWT_PART2 = b"eyJzdWIiOiIxMjMifQ"
JWT_PART3 = b"c2lnbmF0dXJl"
JWT_HIT = JWT_PART1 + b"." + JWT_PART2 + b"." + JWT_PART3
JWT_MISS = b"abc.def.ghi"

SECRET_ASSIGN_HIT = b"password=SecretValue123"
SECRET_ASSIGN_SHORT = b"password=short"
SECRET_ASSIGN_SHELL = b"password=$VAR"
SECRET_ASSIGN_ANGLE = b"token=<placeholder>"
SECRET_ASSIGN_DUMMY = b"key=example"
SECRET_ASSIGN_LEFT = b"secret=abc12"

COMMIT_HASH = b"a" * 40
SHA256_HASH = b"b" * 64
CITATION = b"record://sha256:" + SHA256_HASH

# Nested: a private-key block whose body contains a JWT.
NESTED_BLOCK = (
    b"-----BEGIN RSA PRIVATE KEY-----\n"
    + JWT_HIT
    + b"\n-----END RSA PRIVATE KEY-----\n"
)

# Four layers: private-key -> url -> secret-assign -> jwt.
JWT_INNER = JWT_HIT
SECRET_IN_URL = b"token=" + JWT_INNER
URL_IN_BLOCK = b"https://user:" + SECRET_IN_URL + b"@host"
FOUR_LAYERS = (
    b"-----BEGIN RSA PRIVATE KEY-----\n"
    + URL_IN_BLOCK
    + b"\n-----END RSA PRIVATE KEY-----\n"
)


def build():
    cases = [
        hits_for("S1-private-key-hit", PEM_BLOCK),
        leftovers_case("S2-private-key-mismatch", PEM_MISMATCH, True, {"private-key": "1"}),
        hits_for("S3-provider-key-hit", PROVIDER_KEY_48),
        leftovers_case("S4-provider-key-short", PROVIDER_KEY_20, True, {"provider-key": "1"}),
        hits_for("S5-url-userinfo-hit", URL_WITH_PASS),
        no_hit("S6-url-userinfo-no-password", URL_NO_PASS, "no password in userinfo"),
        hits_for("S7-bearer-hit", BEARER_HIT),
        no_hit("S8-bearer-short", BEARER_SHORT, "value too short"),
        hits_for("S9-jwt-hit", JWT_HIT),
        no_hit("S10-jwt-miss", JWT_MISS, "first part does not start eyJ"),
        hits_for("S11-secret-assign-hit", SECRET_ASSIGN_HIT),
        leftovers_case("S12-secret-assign-short", SECRET_ASSIGN_SHORT, True, {"secret-assign": "1"}),
        no_hit("S13-shell-variable", SECRET_ASSIGN_SHELL, "shell variable excluded"),
        no_hit("S14-angle-placeholder", SECRET_ASSIGN_ANGLE, "angle placeholder excluded"),
        no_hit("S15-dummy-word", SECRET_ASSIGN_DUMMY, "dummy word excluded"),
        redacted_case("S16-nested-secret", NESTED_BLOCK, True, 2),
        redacted_case("S17-four-layers", FOUR_LAYERS, False, 3),
        no_hit("S18-commit-hash-kept", COMMIT_HASH, "40-hex commit hash"),
        no_hit("S19-sha256-kept", SHA256_HASH, "64-hex SHA-256"),
        no_hit("S20-citation-kept", CITATION, "record://sha256 citation"),
        leftovers_case("S21-leftovers-near-miss", SECRET_ASSIGN_LEFT, True, {"secret-assign": "1"}),
    ]

    # Assertions over the whole contract.
    assert scan(PEM_BLOCK), "S1 must hit"
    assert not scan(PEM_MISMATCH), "S2 must not hit"
    assert scan(PROVIDER_KEY_48), "S3 must hit"
    assert not scan(PROVIDER_KEY_20), "S4 must not scan"
    assert leftovers(PROVIDER_KEY_20)[Class.ProviderKey] == 1, "S4 must be leftover"
    assert scan(URL_WITH_PASS), "S5 must hit"
    assert not scan(URL_NO_PASS), "S6 must not hit"
    assert scan(BEARER_HIT), "S7 must hit"
    assert not scan(BEARER_SHORT), "S8 must not hit"
    assert scan(JWT_HIT), "S9 must hit"
    assert not scan(JWT_MISS), "S10 must not hit"
    assert scan(SECRET_ASSIGN_HIT), "S11 must hit"
    assert not scan(SECRET_ASSIGN_SHORT), "S12 must not hit"
    assert not scan(SECRET_ASSIGN_SHELL), "S13 must not hit"
    assert not scan(SECRET_ASSIGN_ANGLE), "S14 must not hit"
    assert not scan(SECRET_ASSIGN_DUMMY), "S15 must not hit"
    assert not scan(COMMIT_HASH), "S18 must not hit"
    assert not scan(SHA256_HASH), "S19 must not hit"
    assert not scan(CITATION), "S20 must not hit"

    # Removing any class changes some case.
    for p in Pattern.ALL:
        if p is Pattern.All:
            continue
        found = False
        for c in cases:
            b = bytes.fromhex(c["input"]["bytes"]["utf8_hex"])
            if len(scan(b)) != len(scan_without(b, p)):
                found = True
                break
        assert found, f"removing {p.value} changes no case"

    return {"cases.json": {
        "about": f"{ABOUT} section 1-3",
        "contract": CONTRACT,
        "version": "1",
        "cases": cases,
    }}


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build))
