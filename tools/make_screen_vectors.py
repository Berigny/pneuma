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
# Each placeholder is long enough to hit if it were not a placeholder, so the
# exclusion, not the length or a character, is what keeps it (asserted below).
# `<` is not a secret-assign or bearer value byte, so an angle-bracket
# placeholder can stand only as a URL password.
SECRET_ASSIGN_SHELL = b"password=$DATABASE_PASSWORD"
SECRET_ASSIGN_ANGLE = b"https://alice:<password>@example.com/"
SECRET_ASSIGN_DUMMY = b"secret=placeholder"
PLACEHOLDER_STAND_INS = (
    (SECRET_ASSIGN_SHELL, b"password=xDATABASE_PASSWORD"),
    (SECRET_ASSIGN_ANGLE, b"https://alice:xpasswordx@example.com/"),
    (SECRET_ASSIGN_DUMMY, b"secret=placeholdr"),
)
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


# Separate secrets, longest first: each overlaps no other, so one scan finds
# all four and one pass redacts them.
SEPARATE_LONGEST_FIRST = b" ".join(b"password=" + b"v" * k for k in (20, 16, 12, 9))


# Contract edges, each pinned by its own case.
PEM_ENCRYPTED = (b"-----BEGIN ENCRYPTED PRIVATE KEY-----\nMIIE...\n"
                 b"-----END ENCRYPTED PRIVATE KEY-----\n")
PEM_BLANK_AFTER_FOOTER = b"intro\n" + PEM_BLOCK.rstrip(b"\n") + b"\r\n\n\nafter"
PEM_NO_FOOTER = b"intro\n-----BEGIN EC PRIVATE KEY-----\nMHcCAQEE..."
PEM_THEN_CERTIFICATE = (b"-----BEGIN RSA PRIVATE KEY-----\nMIIE...\n"
                        b"-----BEGIN CERTIFICATE-----\nMIIC...\n-----END CERTIFICATE-----\n")
PEM_KEY_AFTER_REFUSED = (b"-----BEGIN RSA PRIVATE KEY-----\nMIIEcut\n"
                         b"-----BEGIN EC PRIVATE KEY-----\nMHcCAQEE...\n-----END EC PRIVATE KEY-----\n")
PROVIDER_AT_OFFSET = b"use " + PROVIDER_KEY_48 + b" here"
PROVIDER_SHORT_AT_OFFSET = b"y" * 20 + b"sk-abcdef"
URL_EMPTY_USER = b"https://:SecretValue123@example.com"
URL_EMPTY_PASSWORD = b"https://alice:@example.com"
URL_SLASH_IN_USERINFO = b"https://example.com/a:SecretValue123@b"
URL_SPACE_IN_PASSWORD = b"https://alice:Secret Value@example.com"
URL_NO_AT = b"https://alice:SecretValue123"
URL_SECOND_COLON = b"https://alice:pa:ss12@example.com"
URL_ANGLE_UNCLOSED = b"https://alice:<abcd@example.com"
URL_SPACE_IN_USERNAME = b"https://ali ce:SecretValue123@example.com"
URL_TWO = b"see http://ann:pw1@h1 and ftp://bob:pw2@h2 ."
URL_SHELL_TWO_BYTES = b"https://alice:$X@example.com"
URL_DOLLAR_ALONE = b"https://alice:$@example.com"
URL_ANGLE_EMPTY = b"https://alice:<>@example.com"
URL_ANGLE_THREE = b"https://alice:<a>@example.com"
URL_ANGLE_INNER_CLOSE = b"https://alice:<a>b>@example.com"
URL_ANGLE_CONTROL = b"https://alice:<a\x1fb>@example.com"
URL_ANGLE_DELETE = b"https://alice:<a\x7fb>@example.com"
BEARER_DUMMY = b"Authorization: Bearer placeholder"
JWT_EMPTY_MIDDLE = JWT_PART1 + b".." + JWT_PART3
JWT_EMPTY_LAST = JWT_PART1 + b"." + JWT_PART2 + b"."
JWT_ENDS_IN_FIRST = JWT_PART1 + JWT_PART2
JWT_ENDS_IN_SECOND = JWT_PART1 + b"." + JWT_PART2
JWT_SHORT_AT_OFFSET = b"x" * 30 + b"eyJa.b.c"
JWT_LONG = JWT_PART1 + b"a" * 3000 + b"." + JWT_PART2 + b"." + JWT_PART3
SECRET_LONG = b"password=" + b"v" * 3000
SECRET_SPACES = b"password = hunter2hunter2 ; token :abcdefgh12 ; key: zz99zz99zz"
SECRET_NO_ASSIGN = b"password is hunter2hunter2, key   , token =  "

# Screen v2 (contract section 5): the forms of the six classes that v1 left
# with no hit and no leftover.
JSON_QUOTED_KEY = b'{"password": "hunter2hunter2xx"}'
NAMES_ANY_CASE = b"DB_PASSWORD=Xk29fLq8vN3p\nGITHUB_TOKEN=abcd1234efgh5678\nSecret: Zz99Zz99Zz"
PEM_INDENTED = (b"config:\n  key: |\n    -----BEGIN RSA PRIVATE KEY-----\n    MIIE...\n"
                b"    -----END RSA PRIVATE KEY-----\n  next: 1\n")
PEM_ESCAPED = (b'{"file_path":"/tmp/project/id_rsa","new_string":"-----BEGIN RSA PRIVATE KEY-----\\nMIIE...'
               b'\\n-----END RSA PRIVATE KEY-----\\n"}')
PROVIDER_KEY_164 = b"sk-proj-" + b"Ab1Cd2Ef3Gh4" * 13
PROVIDER_KEY_256 = b"sk-proj-" + b"Ab1Cd2Ef3Gh4Ij5K" * 15 + b"Lm6Nop7Q"
PROVIDER_KEY_257 = PROVIDER_KEY_256 + b"r"
JSON_IN_JSON = b'{"content":"{\\"password\\": \\"hunter2hunter2xx\\"}"}'
JSON_UNICODE_ESCAPE = b'{"note":"password\\u003dhunter2hunter2"}'
SINGLE_QUOTED = b"api_key = 'abcd1234efgh5678'"
JSON_BAD_ESCAPE = b'{"k":"\\q -----BEGIN RSA PRIVATE KEY-----"}'
# JSON escapes, each where it changes a hit: a name spelled with a \u
# escape is no hit in the bytes as they stand, so only the decoded value
# hits, and where the hit ends shows how each escape decoded.
JSON_ESCAPES_SLASH_B = b'{"v":"\\u0070assword=abcdefgh\\/ij\\bzz"}'
JSON_ESCAPES_HEX_CASE = (b'{"v":"\\u006Bey=abcdefgh\\fzz","w":"\\u006bey=abcdefgh\\tzz",'
                         b'"x":"t\\u006Fken=abcdefgh\\fzz","y":"toke\\u006e=abcdefgh\\fzz"}')
JSON_ESCAPES_ENDS = (b'{"v":"\\u0073ecret=abcdefgh\\rx","w":"\\u0074oken=abcdefgh\\"x",'
                     b'"z":"\\u0074oken=abcdefgh\\\\x","n":"\\u0074oken=abcdefgh\\nx"}')
PEM_THEN = b'{"v":"x\\n-----BEGIN EC PRIVATE KEY-----\\nAB'
JSON_SURROGATE_PAIR = PEM_THEN + b'\\ud83d\\ude00"}'
JSON_LONE_HIGH = PEM_THEN + b'\\ud83dz"}'
JSON_LONE_LOW = PEM_THEN + b'\\ude00"}'
JSON_HIGH_THEN_OTHER_ESCAPE = PEM_THEN + b'\\ud83d\\nDE00"}'
JSON_BAD_HEX = PEM_THEN + b'\\u00g0"}'
# The bytes between two strings are no string: the search goes on past a
# closing quote, not from it.
JSON_BETWEEN_STRINGS = b'"a" then \\n-----BEGIN RSA PRIVATE KEY-----"'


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
        hits_for("S22-separate-longest-first", SEPARATE_LONGEST_FIRST),
        redacted_case("S23-separate-redacted-in-one-pass", SEPARATE_LONGEST_FIRST, True, 1),
        hits_for("S24-encrypted-private-key", PEM_ENCRYPTED),
        hits_for("S25-blank-lines-after-footer", PEM_BLANK_AFTER_FOOTER),
        hits_for("S26-private-key-no-footer", PEM_NO_FOOTER),
        hits_for("S27-provider-key-at-offset", PROVIDER_AT_OFFSET),
        no_hit("S28-provider-key-short-at-offset", PROVIDER_SHORT_AT_OFFSET, "9 bytes after 20"),
        no_hit("S29-url-empty-username", URL_EMPTY_USER, "empty username"),
        no_hit("S30-url-empty-password", URL_EMPTY_PASSWORD, "empty password"),
        no_hit("S31-url-slash-in-userinfo", URL_SLASH_IN_USERINFO, "slash before the colon"),
        no_hit("S32-url-space-in-password", URL_SPACE_IN_PASSWORD, "whitespace in the password"),
        no_hit("S33-url-no-at", URL_NO_AT, "no @"),
        hits_for("S34-two-urls-after-text", URL_TWO),
        no_hit("S35-url-shell-variable-two-bytes", URL_SHELL_TWO_BYTES, "the shortest shell variable"),
        hits_for("S36-url-dollar-alone", URL_DOLLAR_ALONE),
        hits_for("S37-url-angle-empty", URL_ANGLE_EMPTY),
        no_hit("S38-url-angle-three-bytes", URL_ANGLE_THREE, "the shortest angle placeholder"),
        hits_for("S39-url-angle-inner-close", URL_ANGLE_INNER_CLOSE),
        hits_for("S40-url-angle-control-byte", URL_ANGLE_CONTROL),
        hits_for("S41-url-angle-delete-byte", URL_ANGLE_DELETE),
        no_hit("S42-bearer-dummy-word", BEARER_DUMMY, "dummy word"),
        no_hit("S43-jwt-empty-middle", JWT_EMPTY_MIDDLE, "empty second part"),
        no_hit("S44-jwt-empty-last", JWT_EMPTY_LAST, "empty third part"),
        no_hit("S45-jwt-ends-in-first-part", JWT_ENDS_IN_FIRST, "no dot before the end"),
        no_hit("S46-jwt-ends-in-second-part", JWT_ENDS_IN_SECOND, "one dot before the end"),
        no_hit("S47-jwt-short-at-offset", JWT_SHORT_AT_OFFSET, "8 bytes after 30"),
        hits_for("S48-jwt-longer-than-2048", JWT_LONG),
        hits_for("S49-secret-longer-than-2048", SECRET_LONG),
        hits_for("S50-secret-spaces-around-assign", SECRET_SPACES),
        no_hit("S51-secret-name-without-assign", SECRET_NO_ASSIGN, "no = or : after the name"),
        hits_for("S52-url-second-colon", URL_SECOND_COLON),
        hits_for("S53-url-angle-unclosed", URL_ANGLE_UNCLOSED),
        hits_for("S54-url-space-in-username", URL_SPACE_IN_USERNAME),
        hits_for("S55-private-key-other-end-line", PEM_THEN_CERTIFICATE),
        hits_for("S56-private-key-after-a-refused-header", PEM_KEY_AFTER_REFUSED),
        hits_for("S57-quoted-key-in-json", JSON_QUOTED_KEY),
        redacted_case("S58-quoted-key-redacted-stays-json", JSON_QUOTED_KEY, True, 1),
        hits_for("S59-names-in-any-case", NAMES_ANY_CASE),
        hits_for("S60-indented-private-key", PEM_INDENTED),
        hits_for("S61-escaped-private-key-in-json", PEM_ESCAPED),
        redacted_case("S62-escaped-private-key-redacted-stays-json", PEM_ESCAPED, True, 1),
        hits_for("S63-provider-key-164", PROVIDER_KEY_164),
        hits_for("S64-provider-key-256", PROVIDER_KEY_256),
        leftovers_case("S65-provider-key-257", PROVIDER_KEY_257, True, {"provider-key": "1"}),
        hits_for("S66-json-in-a-json-string", JSON_IN_JSON),
        hits_for("S67-unicode-escape-in-json", JSON_UNICODE_ESCAPE),
        hits_for("S68-single-quoted-value", SINGLE_QUOTED),
        no_hit("S69-bad-escape-is-not-decoded", JSON_BAD_ESCAPE, "a string with \\q is not a JSON string"),
        hits_for("S70-json-slash-and-backspace-escapes", JSON_ESCAPES_SLASH_B),
        hits_for("S71-json-hex-in-either-case", JSON_ESCAPES_HEX_CASE),
        hits_for("S72-json-escapes-that-end-a-value", JSON_ESCAPES_ENDS),
        hits_for("S73-json-surrogate-pair", JSON_SURROGATE_PAIR),
        no_hit("S74-json-lone-high-surrogate", JSON_LONE_HIGH, "a high surrogate alone"),
        no_hit("S75-json-lone-low-surrogate", JSON_LONE_LOW, "a low surrogate alone"),
        no_hit("S76-json-high-surrogate-then-another-escape", JSON_HIGH_THEN_OTHER_ESCAPE, "not a \\u escape"),
        no_hit("S77-json-bad-hex-digit", JSON_BAD_HEX, "g is no hex digit"),
        no_hit("S78-json-between-two-strings", JSON_BETWEEN_STRINGS, "after a string, past its closing quote"),
    ]
    # Each placeholder case would hit if its value were not a placeholder.
    for kept, stand_in in PLACEHOLDER_STAND_INS:
        assert not scan(kept) and scan(stand_in), f"{kept!r} is kept by its placeholder alone"
    assert len(scan(SECRET_SPACES)) == 3, "S50 must find three assignments"
    assert len(scan(URL_TWO)) == 2, "S34 must find both URLs"
    for b in (PEM_ENCRYPTED, PEM_BLANK_AFTER_FOOTER, PEM_NO_FOOTER, URL_DOLLAR_ALONE, URL_ANGLE_EMPTY,
              URL_ANGLE_INNER_CLOSE, URL_ANGLE_CONTROL, URL_SECOND_COLON, URL_ANGLE_UNCLOSED, URL_SPACE_IN_USERNAME, URL_ANGLE_DELETE, JWT_LONG, SECRET_LONG,
              PROVIDER_AT_OFFSET):
        assert len(scan(b)) == 1, f"{b[:40]!r} must give one hit"
    assert len(scan(SEPARATE_LONGEST_FIRST)) == 4, "S22 must find all four secrets"
    s55 = scan(PEM_THEN_CERTIFICATE)
    assert [(h.start, h.end) for h in s55] == [(0, len(PEM_THEN_CERTIFICATE))], "S55 must run to the end"
    s56 = scan(PEM_KEY_AFTER_REFUSED)
    ec = PEM_KEY_AFTER_REFUSED.index(b"-----BEGIN EC")
    assert [(h.start, h.end) for h in s56] == [(ec, len(PEM_KEY_AFTER_REFUSED))], "S56 must hit the EC block"

    # Screen v2: each form has its hits where the contract puts them.
    v = scan(JSON_QUOTED_KEY)
    assert [(h.class_, JSON_QUOTED_KEY[h.start:h.end]) for h in v] == [(Class.SecretAssign, b"hunter2hunter2xx")], \
        "S57 must hit the quoted value alone"
    assert redact(JSON_QUOTED_KEY)["bytes"] == b'{"password": "[redacted:secret-assign]"}', "S58 stays JSON"
    assert [h.class_ for h in scan(NAMES_ANY_CASE)] == [Class.SecretAssign] * 3, "S59 must find three names"
    assert sorted(NAMES_ANY_CASE[h.start:h.start + 3] for h in scan(NAMES_ANY_CASE)) == [b"PAS", b"Sec", b"TOK"], \
        "S59's hits start at the names"
    v = scan(PEM_INDENTED)
    assert [(h.class_, PEM_INDENTED[h.start:h.start + 10], PEM_INDENTED[h.start - 4:h.start]) for h in v] == \
        [(Class.PrivateKey, b"-----BEGIN", b"    ")], "S60 must hit past the blanks"
    assert PEM_INDENTED[v[0].end:] == b"  next: 1\n", "S60 ends after the indented footer"
    assert [(h.class_, h.end) for h in scan(PEM_ESCAPED)] == [(Class.PrivateKey, len(PEM_ESCAPED) - 2)], \
        "S61 must hit the escaped block to its last escape"
    import json as _json
    assert _json.loads(redact(PEM_ESCAPED)["bytes"])["new_string"] == "[redacted:private-key]", "S62 stays JSON"
    assert (len(PROVIDER_KEY_164), len(PROVIDER_KEY_256), len(PROVIDER_KEY_257)) == (164, 256, 257)
    assert len(scan(PROVIDER_KEY_164)) == 1 and len(scan(PROVIDER_KEY_256)) == 1, "S63 and S64 must hit"
    v = scan(JSON_IN_JSON)
    assert [(h.class_, JSON_IN_JSON[h.start:h.end]) for h in v] == [(Class.SecretAssign, b"hunter2hunter2xx")], \
        "S66 must hit the value inside the escaped quotes"
    v = scan(JSON_UNICODE_ESCAPE)
    assert [JSON_UNICODE_ESCAPE[h.start:h.end] for h in v] == [b"password\\u003dhunter2hunter2"], \
        "S67's hit covers the escape"
    assert [SINGLE_QUOTED[h.start:h.end] for h in scan(SINGLE_QUOTED)] == [b"abcd1234efgh5678"], "S68"
    assert not any(leftovers(JSON_BAD_ESCAPE).values()), "S69 leaves no leftover"

    def ends(b):
        return sorted(b[h.start:h.end] for h in scan(b))
    assert ends(JSON_ESCAPES_SLASH_B) == [b"\\u0070assword=abcdefgh\\/ij"], "S70"
    assert ends(JSON_ESCAPES_HEX_CASE) == [b"\\u006Bey=abcdefgh", b"\\u006bey=abcdefgh", b"t\\u006Fken=abcdefgh",
                                          b"toke\\u006e=abcdefgh"], "S71"
    assert ends(JSON_ESCAPES_ENDS) == [b"\\u0073ecret=abcdefgh"] + [b"\\u0074oken=abcdefgh"] * 3, "S72"
    assert [(h.class_, h.end) for h in scan(JSON_SURROGATE_PAIR)] == [(Class.PrivateKey, len(JSON_SURROGATE_PAIR) - 2)], \
        "S73 runs to the pair's end"
    for b in (JSON_LONE_HIGH, JSON_LONE_LOW, JSON_HIGH_THEN_OTHER_ESCAPE, JSON_BAD_HEX, JSON_BETWEEN_STRINGS):
        assert not any(leftovers(b).values()), f"{b!r} leaves no leftover"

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
