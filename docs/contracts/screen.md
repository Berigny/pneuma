# Screen: contract

This contract fixes the secret screen of design 6 and foundation section 3.3's `pneuma-screen`: a local scan for keys, tokens and passwords run on every stream a capture seals before the blob is written. It declares six classes in a small grammar, not regular expressions, so the Python reference and the Rust crate agree exactly. This is screen v2 (section 5). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design section 6 ("Writing": the screen runs before sealing, the witness compare runs before it), foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal, mutants), 3.2 (dependencies), 3.3 (`pneuma-screen`), 4.2 (pure crates), 5.7 (the crate's tests), 7.1 (F4.3) and 12 (question 14); `docs/decisions.md`, "Defaults taken" of 2026-12-12 (question 14), and the owner's decisions of 2026-12-14 on the F4 milestone review (K10). No CER code is used.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_screen_vectors.py` | The generator. Before it writes anything it asserts the grammar's six classes, each screen v2 form where section 5 puts its hit, the placeholder exclusions, that redaction reaches a fixed point in at most 3 passes on every case except S17, which pins a secret nested three deep, that a 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256:<64 hex>` citation are kept with zero leftovers, and that removing any one class changes some case. `--check` fails when a committed file differs from a fresh run, a case id below has no vector case, or the "Ablation" table does not match the reference. There are no checks against CER (`--cer`). |
| `tools/ref/screen.py` | The reference: the declared grammar for the six classes, placeholder exclusions, `scan`, `redact` (fixed point, at most 3 passes), `leftovers` (looser lengths), `scan_without` and `VERSION`. Standard library only. |
| `spikes/vectors/screen/cases.json` | S1-S78: a hit and a near miss per class, placeholder exclusions, a nested secret that needs a second pass, a secret nested three deep that takes all 3 passes, hashes and citations kept, a near miss caught only by leftovers, the contract's edges, and screen v2's forms and JSON escapes (S57-S78). |
| `crates/pneuma-screen/` | The crate (F4.3): a pure crate with `scan`, `redact`, `leftovers`, `scan_without`, `VERSION`, `Class`, `Pattern` and `Hit`. |
| `crates/pneuma-screen/tests/vectors.rs` | Every vector case through the crate, each hit's bytes mapped back as section 1.9 says. |
| `crates/pneuma-screen/tests/props.rs` | The properties of [foundation 5.7](../foundation.md#57-pneuma-screen) with `proptest`. |
| `crates/pneuma-screen/tests/canary.rs` | A planted secret appears in no error, event or report. |

Every offset and count in these files is a JSON string. Every secret-shaped input is carried as `utf8_hex`.

## 1. The six classes

Screen v2 has six classes, in a small declared grammar. A class is a match over bytes, not a regular expression, and the Rust crate and Python reference implement the same grammar. All literals are ASCII and case-sensitive unless stated. Spaces in grammars are literal U+0020.

### 1.1 `private-key`

A PEM-like private-key block.

- A **header line** is a line that begins, after any blanks (U+0020 and U+0009), with `-----BEGIN ` and ends with ` PRIVATE KEY-----`, so an indented block, as in a YAML file, is read (S60).
- A **footer line** is a line that begins, after any blanks, with `-----END ` and ends with ` PRIVATE KEY-----`. Another `-----END ` line, such as a certificate's, is not a footer line (S55).
- A hit starts at the header line's `-----BEGIN `, past its blanks, and ends at the last byte of the matching footer line, including any line-ending bytes that follow it.
- The footer matches when it names the same kind of key as the header: the bytes between `-----END ` and the line's end equal those between `-----BEGIN ` and the header's end. Blanks before either are not part of the comparison. Line-ending bytes are not part of either.
- If no footer line follows the header, the hit runs from the header's first byte to the end of the input.
- If the next footer line names another kind, the block is refused and is not a hit (S2); `leftovers` still counts its header. The scan goes on from the line after the refused header, so a header between the two starts a block of its own (S56).

The text between the header and footer is not checked. The class exists to catch PEM-like private-key blocks in tool outputs, pastes and card text.

### 1.2 `provider-key`

A provider key with a literal prefix, a fixed character set and a length range.

- The prefix is `sk-` or `sk-proj-`.
- The body is one or more bytes from the set `[A-Za-z0-9_-]`.
- The total length of the token, including the prefix, is between 32 and 256 bytes inclusive. Screen v1's maximum of 64 missed a 164-byte `sk-proj-` key (S63, S64).

A near miss is a token with the right prefix and characters but a length outside this range.

### 1.3 `url-userinfo`

A URL that carries a username and password in its userinfo.

- The scheme is one of `http://`, `https://`, `ftp://`, `ftps://`, `ssh://`, `git://` or `sftp://`.
- The userinfo is everything after `://` and before the next `@`.
- The first colon `:` in the userinfo separates a non-empty username from a non-empty password. A later colon is part of the password, so `user:pa:ss` is a hit.
- The password may contain any byte except `@`, `/` and ASCII whitespace.

A near miss is a URL-shaped string that lacks the colon, has an empty username or password, lacks `@`, or has no recognised scheme.

### 1.4 `bearer`

An authorisation bearer or basic value.

- The literal is one of `Authorization: Bearer `, `Authorization: Basic `, `Bearer ` or `Basic `.
- The value is a non-empty run of bytes from `[A-Za-z0-9+/=_-]`.
- The value is between 8 and 1024 bytes inclusive.

A near miss is a literal with a value that is too short, too long, or contains a byte outside the allowed set.

### 1.5 `jwt`

A JSON Web Token shape.

- The token is three parts separated by two `.` bytes.
- Each part is non-empty and contains only bytes from `[A-Za-z0-9_-]` (base64url, no padding).
- The first part starts with `eyJ`.
- The total length is at least 30 bytes.

A near miss is a dot-separated triple that has padding `=`, an invalid character, a first part that does not start with `eyJ`, the wrong number of parts, or a total length below 30.

### 1.6 `secret-assign`

A key, token, secret or password assignment.

- The name is one of the ASCII strings `key`, `token`, `secret` or `password`, in any case, wherever it stands: `DB_PASSWORD=` and `GITHUB_TOKEN=` are read at their `PASSWORD` and `TOKEN` (S59).
- A quote (`"` or `'`) may follow the name, closing a quoted name such as JSON's `"password": ...` (S57).
- Optional U+0020 bytes may appear before and after an `=` or `:` assignment byte.
- A quote may open the value. The value is then the hit alone, without its name, so the quotes around it stay balanced and a JSON part stays JSON (S58, S68). Otherwise the hit runs from the name to the value's end.
- The value is at least 8 bytes long.
- The value contains only bytes from `[A-Za-z0-9_!@#$%^&*+-/=.~]`, so a closing quote ends it.

A near miss is an assignment with the wrong name, a value that is too short, or a value that contains a byte outside the allowed set.

### 1.7 Scan order and overlaps

`scan` returns every hit, sorted by length (shortest first), then by start byte. Overlapping hits are not both returned: after a hit is chosen, any later hit that overlaps it is skipped. A hit that overlaps no chosen hit is returned wherever it lies, so separate secrets of different lengths are all found in one pass (S22). This lets an inner secret be reported before the outer secret that contains it, so redacting the inner may leave the outer for the next pass (section 3).

### 1.8 JSON strings

A tool's input or output is JSON, and a JSON string carries line ends as `\n` and quotes as `\"`, so a private-key block in a file edit's input is one line and no header line (S61), and an assignment inside an escaped object has no bare quote (S66). Each scan therefore also reads every JSON string's decoded value, in any part, since a text part may carry JSON too.

- A **JSON string** is a `"`, then bytes other than `"`, `\` and those below U+0020, or the escapes `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\uXXXX`, then a `"`. A `\uXXXX` decodes to its code point in UTF-8; a high surrogate must be followed by a `\uXXXX` low surrogate, and the pair decodes to one code point. A lone surrogate, a `\u` without four hex digits or any other escape ends the attempt (S74-S77).
- The search runs left to right. After a string it goes on past the closing `"`. A `"` that does not begin a string is passed over, and the search goes on from the byte that ended the attempt: the end of the input, a byte below U+0020 or a backslash that is not an escape (S69).
- Each string's decoded value is scanned on its own with the same classes and ranges, and its hits are resolved as section 1.7 says. Each is then mapped back: it starts at the first byte that encodes its first decoded byte and ends after the last byte that encodes its last, so an escape is never cut (S67).
- The mapped hits join the hits of the bytes as they stand, and section 1.7 resolves them all. Decoding is one level deep: a JSON string inside a decoded value is read as its bytes stand there, which is enough for an object inside a string (S66).

Redaction replaces the mapped bytes with `[redacted:<class>]`, which holds no `"` or `\`, so a JSON part stays JSON (S62).

### 1.9 Where a hit lies

A hit's bytes scan on their own as exactly that hit, with two exceptions. A hit mapped from a JSON string's value may hold escapes; its bytes, read as a JSON string's contents, scan so. A `secret-assign` hit on a quoted value is the value alone; it scans so after a name and `=`. The vector test checks every hit this way.

## 2. Placeholders, hashes and citations

### 2.1 Placeholder exclusions

A hit of any class is excluded when the bytes it would cover are one of the following placeholders:

- A shell-style variable: a `$` followed by one or more bytes from `[A-Za-z0-9_]`.
- An angle-bracket placeholder: a `<` followed by one or more printable ASCII bytes other than `>` or U+0020, followed by `>`.
- A dummy word from the fixed list `example`, `dummy`, `test`, `fake`, `sample`, `placeholder`, `redacted`.

The exclusion is applied to the value a hit would cover: the body of a `provider-key`, the password of a `url-userinfo`, and the value of a `bearer` or `secret-assign`. `secret=placeholder` is not a `secret-assign` hit because the value is a dummy word, and `password=$DATABASE_PASSWORD` is not one because the value is a shell variable.

Not every placeholder can stand in every class. `<` is not a byte of a `secret-assign` or `bearer` value, `$` is not a byte of a `bearer` value, and no placeholder is made of `provider-key` body bytes at 32 bytes or more. So an angle-bracket placeholder can stand only as a URL password, and a `provider-key` never meets one. Each placeholder case is long enough to hit without its exclusion, and the generator asserts so.

### 2.2 What the screen keeps

Per-class counts and the screen version are kept in the record's profile data. No fingerprint of a secret is kept anywhere else. The redacted bytes are what is sealed.

### 2.3 Hashes and citations kept

A 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256:<64 lowercase hex>` citation are not hits of any class. They are kept unchanged with zero leftovers (S18-S20).

## 3. Redaction, leftovers and canary

### 3.1 `redact`

`redact(b)` replaces each hit with the ASCII bytes `[redacted:<class>]`, where `<class>` is the class name, and repeats the scan on the new bytes until a pass finds no hit or until 3 passes have run. It returns:

- `bytes`: the bytes after the last pass.
- `counts`: the number of hits replaced per class, summed over all passes.
- `passes`: the number of passes run.
- `fixed`: true when the last pass found no hit, false otherwise.

Each pass replaces its hits in start order, into a buffer sized exactly so it is never reallocated, and clears its own working copy once the next pass's bytes are built. A nested secret may need a second pass because the inner hit is replaced first and the outer hit still matches in the next pass (section 1.7). A secret nested three deep takes all 3 passes; no fourth scan runs, so `fixed` is false even when nothing is left, and a fourth layer would stay in the bytes. S17 pins the three-deep case.

### 3.2 `leftovers`

`leftovers(b)` runs the same six classes on the redacted bytes, but with looser length ranges, and returns counts per class only. The looser ranges are:

- `provider-key`: total length 20 to 512.
- `bearer`: value length 4 to 2048.
- `jwt`: total length 20 to 2048.
- `secret-assign`: value length 4 to 2048.

`private-key` and `url-userinfo` use the same ranges as `scan`, and a JSON string's decoded value is read as section 1.8 says. Leftovers are expected to be zero on every fully redacted vector. A near miss that only the looser lengths catch is counted in S21.

### 3.3 Canary

A planted secret appears in no error, event or report produced by the crate. The canary test builds scan results, a redaction, a leftover scan, and formatted error output, and searches each for the planted bytes.

## 4. The crate's shape

The crate as F4.3 builds it (foundation 3.3). Every enum has `ALL` in the order below and a `name` as the vectors and tables write it.

```rust
pub const VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    PrivateKey,
    ProviderKey,
    UrlUserinfo,
    Bearer,
    Jwt,
    SecretAssign,
}

impl Class {
    pub const ALL: &[Class];
    pub fn name(&self) -> &'static str; // private-key, provider-key, ...
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    PrivateKey,
    ProviderKey,
    UrlUserinfo,
    Bearer,
    Jwt,
    SecretAssign,
    All,
}

impl Pattern {
    pub const ALL: &[Pattern];
    pub fn class(&self) -> Option<Class>;
    pub fn name(&self) -> &'static str;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub class: Class,
    pub start: usize,
    pub end: usize,
}

pub fn scan(b: &[u8]) -> Vec<Hit>;
pub fn scan_without(b: &[u8], p: Pattern) -> Vec<Hit>;
pub fn redact(b: &[u8]) -> Redacted;
pub fn leftovers(b: &[u8]) -> BTreeMap<Class, u32>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redacted {
    pub bytes: Vec<u8>,
    pub counts: BTreeMap<Class, u32>,
    pub passes: u32,
    pub fixed: bool,
}
```

## 5. Screen v2

The owner chose on 2026-12-14 (F4 milestone review, K10) a screen v2 at the minimum the review's lens set: the commonest forms of the six classes, which screen v1 left in sealed streams with no hit and no leftover, are now read. Against v1:

- A JSON string's decoded value is scanned too (section 1.8).
- Secret names match in any case, and inside a quoted name; a quoted value's hit is the value alone (section 1.6).
- A private-key header and footer may begin with blanks (section 1.1).
- A provider key may be up to 256 bytes, and a leftover up to 512 (sections 1.2 and 3.2).

The classes, their names, the placeholders and the redaction rules are v1's. `VERSION` is 2, and a capture records it in each record's profile data as `screen.version` "2" ([capture.md](capture.md), section 3). A record written under v1 keeps its "1": the screen runs once, before sealing, and is never run again over what a log holds. Fixtures in other crates' tests that stand for such a record keep "1".

## Cases

| Case | Input | Expected |
|---|---|---|
| S1 | A PEM private-key block with header and footer | One `private-key` hit, redacted to `[redacted:private-key]` |
| S2 | A PEM header with a mismatched footer | No hit; the footer mismatch refuses it |
| S3 | A provider key `sk-...` of length 48 | One `provider-key` hit |
| S4 | A provider key of length 20 | No hit from `scan`; caught by `leftovers` |
| S5 | A URL `https://user:password@host` | One `url-userinfo` hit |
| S6 | A URL `https://user@host` with no password | No hit |
| S7 | `Authorization: Bearer <token>` | One `bearer` hit |
| S8 | `Authorization: Bearer x` (value too short) | No hit |
| S9 | A JWT `eyJ...` | One `jwt` hit |
| S10 | A dot-separated triple whose first part does not start `eyJ` | No hit |
| S11 | `password=SecretValue123` | One `secret-assign` hit |
| S12 | `password=short` (value too short) | No hit |
| S13 | `password=$DATABASE_PASSWORD` | No hit; the shell variable is excluded |
| S14 | A URL whose password is `<password>` | No hit; the angle-bracket placeholder is excluded |
| S15 | `secret=placeholder` | No hit; the dummy word is excluded |
| S16 | A private-key block containing a JWT | One `jwt` hit; the outer `private-key` block is redacted on the second pass, so `redact` is fixed in 2 passes |
| S17 | A private-key block containing a URL whose password holds a JWT | Redacted in 3 passes, the `jwt`, then the `url-userinfo`, then the `private-key`, to `[redacted:private-key]` alone; `fixed` is false, since the third pass found a hit |
| S18 | A 40-hex commit hash | No hit, zero leftovers |
| S19 | A 64-hex SHA-256 | No hit, zero leftovers |
| S20 | `record://sha256:<64 hex>` | No hit, zero leftovers |
| S21 | A `secret-assign` value of length 5 | No `scan` hit; `leftovers` reports one `secret-assign` |
| S22 | Four separate `secret-assign` hits, longest first | Four hits from one scan (section 1.7) |
| S23 | S22's input through `redact` | Fixed in 1 pass |
| S24 | An `ENCRYPTED PRIVATE KEY` block | One `private-key` hit |
| S25 | A block whose footer is followed by blank lines | One hit, through the blank lines |
| S26 | A header with no footer | One hit to the end of the input |
| S27 | A provider key after other text | One `provider-key` hit |
| S28 | A 9-byte provider-key shape after 20 bytes of text | No hit |
| S29 | A URL with an empty username | No hit |
| S30 | A URL with an empty password | No hit |
| S31 | A URL with `/` before the colon | No hit |
| S32 | A URL with a space in the password | No hit |
| S33 | A URL with no `@` | No hit |
| S34 | Two URLs after other text | Two hits |
| S35 | A URL password `$X`, the shortest shell variable | No hit |
| S36 | A URL password `$` | One hit; a lone `$` is not a placeholder |
| S37 | A URL password `<>` | One hit; `<>` is not a placeholder |
| S38 | A URL password `<a>`, the shortest angle placeholder | No hit |
| S39 | A URL password `<a>b>` | One hit; a `>` inside is not allowed |
| S40 | A URL password `<a`, U+001F, `b>` | One hit; a control byte is not allowed |
| S41 | A URL password `<a`, U+007F, `b>` | One hit; DEL is not allowed |
| S42 | `Authorization: Bearer placeholder` | No hit; the dummy word is excluded |
| S43 | A JWT shape with an empty second part | No hit |
| S44 | A JWT shape with an empty third part | No hit |
| S45 | A JWT shape that ends in its first part | No hit |
| S46 | A JWT shape that ends in its second part | No hit |
| S47 | A JWT shape of 8 bytes after 30 bytes of text | No hit |
| S48 | A JWT longer than 2048 bytes | One `jwt` hit; `scan` sets no maximum |
| S49 | A `secret-assign` value longer than 2048 bytes | One `secret-assign` hit; `scan` sets no maximum |
| S50 | Three assignments with spaces around `=` and `:` | Three hits |
| S51 | Secret names with no `=` or `:` after them, and an assignment with no value at the end of the input | No hit |
| S52 | A URL password with a second colon | One hit (section 1.3) |
| S53 | A URL password `<abcd` with no closing `>` | One hit; not a placeholder |
| S54 | A URL whose username holds a space | One hit; only the password's bytes are restricted |
| S55 | A header, then a certificate's `-----END CERTIFICATE-----` and no footer line | One hit to the end of the input; the certificate's line is not a footer |
| S56 | A header with no footer of its kind, then a whole block of another kind | One hit, the second block; the first header is refused |
| S57 | `{"password": "<16 bytes>"}` | One `secret-assign` hit, the value alone |
| S58 | S57's input through `redact` | `{"password": "[redacted:secret-assign]"}`, fixed in 1 pass |
| S59 | `DB_PASSWORD=`, `GITHUB_TOKEN=` and `Secret:` assignments on three lines | Three `secret-assign` hits, each from its name |
| S60 | A private-key block indented by four spaces inside YAML | One `private-key` hit from `-----BEGIN` to the footer's line end; the blanks before it and the YAML after it stay |
| S61 | A file edit's JSON input whose string holds a private-key block with `\n` escapes | One `private-key` hit from `-----BEGIN` to the last `\n` escape |
| S62 | S61's input through `redact` | JSON whose `new_string` is `[redacted:private-key]`, fixed in 1 pass |
| S63 | A 164-byte `sk-proj-` key | One `provider-key` hit |
| S64 | A 256-byte `sk-proj-` key | One `provider-key` hit |
| S65 | A 257-byte `sk-proj-` key | No `scan` hit; `leftovers` reports one `provider-key` |
| S66 | A JSON string holding an escaped object with a quoted `password` | One `secret-assign` hit, the value inside its escaped quotes |
| S67 | A JSON string `password\u003d<14 bytes>` | One `secret-assign` hit covering the `\u003d` escape |
| S68 | `api_key = '<16 bytes>'` | One `secret-assign` hit, the value alone |
| S69 | A JSON string with `\q` before a private-key header | No hit and no leftover; the string is not decoded |
| S70 | A JSON string whose name is spelled with a `\u0070` escape and whose value holds `\/`, then `\b` | One `secret-assign` hit through `\/` to before `\b` |
| S71 | Names spelled with `\u006B`, `\u006b`, `\u006F` and `\u006e`, values ended by `\f` and `\t` | Four hits; hex digits read in either case |
| S72 | Values ended by `\r`, `\"`, `\\` and `\n` | Four hits, each ending before its escape |
| S73 | A private-key header with no footer in a JSON string that ends in a surrogate pair | One hit to the pair's last byte |
| S74 | S73 with a high surrogate alone | No hit and no leftover; the string is not decoded |
| S75 | S73 with a low surrogate alone | No hit and no leftover |
| S76 | S73 with a high surrogate followed by `\n` and four hex digits | No hit and no leftover |
| S77 | S73 with `\u00g0` | No hit and no leftover |
| S78 | A string, then text holding a `\n` escape and a private-key header, then a lone `"` | No hit and no leftover; the search goes on past a string's closing quote, so the text between is no string |

## Claims

| Claim | Recomputed | Verdict |
|---|---|---|
| The six classes match only the shapes in section 1 | each hit case returns one hit of the expected class and each near miss returns none | Confirmed |
| Placeholders are not hits | S13-S15, S35, S38 and S42 return no hit, and each would hit with a non-placeholder value of the same length | Confirmed |
| A 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256` citation are kept | S18-S20 return no hit and zero leftovers | Confirmed |
| Redaction reaches a fixed point in at most 3 passes | S16 is fixed in 2 passes; S17 is not fixed after 3 | Confirmed |
| Screen v2 reads the forms the review found silent: a quoted JSON name, a name in upper case, an indented block, an escaped block in a JSON string and a 164-byte key | S57, S59, S60, S61 and S63 each hit, and S58 and S62 stay JSON; each fails against screen v1's crate | Confirmed |
| No fingerprint of a secret is kept | every redacted output replaces hits with `[redacted:<class>]`; the canary test finds the planted secret in no output | Confirmed |

## Conformance

- **Envelope.** The file follows the envelope in [README.md](README.md).
- **Decimal members.** `start`, `end`, `count`, `passes`, and the per-class counts are JSON strings. Lengths in inputs are strings when the envelope's rules require it.
- **Byte offsets.** `start` and `end` are byte offsets into the decoded `utf8_hex` input.
- **Carried as hex.** Every secret-shaped input is a `utf8_hex` carrier. Hashes and citations are also carried as hex when they appear beside secret-shaped text.

## Ablation

Every class is a rule-like part removed through `scan_without`.

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| `private-key` | `Pattern::ALL` | `scan_without` | S1 |
| `provider-key` | `Pattern::ALL` | `scan_without` | S3 |
| `url-userinfo` | `Pattern::ALL` | `scan_without` | S5 |
| `bearer` | `Pattern::ALL` | `scan_without` | S7 |
| `jwt` | `Pattern::ALL` | `scan_without` | S9 |
| `secret-assign` | `Pattern::ALL` | `scan_without` | S11 |

## Mutants

### Hand list

Changes that `Pattern::without` cannot make, each with the test that must fail.

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-screen/src/lib.rs` | private-key footer check | allow any footer line | `vectors::s2_private_key_mismatch_is_no_hit` |
| `crates/pneuma-screen/src/lib.rs` | provider-key minimum length | 16 | `vectors::s4_provider_key_short_is_no_hit` |
| `crates/pneuma-screen/src/lib.rs` | url-userinfo password forbidden bytes | allow space | `boundaries::url_userinfo_rejects_space_in_password` |
| `crates/pneuma-screen/src/lib.rs` | bearer token character set | allow any printable | `boundaries::bearer_rejects_invalid_value_char` |
| `crates/pneuma-screen/src/lib.rs` | jwt first part prefix | `ey` instead of `eyJ` | `boundaries::jwt_rejects_non_eyj_prefix` |
| `crates/pneuma-screen/src/lib.rs` | secret-assign value minimum length | 4 | `vectors::s12_secret_assign_short_is_no_hit` |
| `crates/pneuma-screen/src/lib.rs` | provider-key maximum length | 64 | `vectors::s63_provider_key_164` |
| `crates/pneuma-screen/src/lib.rs` | secret-assign names in any case | lower case only | `vectors::s59_names_in_any_case` |
| `crates/pneuma-screen/src/lib.rs` | the quote after a secret name | never read | `vectors::s57_quoted_key_in_json` |
| `crates/pneuma-screen/src/lib.rs` | a quoted value's hit is the value alone | from the name | `vectors::s57_quoted_key_in_json` |
| `crates/pneuma-screen/src/lib.rs` | blanks before a private-key header | none read | `vectors::s60_indented_private_key` |
| `crates/pneuma-screen/src/lib.rs` | JSON strings decoded | none found | `vectors::s61_escaped_private_key_in_json` |

### cargo-mutants

`cargo mutants -p pneuma-screen` with `.cargo/mutants.toml`, on 2026-12-13:

- **With no screen exclusions**, after the fixes of section 1 and the vectors S22 to S54: 331 mutants, 257 caught, 14 unviable, 13 missed and 47 timeouts. Before those fixes the same run missed 58: placeholder vectors whose values were too short to hit in any case, untested URL and assignment edges, and dead code.
- **Missed, then removed.** Six arithmetic mutants in the placeholder checks and the URL password slice shifted only over bytes that cannot change the result; those checks are now slice patterns with no arithmetic. Two were test gaps, now S51 and S53.
- **Excluded, each with its reason.** Five outer-loop `<` to `<=` mutants are equivalent: at the end the slice is empty and matches nothing. The 47 timeouts are endless loops. The patterns also match 30 inner-loop mutants that the tests catch, as the exclusions say.
- **With the exclusions:** 224 mutants, 210 caught, 14 unviable, none missed and no timeouts.
- **Screen v2**, `cargo mutants --in-diff` over the decisions' diff on 2026-12-14: the JSON decoder's first run missed 27, test gaps in its escapes, hex digits and surrogates, now S70 to S78 and the crate's unit tests `hex_digits_read_in_either_case` and `a_surrogate_pair_decodes_to_its_code_point`. A low surrogate's own arm was equivalent, since `char::from_u32` refuses it, and is gone. Seven timeouts were endless loops: an escape of length 0 and a cursor that never moves on, now excluded with their reason. Run again over `hex_digit`, `unit_at` and `escape_at`: 56 mutants, all caught; over `json_strings`, none missed.

## How this was checked

- `python3.13 tools/make_screen_vectors.py --check` asserts the grammar and writes the cases.
- `python3.13 tools/check_vectors.py` runs every generator in the manifest.
- `cargo test --locked -p pneuma-screen` runs the vector, property and canary tests.
- `cargo mutants -p pneuma-screen` checks for unexplained mutants.

## Readings

1. **Secret-screen scope** (question 14). Design 6 says the screen runs on every stream a capture seals. Reading: the six classes of section 1, placeholder exclusions, per-class counts kept, leftovers counted with a `screen-leftovers` token, no fingerprint of a secret. No class for long hex runs, emails, IPs, phone numbers or decentralised ids, so commit hashes, content hashes and `record://sha256` citations are kept. Personal-data classes come later as a new screen version. Default taken on 2026-12-12 at F4.3 under the approval of recommended defaults on 2026-12-05. The owner chose on 2026-12-14 (F4 milestone review, K10), under question 14, screen v2 at the lens's minimum (section 5): the six classes are kept, and their commonest forms are read. Design 11 accepts misses of unfamiliar formats; these were the classes' own.

## Done when

- `python3.13 tools/make_screen_vectors.py --check` passes, every case id above has a vector case, and the "Ablation" table matches the reference.
- `cargo test --locked -p pneuma-screen` passes, including the properties and the canary.
- `cargo mutants -p pneuma-screen` finds no unexplained mutants.
- Question 14's default is recorded in `docs/decisions.md`.
