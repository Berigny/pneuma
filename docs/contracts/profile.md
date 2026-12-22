# Profile: contract

This contract fixes the `pneuma/0` profile of foundation section 3.3 (`pneuma-profile`): how every record is written as one CER evidence/0 object, its 25 kinds and their field tables, the profile data and its types, empty values, the run stamp, the id, the deterministic `at` of events and the random salt of captures, the profile check that runs after CER's own, periods and days, lanes, the idempotency key with its delivery part, the file format ids, and what the fact log adds. It implements design sections 3 ("What a record carries": codes are never stored), 5 ("Change over time": periods), 6 ("Writing": one batch per capture, the salt, the secret screen's counts), 9 ("How a decision is recorded and replayed") and 12 (`pneuma/0` is hashed into every id). Foundation step F2.1 writes it, with the schemas, the Python reference and six vector files; F2.2 builds the crate against them; F2.3 runs every vector through CER's JavaScript reference and checks the crate's ids and event times against it (section 12). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3, 5, 6, 9 and 12; foundation sections 1.2 (integers), 2.2 (vectors), 2.3 (cross-checks against the evidence store), 2.4 (the fact log, time and purity), 2.5 (removal), 3.3 (`pneuma-profile`, and `pneuma-screen`'s six classes), 4.5 (the `node` job), 5.1 (the profile negative cases), 7.1 (F2.1, F2.2, F2.3) and 12 (question 2, and question 26 for a seam); `docs/decisions.md`, 2026-12-05 (D1 to D4), "Defaults taken" of 2026-12-06 (questions 3 and 5) and of 2026-12-07 (question 2). The evidence store, copied from CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` (Epic 43), whose paths here are CER's: `crates/evidence-core/src/object.rs` (the object, `compute_id`, `check`), `json.rs` (strict JSON), `time.rs` (`parse`, the civil-date functions), `crates/evidence-log/src/clock.rs` (`truncate_millis`, `service_at`, `format_millis`), `lane.rs` (`lane_of`), and `tools/reference/evidence.mjs` (`objectId` :154, `seal` :159, `canonicalize`, `digest`, `sha256`, `parseStrict`) and `log.mjs` (`checkObject`, `parseTimestamp`, `serviceAt` :185, `formatMillis` :190, `laneOf`), the same in JavaScript, now `crates/pneuma-evidence/`, `crates/pneuma-log/` and `evidence/tools/reference/` in this repository. Ayva's tests and the shapes of archived ledgers are sources of the four negative cases only (foundation 5.1); no DSS or Ayva code is copied.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_profile_vectors.py` | The generator. Before it writes anything it asserts every number in "Claims"; that each kind's example is accepted, seals to its bytes and id, has its own lane and holds only non-empty printable strings; every refused case's full problem list, that the list is sorted, that leaving out any one rule, whose condition then never runs, drops only that rule's reports, that every two rules one object can break together are broken together in some case, and that each rule is the only code of some case; the four negative cases; that `"10"` stays a string; that a change to any one field changes the id; that an event derived twice is one object and a capture delivered twice is two; every deterministic `at`; and the idempotency key's layout and its equalities (section 9). `--check` fails if the committed vectors differ from a fresh run, a case id below has no vector case, or this contract's account of the schemas and the reference differs from them: the Kind table and the fields table of section 2.1 and the sentences under it (each kind's fields in order, the values and object fields a note lists, which fields are lists of at most one or sets and a set's bounds, the string type a note names, and that each enum, list or object field is described as one, by its note or by a sentence under the table that says it is one of some values, a set of them or an object of some fields and is true of every kind with that field), the stamp's fields in section 3.4, the subject keys of section 2.2 and the actor ids of section 2.3, each tried against the reference's form, and the order of the Rule table's codes in section 5.1. A list's largest size (reading 12) and the type forms of section 3.2 are not compared. Until E43-T02, `--cer DIR` also built CER's `evidence` command and ran CER's JavaScript reference against a checkout of CER; those checks now run in `pneuma-profile`'s tests and `tests/js/profile.mjs` (reading 40). |
| `schemas/pneuma/<kind>@1.json` | One file per kind: its subject types, actor kinds, content form, `at`, `prev`, and the field tables of its profile data and inline content (section 2). Each record's `schema.hash` is the SHA-256 of its kind's file bytes. |
| `tools/ref/profile.py` | The reference: the kinds read from the schema files, `to_object` and `seal`, `check` with its `without` seam, CER's time functions, `deterministic_at`, `period_of`, `day_of`, `lane_of`, and the idempotency key. Standard library only. |
| `spikes/vectors/profile/objects.json` | O1-O10: a record per kind and the variants below; the sealed object's canonical text, its id and its lane. O10 is the kinds and names table. |
| `spikes/vectors/profile/bad.json` | B1-B26: an object CER accepts, as JSON text, and every profile problem it has, as code and JSON pointer. |
| `spikes/vectors/profile/at.json` | A1-A11: a read time and prev times; the deterministic `at`. |
| `spikes/vectors/profile/periods.json` | D1-D14: a time; its seconds, nanoseconds, period and day. |
| `spikes/vectors/profile/lanes.json` | L1-L4: an `op`, a `schema.ref` and the ext keys; the lane. |
| `spikes/vectors/profile/idem.json` | K1-K15: the parts of an idempotency key; its message bytes as hex and the key, or the error. |
| `crates/pneuma-profile/` | The crate (F2.2): `Kind::ALL` with the 25 schema files compiled in, `Record` and its parts, `to_object`, `seal`, `check_profile` and `check_profile_without`, `deterministic_at`, `period_of`, `day_of`, `idem_key`, `RunStamp`, `LogItem`, the `FactLog` trait and `MemFactLog`. `tests/vectors.rs` holds T1-T16 against every vector, `tests/props.rs` the properties of T5, T7 and T11, and `tests/api.rs` each kind's table against its file, the run stamp, the error codes and T17. `tests/node.rs` (F2.3) holds T18-T20. |
| `tests/js/profile.mjs` | The Node cross-check (F2.3, section 12): every file under `spikes/vectors/profile/` through CER's JavaScript reference, kept under `evidence/` and checked against `evidence/SHA256SUMS`; with `--rust OUT`, the crate's ids and `at` values too; with `--vectors DIR`, the six files in `DIR` instead, and with `--reference DIR`, a copy of the reference in `DIR`, which tests plant faults in. |
| `.github/workflows/ci.yml`, job `node` | Runs `tests/js/profile.mjs` on the kept reference (section 12). |

Every code, seq, period, count, generation and record id in these files is a JSON string. A rule set's inline value in O1-rules and O7 is the reason contract's normalised value, which holds small integers and booleans of its own.

## 1. The object

### 1.1 Shape

Every record is one evidence/0 object (CER `object.rs`), with:

- `v` `evidence/0`; `op` `assert`, always (CER reserves `create`, `update` and `delete` for observations of outside systems);
- `schema.ref` `pneuma/<kind>@1` and `schema.hash` the SHA-256 of `schemas/pneuma/<kind>@1.json`, as `sha256:<64 hex>`;
- `subject.system` `pneuma`; `subject.type` one of the kind's subject types and `subject.key` in that type's form (section 2.2);
- `actor` one of the kind's actor kinds, with the id form of section 2.3;
- `at` in `format_millis`'s form, `YYYY-MM-DDTHH:MM:SS.mmmZ`, exactly three fraction digits, a real UTC instant;
- `prev` empty, except for the kinds whose `prev` is `replaces`, where it lists the ids it replaces in the same subject and lane, in ascending byte order. `prev` never holds a citation;
- `content` as section 1.2 says;
- `ext` with exactly one key, `pneuma/0`, whose value is the record's profile data. Never `capture/0`, which would move the record into CER's `record` lane, and never the subject system `evidence-store`.

The id is CER's `compute_id`: the SHA-256 of the RFC 8785 canonical bytes of the object without `id`. Everything else, `ext` included, is inside it (design 12).

### 1.2 Content

- **Blob kinds** (`prompt`, `turn`, `note`, `decision`, `supersession`): `content` is `{media_type: "application/octet-stream", hash}`, no `inline` and no `uri`. The hash is the SHA-256 of the sealed blob's plaintext, which starts with a random salt (`pneuma-vault`), so a guess at the text cannot be confirmed from the log, even after erasure. Their fields are in the profile data.
- **Data kinds** (every other kind but `rules`): `content` is `{media_type: "application/json", hash, inline}`, where `inline` holds the kind's facts, codes, ids and counts only, and `hash` is CER's digest of it, which CER checks itself. They verify offline without a blob.
- **The rule-set kind** (`rules`): `inline` is the rule set's normalised value (reason contract, section 6), so its hash is the rule set's hash and an export replays rule runs without the binary.

### 1.3 Tests

- **T1.** Every O case's record seals to its `canonical` text and `id`, and CER's `compute_id` of that text is the id (`objects.json`).
- **T2.** Every O case's object passes CER's `object::check` and the profile check with no problem.

## 2. Kinds

### 2.1 The 25 kinds

One `schema.ref` and one lane per kind, `@1` throughout (question 2's default). Content: `blob`, `inline` or `rule-set` (section 1.2). `at`: `clock` is the writer's clock; `derived` is the deterministic `at` of section 6. `prev`: `none`, or `replaces` within the subject and lane.

| Kind | Subject | Actors | Content | `at` | `prev` |
|---|---|---|---|---|---|
| `setting` | `scope` | `service` | `inline` | `clock` | `replaces` |
| `prompt` | `self` | `service` | `blob` | `clock` | `none` |
| `turn` | `self` | `human`, `service` | `blob` | `clock` | `none` |
| `next-prompt` | `record` | `service` | `inline` | `clock` | `none` |
| `witness` | `record` | `service` | `inline` | `derived` | `none` |
| `check` | `record` | `service` | `inline` | `derived` | `none` |
| `use` | `session` | `service` | `inline` | `clock` | `none` |
| `act` | `record` | `human` | `inline` | `clock` | `none` |
| `place-claim` | `record` | `agent`, `human`, `service` | `inline` | `clock` | `none` |
| `retraction` | `record` | `human` | `inline` | `clock` | `none` |
| `note` | `self` | `agent` | `blob` | `clock` | `none` |
| `decision` | `self` | `agent` | `blob` | `clock` | `none` |
| `supersession` | `self` | `agent` | `blob` | `clock` | `none` |
| `contradiction` | `record` | `agent` | `inline` | `clock` | `none` |
| `grade` | `record` | `service` | `inline` | `derived` | `replaces` |
| `link` | `pair` | `service` | `inline` | `derived` | `replaces` |
| `fold` | `record` | `service` | `inline` | `derived` | `replaces` |
| `taint` | `session` | `service` | `inline` | `clock` | `none` |
| `rules` | `set` | `service` | `rule-set` | `derived` | `none` |
| `idle-run` | `run` | `service` | `inline` | `derived` | `replaces` |
| `erasure` | `record` | `human` | `inline` | `clock` | `none` |
| `error` | `pair`, `record`, `run`, `self`, `session` | `service` | `inline` | `derived` | `none` |
| `session` | `session` | `service` | `inline` | `clock` | `none` |
| `erasure-reapplied` | `record` | `service` | `inline` | `clock` | `none` |
| `not-captured` | `session` | `service` | `inline` | `clock` | `none` |

The fields of each kind, as its schema file declares them (types in section 3.2). `data` is `ext["pneuma/0"]`; `inline` is `content.inline`; "stamp" is the run stamp of section 3.4.

| Kinds | `data` | `inline` |
|---|---|---|
| `prompt` | `client`, `scope`, `session`, `turn`, `origin` (`automated`, `person`), `labels`, `screen`, `flags` | none |
| `turn` | `client`, `scope`, `session`, `turn`, `path` (`card`, `display-hook`, `hook-stop`, `import`, `paste`, `transcript`), `prompt` (at most one record), `previous` (at most one record), `labels`, `screen`, `flags` | none |
| `note`, `decision` | `client`, `scope`, `screen` | none |
| `supersession` | `client`, `scope`, `screen`, `target` (a record) | none |
| `setting` | empty | `client`, `applies-to` (`chat`, `project`), `capture` (`off`, `on`), `session` (at most one key) |
| `next-prompt` | empty | `prompt` (a record) |
| `use` | empty | `client`, `call` (`brief`, `get`, `recall`), `hits` and `inferred` (sets of records) |
| `act` | empty | `act` (`attach`, `copy`, `restore`, `reuse`, `taint-cleared`, `withdraw`), `with` (a set of records) |
| `place-claim` | empty | `address` (at most one address), `also` (a set of addresses) |
| `retraction` | empty | empty |
| `contradiction` | empty | `note` (a record) |
| `session` | empty | `client`, `how` (`continued`, `forked`, `not-given`, `resumed`), `parent` (at most one key), `why-not` (at most one of `loop`, `never-captured`), `gaps` (`hidden`, `visible`) |
| `not-captured` | empty | `client`, `cause` (`app-not-running`, `capture-off`, `hook-lost`, `unknown`), `after` (at most one key), `before` (a key) |
| `taint` | empty | `source` (`file-edit`, `file-read`, `flag`, `outside-tool`, `received`, `shell`, `web-fetch`, `web-search`), `record` (at most one record) |
| `erasure` | empty | `generation`, `remains` (a set of `attestations`, `checkpoints`, `copies`, `entry`, `events`, `exports`, `idem-key`, `object`), `removed` (a set of `blob`, `data-key`, `idem-rows`, `index-rows`, `similarity`), `copies` (a set of records), `kept` (at most one keyed hash) |
| `erasure-reapplied` | empty | `seq`, `size` |
| `witness` | stamp | `copy` (a record) |
| `check` | stamp | `check` (`display-differs`, `id-match`, `not-verified`, `quote-match`, `verified`), `record` (at most one record) |
| `grade` | stamp | `event` (`demoted`, `expired`, `fade-tick`, `faded`, `marked-disputed`, `promoted`, `restored`, `rolled-off`, `written`), `counts` (`adaptation`, `constraint`, `intact`, `linked`, each a decimal), `product` (a fraction), `counted` and `capped` (`collapsed`, `durable`, `established`, `thin`), `grade` (those and `disputed`), `ticks` |
| `link` | stamp | `state` (`confirmed`, `proposed`, `retired`), `because` (a set of one to five of `joint-use`, `moved`, `shared-kind`, `shared-use`, `verified-quote`) |
| `fold` | stamp | `versions` (a set of two or more records), `carried` (a record) |
| `idle-run` | stamp | `event` (`finished`, `started`, `stopped`), `reason` (at most one of `steps`, `writes`), `written`, `left` |
| `error` | stamp | `error` (`batch`, `fixed-conflict`, `invariant`, `limit`), `names` (a set of names), `stage` (at most one decimal) |
| `rules` | `read`, `period`, `set` (a rule-set id), `hash`, `engine` (`pneuma-reason/0`) | the normalised rule set |

`client` is one of `claude-code`, `codex-cli`, `cursor`, `desktop` and `other`. `scope`, `session` and `turn` are pneuma's own random keys, never a client's ids. `labels` is a set of `actor`, `client`, `model`, `prompt-origin` and `turn-id`: the hook's unauthenticated claims the record carries. `screen` is `{version, redacted, leftovers}`, where `redacted` and `leftovers` hold one decimal count for each of the secret screen's six classes (`bearer`, `jwt`, `private-key`, `provider-key`, `secret-assign`, `url-userinfo`). `flags` is a set of `late`.

### 2.2 Subjects

| Subject type | Key | Used for |
|---|---|---|
| `self` | 32 lowercase hex, random | a capture, a note, a decision, a supersession: a random 128-bit id, never a client's session id |
| `session`, `scope`, `run` | 32 lowercase hex | pneuma's own random keys; a run's key is derived by F10.1 |
| `record` | a record id, `sha256:<64 hex>` | an event about a record |
| `pair` | two record ids joined by `,`, the lower by bytes first | a link |
| `set` | a rule-set id, `pneuma-rules-<name>/<n>` | a rule-set record |

### 2.3 Actors

- `service`: exactly `service:pneuma-ingester`, for captures and runs.
- `human`: `human:<32 hex>`, a random id for the person's acts.
- `agent`: `agent:<32 hex>`, with `on_behalf_of` `human:<32 hex>` always. Only an agent has `on_behalf_of`.

### 2.4 Tests

- **T3.** `Kind::ALL` has 25 kinds in this order, and each `schema_ref` and lane is the one O10 gives.
- **T4.** Each kind's schema file hashes to the `schema_hash` O10 gives, and `pneuma-profile`'s tests check it with the evidence store's file hash.

## 3. Profile data

### 3.1 The rules

- Printable ASCII only: every string has one of the types below, and none takes another character.
- Every field a table declares is required, and no other field is allowed. Nothing is optional: an absent value is an empty list, a value that may be missing is a list of at most one, and a retraction's `inline` is `{}`.
- **Empty is a value.** Zero is `"0"`, nothing is `[]`, and an empty reply is a record whose blob is empty. The empty string is never a value: `""` is refused wherever it stands.
- Every number is a decimal string, `0|[1-9][0-9]*`, at most 2^53 - 1: no sign, no leading zero, no fraction, no exponent, no space. A JSON number or boolean where a string belongs is refused, and so is a field whose JSON type is not its table's. A small value such as `"10"` is a string like any other.
- No free text and no term ids, ever. No record code is stored: codes are derived (design 3), and exports carry them by name.

### 3.2 Types

| Type | Form |
|---|---|
| `decimal` | `0\|[1-9][0-9]*`, at most 9,007,199,254,740,991 |
| `record`, `hash` | `sha256:` and 64 lowercase hex |
| `key` | 32 lowercase hex |
| `keyed` | 64 lowercase hex |
| `address` | `b<0-26>` and up to two `-s<1-26>`, as the reason contract spells it |
| `set-id` | `pneuma-rules-<name>/<n>` |
| `name` | `[a-z][a-z0-9]*([_-][a-z0-9]+)*`, at most 64 characters |
| `model-id` | `<name>/<n>`, the similarity model's name (lowercase letters, digits and hyphens) and version |
| `fraction` | `<n>/<d>` in lowest terms, `d` at least 1, both decimals; zero is `0/1` |
| `atom-item` | 1 to 128 printable characters other than space, `"` and `\` |
| enum | one of the listed names |
| list | `{list, min, max}`, with `set` for a set: strictly ascending, by the bytes of a string item and by the canonical bytes of an object item, so no item repeats |
| object | `{object: {field: type}}` |

### 3.3 Schema files

Each `schemas/pneuma/<kind>@1.json` is JSON in the vector files' layout (two-space indent, a final newline), with the members `schema`, `profile`, `kind`, `about`, `subject`, `actors`, `content`, `at`, `prev`, `ext` and `inline`, in that order. Since its bytes are hashed into every id of its kind, they must be exactly as committed: `.gitattributes` gives `schemas/**` the attribute `-text`, so git never converts their line endings, whatever `core.autocrlf` says, and both the reference and the crate refuse a file that holds a carriage return or is not byte for byte its value's layout. `ext` is the table of the profile data and `inline` the table of the inline content, or `null` for a blob kind and for `rules`. Both the reference and the crate read the tables from these files, so no table is written twice.

### 3.4 The run stamp

Every event a run writes (the kinds whose `at` is `derived`, but `rules`) carries the run stamp as its profile data (design 9, "How a decision is recorded and replayed"):

- `read`: the seq the run read the log at;
- `period`: the period of that seq's `received_at` (section 7);
- `rules`: the rule sets in force, a set of `{set, hash}`;
- `engine`: `["pneuma-reason/0"]`, or `[]` when no rule set ran;
- `conclusions`: a set of `{set, atom, rules, overturns}`: the held atom (its predicate, then its arguments), the ids of the rules that gave it and of the overturn conditions that applied;
- `model`: the similarity model's id when the run read an inferred fact, else `[]`.

A `rules` record carries `read`, `period`, `set`, `hash` and `engine` instead.

### 3.5 Tests

- **T5.** O2's zero grade, empty use and empty stamp, and O5's `"10"`, round-trip as strings; no profile value is read as a number.
- **T6.** O3's full stamp seals to its bytes; O1-rules and O7 carry the decay set's hash as `content.hash` and `ext.hash`.

## 4. Sealing and ids

### 4.1 The rules

- `to_object` builds the object of section 1 from a record: its kind, subject, actor, `at`, `prev`, content and profile data. `seal` adds the id and returns the canonical bytes.
- **Events are deterministic.** An event derived from (subject, rule-set hashes, read seq) has the `at` of section 6 and no salt, so a re-run writes identical bytes, and CER answers a second append with `duplicate: true` (O9). Age events are keyed by (record, period, the hash of the rule set holding the windows).
- **Captures are not.** A capture's blob starts with a random salt and its subject key is random, so a second delivery of the same turn is a new object, and CER's `duplicate` never applies to it (O8). The salt is never derived from a persistent key, since that would let a guess be confirmed after erasure. The idempotency key of section 9 is how a re-delivery is found.

### 4.2 Tests

- **T7.** Each O6 case changes one field of O6-base and has its own id; property: any one field change changes the id.
- **T8.** O8-first and O8-second have different ids; O9-first and O9-second are byte for byte the same; O9-later-read differs.

## 5. The profile check

### 5.1 The rules

`check_profile` runs on an object CER's `object::check` has accepted, and reports every problem, never only the first, as (code, JSON pointer). The pointer escapes `~` as `~0` and `/` as `~1`, so the profile data is at `/ext/pneuma~10`. Problems sort by the code's place in `ProfileRule::ALL`, then by the pointer's bytes. Each condition reads only the object, never another rule's verdict, and where two would meet on one value the table gives it to one of them: `""` is `empty-value` alone, a decimal not in its form `bad-decimal` alone, and `prev` out of order is `list-order` whatever the kind's `prev` form, beside `prev-not-allowed` when the kind's is `none`. `check_profile_without(v, rule)` never runs that rule's condition, as the walk checker's seam does (foundation 2.5), and so gives exactly the problems of `check_profile(v)` less that rule's; the generator and T10 check that for every rule and case. Some case breaks each two rules that one object can break together, which the generator checks: every pair but `unknown-kind` beside a rule that needs a kind, and `list-size` beside `rules-mismatch`, since the rule-set kind's data holds no list. So a condition that came to wait on another rule's verdict would drop a report some case holds, and fail T9 and T10.

`unknown-kind` ends the check after the rules that do not need a kind (`not-assert`, `subject-system`, `at-form`, `ext-keys`), and so does an unknown kind with `unknown-kind` left out, since no table is left to check against. A field is checked against its type only when it is present, a list's items only when it is a list, and a subject key only under a subject type the profile knows. These are conditions on the object, not on another rule's verdict.

| Rule | Code | Condition | Where |
|---|---|---|---|
| 1 | `not-assert` | `op` is not `assert` | `/op` |
| 2 | `unknown-kind` | `schema.ref` is not `pneuma/<kind>@1` for one of the 25 kinds | `/schema/ref` |
| 3 | `schema-hash` | `schema.hash` is not the hash of the kind's schema file | `/schema/hash` |
| 4 | `subject-system` | `subject.system` is not `pneuma` | `/subject/system` |
| 5 | `subject-type` | `subject.type` is not one of the kind's | `/subject/type` |
| 6 | `subject-key` | the key is not in its subject type's form (for a known type) | `/subject/key` |
| 7 | `actor-kind` | `actor.kind` is not one of the kind's | `/actor/kind` |
| 8 | `actor-id` | `actor.id` is not in its actor kind's form | `/actor/id` |
| 9 | `on-behalf-of` | an agent's `on_behalf_of` is not a human id, or another actor has one | `/actor/on_behalf_of` |
| 10 | `at-form` | `at` has other than three fraction digits | `/at` |
| 11 | `prev-not-allowed` | `prev` is not empty for a kind whose `prev` is `none` | `/prev` |
| 12 | `content-form` | the media type, `inline` or `uri` is not the kind's content form | `/content` |
| 13 | `ext-keys` | `ext` is missing or its keys are not exactly `pneuma/0` | `/ext` |
| 14 | `missing-field` | a field the table declares is missing | the field |
| 15 | `unknown-field` | a field the table does not declare | the object that holds it, once |
| 16 | `json-number` | a JSON number where a string, list or object belongs | the value |
| 17 | `json-boolean` | a JSON boolean where a string, list or object belongs | the value |
| 18 | `wrong-type` | `null`, or a string, list or object where another of them belongs | the value |
| 19 | `empty-value` | `""` | the value |
| 20 | `bad-decimal` | a decimal other than `""` not in its form, or above 2^53 - 1 | the value |
| 21 | `bad-token` | a string other than `""` not in its enum | the value |
| 22 | `bad-format` | a string other than `""`, of a type other than `decimal`, not in its type's form | the value |
| 23 | `list-size` | a list shorter than its `min` or longer than its `max` | the list |
| 24 | `list-order` | a set not strictly ascending, or `prev` not strictly ascending, whatever the kind's `prev` | the list |
| 25 | `rules-mismatch` | a rule-set record whose `inline.id`, `inline.engine`, `content.hash` or `subject.key` disagree with its profile data | `/ext/pneuma~10` |

The four negative cases of foundation 5.1 are B17-boolean-count (a count given as `true`), B16-number-seq (a seq given as a JSON number; the profile stores no code, section 3.1, so a seq stands where the plan says "code"), B18-wrong-type (a set of records given as one string) and B19-empty-value (`""` for a client). A JSON number above 2^53 - 1 never reaches this check: CER's parser refuses it first.

**Log rules** need the log and are not `check_profile`'s: `prev` names records of the same subject and lane; an event's `at` is its deterministic `at`; its read seq is below its own seq; and its period is the period of that seq's `received_at`; and an `erasure-reapplied` event follows the tombstone it names in its write batch ([verify.md](verify.md), reading 21). F2.2's `FactLog` gives what they need, and `pneuma-verify` checks them (section 11).

### 5.2 Tests

- **T9.** Every B case gives exactly its problems, in order; every O case gives none.
- **T10.** For each rule in `ProfileRule::ALL`, `check_profile_without`, which never runs that rule's condition, gives each B case's problems less that rule's, so the B case whose only code it is passes (removal, foundation 2.5).
- **T11.** Property: a decimal field refuses leading zeros, signs and JSON numbers.

## 6. Deterministic `at`

### 6.1 The rule

`deterministic_at(read, prev_ats) = format_millis(service_at(read, prev_ats))` (CER `clock.rs`), where `read` is the `received_at` of the event's read seq: the read time truncated to the millisecond, or each prev's `at` rounded up to the next millisecond if that is later, written with exactly three digits. So an event's `at` is never after its own `received_at` (it is never a late claim) and never before a prev's (it never trips `E_PREV_ORDER`). This holds for events only; captures and the person's acts use the writer's clock, truncated to the millisecond.

### 6.2 Tests

- **T12.** Every A case gives its `at`, in Rust and in the evidence store's JavaScript `serviceAt` and `formatMillis` (section 12).

## 7. Periods and days

### 7.1 The rule

`period_of(t) = t.secs.div_euclid(345_600)` and `day_of(t) = t.secs.div_euclid(86_400)` (foundation 2.4): floor division in UTC, from CER's `Timestamp`, with no date crate and no host time zone. A period is four days. The functions are defined for every time CER parses, negative seconds included; profile data holds only periods from 0, since a decimal has no sign, and no vault writes before 1970.

### 7.2 Tests

- **T13.** Every D case gives its seconds, nanoseconds, period and day: 345,599 s is period 0 and 345,600 s period 1; -1 s is period -1 and day -1; -345,600 s is period -1 and -345,601 s period -2; the day boundaries either side of 0; the years 0000 and 9999; a leap day; nine fraction digits.

## 8. Lanes

### 8.1 The rule

CER's `lane_of`: an `assert` without `capture/0` is in the lane `assert:` and its `schema.ref` up to the first `@`, so each kind has its own lane, `assert:pneuma/<kind>`, and a later `@2` stays in the same lane, so heads carry over. Anything else is in the `record` lane, which pneuma never uses.

### 8.2 Tests

- **T14.** Every L case gives its lane.

## 9. The idempotency key

### 9.1 The rule

For a capture, an HMAC-SHA256 under the vault's id key over a message of length-prefixed fields: the label `pneuma-idem/1`, a zero byte, then each field as its length in four bytes, big-endian, and its bytes.

- A turn: `turn`, the client, the client's session id, the client's turn id, the path, the delivery tag, the delivery value. The delivery is `event` with the client's own event or message id when the hook gives one, and otherwise `witness` with the 32-byte keyed witness hash of the delivered bytes (F4.1 defines that hash).
- A prompt: `prompt`, the client, the client's session id, the client's prompt id.
- The key is 64 lowercase hex. An id key shorter than 32 bytes is refused (`short-key`), and a witness hash not of 32 bytes (`bad-witness-hash`).

The key is kept inside the record's sealed blob, never in the log; `pneuma-vault` owns the lookup. So two stops of one turn with different bytes, or with different client ids, are two records (siblings); a second delivery of the same bytes with no client id is the same record, and so is a second delivery with the same client id.

### 9.2 Tests

- **T15.** Every K case gives its message bytes and key, or its error. K4, K5, K6 and K7 show the sibling rules; K8 that a prompt key never equals a turn key; K9 that field boundaries are in the bytes; K13 that an empty client id is a value, not a missing one.

## 10. File format ids and labels

Format ids are written inside files and are never profile ids: `pneuma-blob/0`, `pneuma-keys/0`, `pneuma-anchor/0`, `pneuma-snapshot/0` and `pneuma-scenario/0`. Labels open the message of a keyed hash: `pneuma-idem/1` (section 9) and `pneuma-term/1` (term ids, F4.5). O10 lists both with the profile id `pneuma/0`.

- **T16.** The crate's constants equal O10's.

## 11. The fact log

Every derived value is a pure function of the fact log, a seq to read at, the rule-set hashes in force and a period (foundation 2.4). F2.2 defines `LogItem { seq, received_at, id, record }`, the `FactLog` trait (`upto(seq)`, `by_id(id)`) and `MemFactLog` over it; this contract fixes only what an item holds: the record as `check_profile` returns it, its id from `seal`, and CER's `seq` and `received_at`. For an event written in a capture batch, the read seq is the head before the batch, so its `at` and period come from that head's `received_at` (a seam for F4's batches).

- **T17.** (F2.2) `MemFactLog::upto(seq)` holds exactly the items up to that seq, and `by_id` finds each. `push` refuses each item reading 27 names (`seq-not-after`, before `received-before` when both hold; `received-before`; `duplicate-id`; `id-mismatch`; and a record that does not seal, with CER's `object`) and leaves the log as it was, accepts a `received_at` equal to the last item's, and compares two hand-built times as the instants they add up to. (E48-T03) `ReadItem::new`, given each item's record's own stored object as CER's check returns it, gives back, whole, exactly the items whose record is not its id's. `push_read` then refuses and takes each other item as `push` does, leaving the same log (`api::a_read_item_is_refused_and_taken_as_push_refuses_and_takes_it`). A `ReadItem` takes its stored object with the members in any order, and refuses any change to a member at any depth, a member more or less, a missing `id`, another id or a stored value that is not an object (`api::a_read_item_is_its_stored_object_whatever_the_order_of_members_and_nothing_else`).

## 12. The Node cross-check

### 12.1 The rules

Foundation 2.3 checks ids and canonical bytes against CER's JavaScript `objectId` and `seal`, and the deterministic `at` against `serviceAt` and `formatMillis`, run by Node. F2.3 makes that a check that every push runs, in two places.

- **Which reference.** `node tests/js/profile.mjs` runs CER's JavaScript reference as the repository keeps it, byte for byte, under `evidence/` with the store's crates (Epic 43; `evidence/README.md`), or a copy laid out the same way in the folder `--reference DIR` names. Before it imports anything it checks that `tools/reference/evidence.mjs`, `tools/reference/log.mjs` and the two schemas `log.mjs` reads beside them, `spec/schema/store-genesis-0.schema.json` and `spec/schema/checkpoint-0.schema.json`, have the SHA-256 that `evidence/SHA256SUMS` lists, and fails naming the file otherwise. It writes nothing there. Until Epic 43 it ran a CER checkout at the commit `Cargo.toml` pinned, through `--cer DIR`.
- **What it checks.** Every file under `spikes/vectors/profile/`, or under the folder `--vectors DIR` names, which must hold these six files and nothing else:
  - `objects.json`: CER's `checkObject` accepts each sealed object; `objectId` gives its id; `seal` of the object without its id gives the same id, and `canonicalize` of the result the same canonical text; `laneOf` gives its lane; its `schema.hash` is CER's `sha256` of its schema file's bytes; O7's hash is CER's `digest` of its inline rule set. In O10, each kind's hash is CER's `sha256` of its file, every file in `schemas/pneuma/` is listed, and each lane is `laneOf`'s.
  - `bad.json`: each refused object, which the file holds unsealed, passes `checkObject` once CER's `seal` gives it an id (reading 15).
  - `at.json`: `formatMillis(serviceAt(read, prevs))`, each time read by `parseTimestamp`.
  - `periods.json`: `parseTimestamp`'s seconds and nanoseconds, and the period and day by floor division in `BigInt`.
  - `lanes.json`: `laneOf`.
  - `idem.json`: each message built again from its parts (section 9), and each key an HMAC-SHA256 through `node:crypto`, or the refusal's code. CER has no part in the key, so this is a third implementation of section 9, not a check against CER.
- **The crate's values.** With `--rust OUT`, the script reads `OUT/rust.json`, which the crate's test writes: every O case's id and canonical text from `seal`, and every A case's `at` from `deterministic_at`, in the vectors' order. Each must equal CER's, case by case, with no case missing or added; only then does the script write CER's values to `OUT/node.json`, which the test compares with the crate's. One run so compares Python's vectors, the crate and CER's JavaScript.
- **From Rust.** `crates/pneuma-profile/tests/node.rs` runs the script on the repository's copy. It runs wherever the workspace's tests run (the `rust`, `stable` and `no-network` jobs, and the `mutants` workflow), and needs Node; `PNEUMA_SKIP_NODE=1` skips it where Node is missing, and CI never sets it.
- **The `node` job.** It runs `node tests/js/profile.mjs`, which checks the reference's files against `evidence/SHA256SUMS` itself. It fetches nothing and runs no Rust, so it is not a pinned job (`docs/contracts/ci.md`, section 7.1).

### 12.2 Tests

- **T18.** `node tests/js/profile.mjs` passes on every file of `spikes/vectors/profile/`, in the `node` job and in T19's run, and says how many of each it checked: 48 objects, 25 schema hashes, 75 refused objects, 11 `at` values, 14 times, 28 lanes and 19 keys.
- **T19.** The crate's ids, canonical texts and `at` values equal CER's JavaScript's, in the script; and CER's, written back to `node.json`, equal the crate's, in the test.
- **T20.** The script refuses the crate's file with an id, a canonical text or an `at` changed, or an O case left out, and then writes no `node.json`; it refuses a copy of the reference with any of the four files it reads changed by a byte, or missing; and it refuses a copy of the vectors with one value changed, naming the case: an O case's id, canonical text, lane, or schema hash with the object sealed again; O7's hash; a kind's hash or lane in O10, or a kind O10 leaves out; a refused object that CER refuses too, or one held sealed; an `at`; a time's seconds, nanoseconds, period or day; a lane; an idempotency key, message or error code; and a file the script does not check. Each change is read by one of the script's comparisons, so leaving any comparison out fails T20.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

### Objects

| Case | Input | Expected |
|---|---|---|
| O1 | one record per kind, `O1-<kind>` | its canonical bytes, id and lane `assert:pneuma/<kind>` |
| O2 | zero and empty: a grade with zero counts and product `0/1`, a use with no hits, an empty stamp | accepted, each its own id |
| O3 | a grade with a full run stamp: three rule sets, two conclusions, a model | accepted |
| O4 | a grade that replaces O1-grade, read later; and one read before O1-grade's `at` | `prev` is O1-grade's id; the second's `at` is O1-grade's |
| O5 | a grade whose constraint count is `"10"` | the canonical bytes hold `"constraint":"10"` |
| O6 | O1-turn, then one field changed: subject, actor, `at`, content, path, client, prompt, a redaction count, flags | nine more ids, all different |
| O7 | the rule-set record of `rules/decay.toml` | `content.hash` is the set's hash |
| O8 | one turn delivered twice: another salt and another subject key | two ids |
| O9 | one grade derived twice from the same read; then from a later read | the same bytes; then another id |
| O10 | the schemas | each kind's ref, hash, lane, subjects, actors, content, `at` and `prev`; the format ids and labels |

### Refused

| Case | Input | Expected |
|---|---|---|
| B1 | a turn with `op` `create` | `not-assert` |
| B2 | `pneuma/memo@1`, `pneuma/turn@2`, `other/turn@1` | `unknown-kind` |
| B3 | a turn with the setting's schema hash | `schema-hash` |
| B4 | subject system `evidence-store` | `subject-system` |
| B5 | a turn about a record; a subject type `chat` | `subject-type` |
| B6 | an uppercase key, a 31-hex key, a pair in the wrong order, a pair of one id | `subject-key` |
| B7 | a turn by an agent; a project setting by the person; a withdrawal by an agent | `actor-kind` |
| B8 | another service id; a human id of 31 hex | `actor-id` |
| B9 | a human with `on_behalf_of`; an agent on behalf of the service | `on-behalf-of` |
| B10 | no fraction; six fraction digits | `at-form` |
| B11 | a turn with a prev | `prev-not-allowed` |
| B12 | a blob kind with JSON media and inline content; a blob kind with a `uri`; a data kind with a blob; a data kind with JSON media and no inline content | `content-form` |
| B13 | `capture/0` beside `pneuma/0`; no ext; `pneuma/1` only | `ext-keys` |
| B14 | a turn without `path`; an act without `with` | `missing-field` |
| B15 | an extra field; an extra screen class | `unknown-field`, at the object that holds it |
| B16 | a seq `41` and a count `10` as JSON numbers | `json-number` |
| B17 | a count `true` | `json-boolean` |
| B18 | a set as one string; `null`; a list for an object; inline content as a list | `wrong-type` |
| B19 | `""` as a client; `""` in a set | `empty-value` |
| B20 | `07`, `-1`, `+1`, `1.0`, ` 1`, 2^53, 5,000 digits | `bad-decimal` |
| B21 | path `stop`; client `Claude-Code` | `bad-token` |
| B22 | an uppercase record id, address `b27`, `2/4`, `1/0`, a fraction of 5,000 digits, a 65-character name, a 30-hex key | `bad-format` |
| B23 | two prompts; no reason for a link; a fold of one version | `list-size` |
| B24 | hits out of order; a repeated hit; prev out of order | `list-order` |
| B25 | a rule-set record whose hash, set, subject or stored set's engine differs | `rules-mismatch` |
| B26 | six problems in one turn; a turn whose `prev` is out of order; a turn that breaks every rule but `unknown-kind` and `rules-mismatch`, one set holding every problem an item can have; two rule-set records that between them break `rules-mismatch` with every rule but `unknown-kind` and `list-size`; an object of no kind that breaks the four rules that need none; a set holding `100` and `1e2` | all of them, sorted by rule then pointer: `prev-not-allowed` and `list-order` for the second, only the four with `unknown-kind` for the object of no kind, and `json-number` twice and `list-order` for the set |

### Time and lanes

| Case | Input | Expected |
|---|---|---|
| A1 | a read, no prev | the read truncated to milliseconds |
| A2 | a prev a minute later | the prev's `at` |
| A3 | a prev 0.1 ms after the read's millisecond | rounded up to the next millisecond |
| A4 | a read with nine fraction digits | truncated |
| A5 | three prevs | the latest, rounded up |
| A6 | a prev at `59.9995` | the next minute |
| A7 | a prev at `23:59:59.9999` | the next day |
| A8 | a prev just after the year's last millisecond | `2027-01-01T00:00:00.000Z` |
| A9 | a prev before the read | the read |
| A10 | a read with no fraction | `.000` |
| A11 | a prev on a whole millisecond after the read | the prev's `at` unchanged |
| D1 | 0 s | period 0, day 0 |
| D2 | 345,599.999 s | period 0 |
| D3 | 345,600 s | period 1 |
| D4 | -1 s | period -1, day -1 |
| D5 | -345,600 s | period -1 |
| D6 | -345,601 s | period -2 |
| D7 | 86,399.999999999 s | day 0 |
| D8 | 86,400 s | day 1 |
| D9 | -86,400 s | day -1 |
| D10 | -86,401 s | day -2 |
| D11 | `0000-01-01` | its seconds, period and day |
| D12 | `9999-12-31T23:59:59.999` | its seconds, period and day |
| D13 | a leap day | its day |
| D14 | the vectors' read time | period 5198, day 20794 |
| L1 | each kind's example, `L1-<kind>` | `assert:pneuma/<kind>` |
| L2 | `pneuma/turn@2` | `assert:pneuma/turn` |
| L3 | `capture/0` among the ext keys | `record` |
| L4 | `op` `create` | `record` |

### Idempotency keys

| Case | Input | Expected |
|---|---|---|
| K1 | a turn with a client event id | the message and key |
| K2 | a turn with a witness hash | the message and key |
| K3 | a prompt | the message and key |
| K4 | two stops with different bytes | two keys |
| K5 | two client event ids | two keys |
| K6 | K2's bytes again | K2's key |
| K7 | K1's event id again | K1's key |
| K8 | a prompt whose id is K1's turn id | not K3's or any turn's key |
| K9 | session `ab` and turn `c`, then `a` and `bc` | two keys |
| K10 | ids that are not ASCII, as `utf8_hex` | the message and key |
| K11 | a 31-byte id key | `short-key` |
| K12 | a 31-byte witness hash; a 33-byte one | `bad-witness-hash` |
| K13 | an empty client event id | a key unlike K1's and K2's |
| K14 | another id key | another key |
| K15 | another path | another key |

## Claims

| Claim | Recomputed | Verdict |
|---|---|---|
| A period is the four-day unit decay counts in (design 5; foundation 2.4: 345,600 s) | 4 × 86,400 = 345,600 | Confirmed |
| 22 kinds (foundation 3.3), the `session` kind of design 6, `erasure-reapplied` since E08-T07, and the `not-captured` kind of design 6 since E14-T07 | 25 schema files, 25 lanes | Confirmed |
| An uncited Text code is 5·2·3·13·41·31·37 = 18,340,530 (design 3) | 18,340,530 | Confirmed |
| A one-citation Text+Actions code is 54,263,996,366,580, and at its second citation passes 2^53 − 1 (design 3) | × 462 = 25,069,966,321,359,960 > 9,007,199,254,740,991 | Confirmed; so every number is a string |
| Keys shorter than 32 bytes are refused (foundation 3.3, `pneuma-vault`) | `short-key` below 32 bytes | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/profile/` follows the envelope in [README.md](README.md). `objects.json`: `input.record` is `{kind, subject: {type, key}, actor, at, prev, content, data}`, where `content` is `{hash}` for a blob kind and `{inline}` otherwise and `data` is the profile data; `expect` is `{canonical, id, lane}` (O7 adds `hash`; O10 is the table). `bad.json`: `input.object` is the object as JSON text; `expect.problems` lists `{error, where}` in order. `at.json`: `{read, prevs}` to `{at}`. `periods.json`: `{at}` to `{secs, nanos, period, day}`. `lanes.json`: `{op, schema_ref, ext_keys}` to `{lane}`. `idem.json`: `{id_key_hex, form, client, session, turn, path, delivery}` or a prompt's `{..., prompt}` to `{message_hex, key}`, or an error.
- **Error codes.** `ProfileRule::ALL`, the 25 codes of section 5 in that order, and the two idempotency codes `short-key` and `bad-witness-hash`. The generator passes all 27, and no other code appears.
- **Decimal members.** None beyond the envelope's.
- **Byte for byte.** The canonical text and id of every object, every schema file's hash, every `at`, and every message and key. Problem lists are compared as lists of (code, pointer).
- **Carried as text or hex.** A refused object as JSON text, since its point is a value a typed record cannot hold, and B26-equal-numbers keeps `1e2` as written; the id key and witness hashes as hex; client ids as `utf8_hex`, so K10's ids that are not ASCII are exact bytes.

## Ablation

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| each of the 25 profile rules | `ProfileRule::ALL` | `check_profile_without` | the B case whose number is the rule's, whose only code it is |

## Mutants

### Hand list

None in F2.1: the profile has no rule text for a hand mutant to change. The schema files are data the generator hashes, so any edit to one changes every id of its kind and fails O1 and O10.

### cargo-mutants

`cargo mutants -p pneuma-profile` with `.cargo/mutants.toml`, before the crate lands. F2.2 ran it over the whole crate, as the mutants workflow runs every crate each night. The first run tested 293 mutants, missed none and timed out on one: `a / b` for `a % b` in the loop of `gcd`, which the fraction form uses, never reaches zero from (1, 1). `gcd` now calls itself instead of looping, so that mutant overflows the stack and fails the tests at once; a rerun over `forms.rs` caught all 77 of its mutants. The second run, over the crate as it lands, is the table's row. It excluded none of this crate's mutants, and the 43 unviable ones do not compile.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-profile` | 293 | 0 | 250 | 43 | 0 | 0 |

## How this was checked

- `python3 tools/make_profile_vectors.py` asserts everything the Files table lists and writes 189 cases in under a second.
- `--cer` with a local checkout of CER at the pinned commit: CER's `evidence id` equals Python's id for all 48 objects, `evidence verify` accepts them (with `content_checked` for inline content) and all 75 refused objects, and `evidence file-hash` equals Python's hash for all 25 schema files; CER's `objectId`, `serviceAt`, `formatMillis` and `parseTimestamp`, run by Node 22, give the same 48 ids, 11 `at` values and 14 times.
- `tools/ref/tests/test_profile.py` checks the reference's own pieces: the time functions at their edges, the pointer escapes, the rule order, the key layout, a set's canonical order and digit runs too long to read. The reference's canonical writer was also compared once with CER's JavaScript `canonicalize` on 3,000 random values (nested objects and lists, member names above U+FFFF, control characters, numbers within 2^53 − 1), and every one gave the same text.
- `cargo test -p pneuma-profile` (F2.2): `tests/vectors.rs` compares the crate with every vector, and CER's `object::check` and `compute_id` accept every sealed object with the same id; `tests/props.rs` redraws fields of the 48 records, reading each field's form from the schema files apart from the crate, and checks that typed to bytes to `check_profile` is the identity, that a change to any one field changes the id (every redrawable field of every record, and drawn ones), that a decimal field refuses leading zeros, signs, values above 2^53 − 1 and a JSON number at its own pointer alone, and that `"10"` stays a string in the bytes, in CER's value and in the record; `tests/api.rs` checks each kind's table against its file, the run stamp both ways, the error codes and T17.
- `cargo mutants -p pneuma-profile` (F2.2): the result is under "Mutants".
- `node tests/js/profile.mjs --cer` (F2.3), with Node 22, at a local checkout of CER at the pin and at Cargo's own checkout of the pinned commit: 48 objects, 25 schema hashes, 75 refused objects, 11 `at` values, 14 times, 28 lanes and 19 keys agree. The `node` job's steps, run here as CI runs them with `RUNNER_TEMP` and `GITHUB_ENV` in a scratch folder: CER fetched from its repository at the pin, its HEAD checked, the folder made read-only, and the script passed.
- `cargo test -p pneuma-profile --test node` (F2.3), debug and release: T18 to T20.

## Readings

1. **Record kinds and field names** (foundation section 12, question 2). Reading: the 22 kinds of foundation 3.3, one `schema.ref` and lane per kind, `@1` versions, ASCII-only profile data, decimal strings for every number. Default taken on 2026-12-07 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault. E08-T07 adds a 24th kind, `erasure-reapplied`, after E14-T06's `session`, the event a vault writes when it re-applies an erasure from an anchor file's tombstone ([vault.md](vault.md), reading 77); no other kind's file, hash or id changes.
2. **Where each kind's fields go.** Foundation 3.3 puts captures' and prompts' data in the profile data and events' facts in `content.inline`. Reading: blob kinds keep their fields in `ext["pneuma/0"]`; data kinds keep their facts inline and, if a run wrote them, the run stamp in `ext["pneuma/0"]`, which is otherwise `{}`, so every record names its profile.
3. **Nothing is optional.** Reading: every declared field is required; a missing value is `[]` or a list of at most one; `""` is refused everywhere. Two records of one kind then always have the same fields with the same JSON types (foundation 5.1).
4. **The rule-set record.** Reading: its `inline` is the reason contract's normalised value, which holds small JSON integers and booleans of its own (CER accepts them; all are far below 2^53 − 1). The profile checks only that it agrees with the record's `set`, `engine` and `hash`; re-normalising it is the rule engine's work. Its profile data adds `read` and `period` so the verifier can recompute its `at`.
5. **Which kinds are derived.** Reading: `witness`, `check`, `grade`, `link`, `fold`, `rules`, `idle-run` and `error` have the deterministic `at` and, but `rules`, the run stamp; a witness or check found while a capture is written is still an event read at the head before its batch. The rest use the writer's clock.
6. **Which kinds replace.** Reading: `setting`, `grade`, `link`, `fold` and `idle-run`, each within its subject and lane; every other kind's `prev` is empty. `prev` may list several ids, to join a fork, in ascending order.
7. **Subject keys and actors.** Reading: the forms of sections 2.2 and 2.3. A `pair` lists the lower id first, by bytes, so one link has one subject. Only an agent has `on_behalf_of`, a human id.
8. **Clients and paths.** Reading: `client` is one of `claude-code`, `codex-cli`, `cursor`, `desktop` (design 6's clients) and `other`; `path` is foundation 3.3's six. A paste or a card by the person is written by the `human` actor, a hook's capture by the service. A setting, the project's or a chat's, is written by the service, never as human: design 5 labels the project setting "by your setting" and says it is "never recorded as human", and capture mode is a chat's setting, which counts no adaptation, so the `setting` kind takes only the service actor and the person's toggle is an input the app records (B7-setting-human).
9. **The screen's counts.** Reading: `screen` carries the screen version and one count per class for both redactions and leftovers, with foundation 3.3's six class names. A later screen version with other classes is a new schema version.
10. **The counted grade beside the capped one.** Reading: a grade event carries `counted` (the grade by counts alone), `capped` (after the cap) and `grade` (after the Disputed mark), so the grade before the cap stays visible whatever F2.4 and F2.5 settle for question 5's cap.
11. **No record code in the log.** Design 3 says a record code is never stored. Reading: the profile has no code field, and the plan's "a JSON-number code" negative case is a seq written as a JSON number (B16-number-seq), the same refusal on a field that exists.
12. **Lists have limits.** The design names none. Reading: a set of records and a stamp's conclusions hold at most 1,024 items; names, rule sets and "also" addresses at most 64; an atom 1 to 16 items. A record's size is then bounded. Raising one is a new schema version.
13. **The order of a set.** Reading: strictly ascending by a string's bytes, and by an object's canonical bytes, so the stamp's `rules` sort by `hash` first, since `hash` sorts before `set`.
14. **Problem reports.** Reading: (code, JSON pointer), all of them, sorted by rule then pointer; `unknown-kind` stops before the rules that need a kind. A pointer is built only from the schema files' field names and list indices, never from the object's own text, so `unknown-field` points at the object that holds an undeclared field, once, as `ext-keys` points at `/ext`: a member's name is input of any length, and echoing it would carry that input into errors and logs (reading 28). Where two conditions would meet on one value, section 5.1 gives it to one, so no condition waits on another rule's verdict and the removal seam can skip a rule's condition, as the walk checker's does, rather than drop its reports afterwards.
15. **Bad cases are CER-valid.** Reading: every refused object passes CER's own check, so the profile check is tested alone; what CER refuses first (a number above 2^53 − 1, a lone surrogate, a missing member) is not a profile case.
16. **Periods have no sign in profile data.** Reading: `period_of` is floor division for every time, as D4-D6 show, but a stamped period is a decimal, so no event is stamped before 1970.
17. **The idempotency key's layout.** Foundation 3.3 names its parts, not their bytes. Reading: the label, a zero byte, then length-prefixed fields with a `turn` or `prompt` field first and a delivery tag before the delivery value, so no two different inputs give one message. An empty client id is a value (K13). The keyed witness hash is an input here; F4.1 defines it.
18. **Erasure's kept key.** Reading: `kept` holds at most one keyed value, the idempotency key the tombstone keeps under question 26's default; F5.1b decides when it is filled, and `idem-key` in `remains` names it.
19. **The run key.** Reading: an `idle-run` event's subject is a 32-hex run key that F10.1 derives.
20. **Log rules are not the profile check's.** Reading: `prev` within one subject and lane, the deterministic `at`, the read seq below the record's own, and the stamped period need the log; F2.2's `FactLog` provides it and `pneuma-verify` checks them.
21. **Schema files are the source.** Reading: the tables live once, in `schemas/pneuma/`, written in the vector layout; the reference and the crate both read them, and `schema.hash` is the hash of those bytes.
22. **The crate's dependencies** (F2.2). Foundation 3.2's graph gives `pneuma-profile` `evidence-core`, `evidence-log` and `codes`. Reading: the idempotency key is this crate's (foundation 3.3), so it also takes `hmac` 0.13 and `sha2` 0.11, both in foundation 3.2's table, and `thiserror` for its error enum; `hmac` brings `cmov` 0.5.4 and `ctutils` 0.4.8 (both Apache-2.0 OR MIT) through `digest`'s `mac` feature. It does not take `codes`, since the profile stores no code (reading 11). Its normal tree holds no crate the purity guard refuses.
23. **The check's input and output** (F2.2). Reading: `check_profile` takes the value CER's `object::check` gives and returns the `Record` it holds or every `Problem`, sorted; it ignores `id`, so a refused object is checked unsealed as well as sealed (T9 does both). `check_profile_without` returns only the problem list, since with `unknown-kind` or `json-number` left out an object can pass that no `Record` holds. `seal` runs CER's check, then the profile check, so a record either seals to an object both accept or is refused with `object` (CER's code) or `profile` (the problems).
24. **Profile data as a type** (F2.2). Reading: `Data` holds strings, lists and objects only, so no typed record can carry a JSON number, boolean or null, and the B cases that carry one are JSON text (Conformance). The rule-set kind's inline value is CER's JSON value, compared by its canonical bytes, since it holds small integers and booleans of its own (reading 4). An actor's kind is its variant: `Actor::Service` always has `service:pneuma-ingester`, and only `Actor::Agent` has `on_behalf_of`.
25. **The order of a set, in Rust** (F2.2). Reading: `Data::set` and the check order a set's non-string items by CER's canonical bytes (section 3.2). The reference writes the same bytes with its own RFC 8785 writer: members sorted by their UTF-16 code units, numbers written as ECMAScript writes them, and only the quote, the backslash and the control characters escaped. So `100` and `1e2` in one set are a repeat (`list-order`) in both, besides each being `json-number` (B26-equal-numbers, whose text keeps `1e2`), and a member named U+10000 sorts before one named U+FFFF. The reference reads no run of digits longer than the sixteen of 2^53 − 1, so a decimal or a fraction of 5,000 digits is `bad-decimal` or `bad-format`, never a crash (Python reads at most 4,300 digits; B20-long and B22-long-fraction).
26. **The run stamp both ways** (F2.2). Reading: `RunStamp::to_data` writes each set in the profile's order whatever order it holds, and a negative period with its sign, which the check then refuses (reading 16). `RunStamp::from_data` reads a stamp's lists in the order the data gives them and returns nothing for a stamp out of form; whether the order is right is the profile check's to say.
27. **The fact log's own refusals** (F2.2). Reading: `LogItem::new` takes the id from `seal`, and `MemFactLog::push` refuses, leaving the log as it was, a seq not after the last item's (`seq-not-after`), a `received_at` before the last item's (`received-before`), an id the log holds (`duplicate-id`) and an id that is not its record's (`id-mismatch`, sealing the record again). A reader of stored objects that has already passed each object through CER's object check and `check_profile`, as the vault's open has, makes a `ReadItem` from the item and CER's `Checked` object, and pushes it with `push_read`, which refuses the rest as `push` does (E48-T03). The `ReadItem` holds when the checked object's id is the item's, and the record's object equals the checked object less its `id`, but for the order of members. Canonical bytes keep no member order, numbers compare as the values the canonical form writes, and the record's object has distinct keys. So equal objects have the same canonical bytes and the same id, and the checks `seal` would repeat hold already. An equal `received_at` is accepted, since CER repeats the last one when its clock steps back (CER `crates/evidence-log/src/clock.rs:74`). Two times compare as the instants they add up to: whole seconds held in a hand-built `nanos` carry into the seconds, as `period_of` and CER's `normalize` (`clock.rs:21`) carry them, so `{secs: 345598, nanos: 2e9}` is period 1 and a later `{secs: 345599, nanos: 0}` is refused, while `{secs: 345598, nanos: 4e9}` after `{secs: 345599, nanos: 0}` is accepted (T17).
28. **Codes no vector carries** (F2.2). Reading: besides the 27 of "Conformance", `ProfileError` has `object` and `profile` (above), `field-too-long` (an idempotency field of 2^32 bytes or more, whose length four bytes cannot hold, checked after `bad-witness-hash` and before `short-key`) and the fact log's four. Its messages carry codes, pointers, seqs and ids, never content: no pointer holds a member name from the object (reading 14), since an undeclared member's name is input of any length, and `object` shows CER's code only.
29. **Times CER does not parse** (F2.2). Reading: `period_of` and `day_of` divide a `Timestamp`'s seconds plus the whole seconds of its nanoseconds, saturating at the ends of `i64`, so a time built by hand with `nanos` of a second or more still has one period and day. Every time CER parses has `nanos` below 10^9, where this is `t.secs`, as section 7 says.
30. **Schema files compiled in** (F2.2). Reading: the crate compiles the 25 files in and reads them once, at first use; a malformed file, which only an edit to `schemas/pneuma/` or a checkout that converted its line endings can make, stops the program there with the file's name, and every test reads all 25 first. A malformed file is one the reference refuses too: a carriage return, bytes other than its value's layout, its members out of order, or a value the reader does not know. `Kind::schema_file` gives the bytes, which the tests compare with the files on disk.

31. **Which CER checkout** (F2.3). Foundation 2.3 says the Node job checks CER out "at the pinned commit into a temporary folder, read-only", and F2.3 has the Rust test find CER through `cargo metadata`. Reading: the script trusts no folder it is given. It reads the pin from `Cargo.toml` and checks the folder's HEAD and that its tracked files are unchanged, so the job and the Rust test run one check on two checkouts of one commit. The job fetches with git rather than `actions/checkout`, which places a repository only inside the workspace; "read-only" is `chmod -R a-w` on the folder, and the script writes nothing there.
32. **"Every profile vector"** (F2.3). Foundation 7.1 names ids and `at` values; F2.3's tests name every profile vector. Reading: all six files go through Node, each value through the CER function that computes it where CER has one. The idempotency key, which CER does not compute, is built a third time with `node:crypto`, and the period and day, which are this profile's, by `BigInt` floor division of CER's parsed seconds. A refused object is checked sealed, since the vectors hold it unsealed (reading 23).
33. **Rust and Node in one run** (F2.3). Reading: the crate's values go to Node in one file and CER's come back in another, as the codes round trip does, so each side compares the other's values with its own, and a case missing on either side fails. Only ids, canonical texts and `at` values cross, as F2.3's acceptance names; the crate's periods, lanes and keys meet the same vectors in T12 to T15.
34. **Node missing** (F2.3). Reading: T18 to T20 fail where `node` cannot run unless `PNEUMA_SKIP_NODE` is set, as the codes round trip's Node test does; every CI job that runs these tests sets up Node 22 first.
35. **The script's own refusals** (F2.3). The `node` job is the only place where CER's JavaScript reads the periods, days, lanes, schema hashes and keys, so a comparison of the script that never fails would leave them unchecked there. Reading: the script takes `--vectors DIR`, defaulting to the checkout's folder, and T20 plants one fault per comparison in a copy of the six files, each a value only that comparison reads; the job itself runs on the checkout's folder.
36. **A flag and a clearing** (F8.1c). Design 7 lets a model flag a turn of its own session as a taint source, and the decide contract's reading 17 has the person's act clear a turn's taint. Reading: the `taint` kind's `source` adds `flag`, whose `record` names the flagged turn, and the `act` kind's `act` adds `taint-cleared`, the person's clearing of its subject's taint ([capture.md](capture.md), section 9). Both are new enum values in `taint@1` and `act@1`, so every record of those kinds names a schema whose hash changed, and the vectors that hold such records are written again; no record already written takes either value.
37. **A session's record** (E14-T06). Design 6 records a session's parent "when a client's hook input names the session a new one was forked, resumed or continued from", and says that where none is named "its record says the parent was not given"; design 9 makes the parent a reported fact. No kind held it. Reading: a 23rd kind, `session`, after foundation 3.3's 22, so no other kind's schema, hash or record id changes. Its subject is the session's own key, its actor the service, its `at` the capture clock, and its inline `{client, how, parent, why-not}`: `how` is the relation the client reported, `continued`, `forked` or `resumed`, or `not-given` when the hook named no parent; `parent` is the parent session's key when the app captured that session before, and empty otherwise; and `why-not` says why a parent the client named is treated as not given: `never-captured`, or `loop` when the chain of parents the client reported comes back to a session it passed. Capture writes one with each session's first hook capture ([capture.md](capture.md), section 10), so every record in it is a reported fact. The O cases and lanes gain the kind's own, and the Node check counts 46 objects, 23 schema hashes and 26 lanes.
38. **A withdrawal and a restore** (E08-T08). Design 6 makes withdrawal "an appended event naming the record", the person's alone, undone by "a later event". Reading: the `act` kind's `act` adds `withdraw` and `restore`, rather than a 24th kind. An act is already the person's event naming a record: its subject is the record, its actor the person alone, so the profile check refuses a withdrawal or a restore by a model or the service (`actor-kind`, B7-withdraw-by-agent), and its `at` is the clock's. A withdrawal or a restore names its record alone, with none `with` it, as a clearing does ([capture.md](capture.md), section 8.4). A new kind would repeat those four columns and add a lane, a schema file and a field for the two names. The cost is reading 36's: two new enum values in `act@1`, so every record of that kind names a schema whose hash changed and the vectors that hold one are written again; no record already written takes either value. The state fold counts neither act (state contract, reading 58).

39. **A recorded gap** (E14-T07). Design 6 has turn close write "a `not-captured` event naming the gap and its likely cause" when a client's ids show turns the app did not capture, and no kind held it. Reading: a 25th kind, `not-captured`, after `erasure-reapplied`, so no other kind's schema changes but `session@1`'s, below. Its subject is the session's own key, its actor the service, its `at` the capture clock, and its inline `{client, cause, after, before}`: `cause` one of `app-not-running`, `capture-off`, `hook-lost` and `unknown`; `before` the turn key of the turn whose ids showed the gap, and `after` the turn key of the session's last turn the app met before it, empty when the gap comes before any ([capture.md](capture.md), section 11). It names keys only, never a client's ids, and no fold reads it, so it counts nothing. The `session` kind gains `gaps`, `visible` when the session's client gives the turn before each turn, so a missed turn can be seen, and `hidden` when it gives none; `session@1`'s hash changes, and with it the id of every session record in the vectors, which are written again. No vault exists, so nothing stored changes. The O cases and lanes gain the kind's own, and the Node check counts 48 objects, 25 schema hashes and 28 lanes.
40. **No `--cer` mode** (E43-T02). Until Epic 43 the generator's `--cer DIR` built CER's `evidence` command from a checkout of CER at the pinned commit and ran CER's JavaScript reference from it. The command's crate was not copied with the store, and CER is no longer read. Reading: the mode is gone. Its checks are kept elsewhere: `tests/vectors.rs` has the store's `object::check` and `compute_id` accept every sealed object, refused ones included, with Python's id, and compares each schema file's hash; `tests/js/profile.mjs` runs the store's JavaScript reference under `evidence/` for the ids, every `at` and every parsed time (section 12). Past checks under "How this was checked" stay as they were run.

## Done when

- `python3 tools/make_profile_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- F2.2: the crate's tests pass against every vector: every object's bytes and id, every bad case's problems, `"10"` as a string, every `at`, period, lane and key.
- F2.2: every rule in "Ablation" fails its case when removed, and `cargo mutants -p pneuma-profile` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- F2.3: `node tests/js/profile.mjs` passes on the reference kept under `evidence/`, in the `node` job and in `tests/node.rs`, and every id and `at` agrees in Python, Rust and Node (T18 to T20).
- Every reading has a default.
