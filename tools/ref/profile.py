"""The pneuma/0 profile in Python (docs/contracts/profile.md).

Standard library only. The kinds' tables are read from
schemas/pneuma/<kind>@1.json, the files whose bytes each record's
schema.hash names, so the reference and the schemas cannot part.

    schemas()               {kind: Schema}, from the schema files
    to_object(record)       the evidence/0 object of a record, without its id
    seal(record)            (id, canonical text) of the sealed object
    check(obj)              every profile problem of an object that CER's
                            object check has already passed, as sorted
                            (code, where) pairs; check(obj, without=code)
                            never runs that one rule's condition
    parse_at(text)          (secs, nanos) as CER's time::parse reads it
    format_millis(t)        CER's clock::format_millis
    deterministic_at(read, prev_ats)
                            the at of an event: format_millis(service_at(
                            received_at of the read seq, prev ats))
    period_of(t), day_of(t) floor divisions of secs by 345,600 and 86,400
    lane_of(obj)            CER's lane_of for an assert
    idem_message(...), idem_key(id_key, message)
                            the idempotency key's bytes and its HMAC

A record, as the vectors carry it, is
{kind, subject: {type, key}, actor: {kind, id[, on_behalf_of]}, at, prev,
 content: {hash} for a blob kind or {inline} otherwise, data}, where data is
ext["pneuma/0"].
"""

import hashlib
import hmac
import json
import re
from collections import namedtuple
from decimal import Decimal

from . import ROOT, canon

VERSION = "evidence/0"
PROFILE = "pneuma/0"
SYSTEM = "pneuma"
SCHEMAS = ROOT / "schemas" / "pneuma"
SERVICE = "service:pneuma-ingester"
ENGINE = "pneuma-reason/0"
BLOB_MEDIA = "application/octet-stream"
JSON_MEDIA = "application/json"

# Foundation 3.3's 22 kinds, in its order, then a session's record of its
# reported parent (design 6, "Session lineage"), then erasure-reapplied
# (vault contract, reading 77), then the turns a client's ids show the app
# did not capture (design 6, "Gaps are recorded"). One schema.ref and one
# lane each.
KINDS = (
    "setting", "prompt", "turn", "next-prompt", "witness", "check", "use", "act", "place-claim",
    "retraction", "note", "decision", "supersession", "contradiction", "grade", "link", "fold", "taint",
    "rules", "idle-run", "erasure", "error", "session", "erasure-reapplied", "not-captured",
)

# ProfileRule::ALL: one error code per rule, in the order problems sort.
RULES = (
    "not-assert", "unknown-kind", "schema-hash", "subject-system", "subject-type", "subject-key",
    "actor-kind", "actor-id", "on-behalf-of", "at-form", "prev-not-allowed", "content-form", "ext-keys",
    "missing-field", "unknown-field", "json-number", "json-boolean", "wrong-type", "empty-value",
    "bad-decimal", "bad-token", "bad-format", "list-size", "list-order", "rules-mismatch",
)
# The idempotency key's refusals.
IDEM_ERRORS = ("short-key", "bad-witness-hash")
ERRORS = RULES + IDEM_ERRORS

# File format ids, inside files and never profile ids; and the labels that
# open a keyed hash's message.
FORMATS = ("pneuma-blob/0", "pneuma-keys/0", "pneuma-anchor/0", "pneuma-snapshot/0", "pneuma-scenario/0")
LABELS = ("pneuma-idem/1", "pneuma-term/1")

SAFE_INT = canon.SAFE_INT
DECIMAL = re.compile(r"0|[1-9][0-9]*")
HASH = re.compile(r"sha256:[0-9a-f]{64}")
KEY = re.compile(r"[0-9a-f]{32}")
KEYED = re.compile(r"[0-9a-f]{64}")
# The same spellings as tools/ref/reason.py's.
ADDRESS = re.compile(r"b(?:0|[1-9]|1[0-9]|2[0-6])(?:-s(?:[1-9]|1[0-9]|2[0-6])){0,2}")
SET_ID = re.compile(r"pneuma-rules-[a-z0-9]+(?:-[a-z0-9]+)*/(?:0|[1-9][0-9]*)")
NAME = re.compile(r"[a-z][a-z0-9]*(?:[_-][a-z0-9]+)*")
MODEL_ID = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*/(?:0|[1-9][0-9]*)")
FRACTION = re.compile(r"(0|[1-9][0-9]*)/([1-9][0-9]*)")
ATOM_ITEM = re.compile(r"[!#-\[\]-~]{1,128}")
AT = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3}Z")
CER_AT = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{1,9})?Z")
REF = re.compile(r"pneuma/([a-z][a-z0-9]*(?:-[a-z0-9]+)*)@1")
HUMAN = re.compile(r"human:[0-9a-f]{32}")
ACTOR_ID = {
    "service": re.compile(re.escape(SERVICE)),
    "human": HUMAN,
    "agent": re.compile(r"agent:[0-9a-f]{32}"),
}

MAX_NAME = 64


# The digits of 2^53 - 1, so a longer run of digits is out of range before
# int() reads it: Python refuses to read more than 4300 digits at all.
SAFE_DIGITS = len(str(SAFE_INT))


def _within(digits):
    return len(digits) <= SAFE_DIGITS and int(digits) <= SAFE_INT


def _fraction(text):
    m = FRACTION.fullmatch(text)
    if not m or not _within(m.group(1)) or not _within(m.group(2)):
        return False
    n, d = int(m.group(1)), int(m.group(2))
    a, b = n, d
    while b:
        a, b = b, a % b
    return a == 1


def _pair(text):
    parts = text.split(",")
    return len(parts) == 2 and all(HASH.fullmatch(p) for p in parts) and parts[0].encode() < parts[1].encode()


# Each string type of the tables but decimal, which has its own code.
FORMS = {
    "record": HASH.fullmatch,
    "hash": HASH.fullmatch,
    "key": KEY.fullmatch,
    "keyed": KEYED.fullmatch,
    "address": ADDRESS.fullmatch,
    "set-id": SET_ID.fullmatch,
    "name": lambda s: len(s) <= MAX_NAME and NAME.fullmatch(s),
    "model-id": MODEL_ID.fullmatch,
    "fraction": _fraction,
    "atom-item": ATOM_ITEM.fullmatch,
}
TYPES = ("decimal",) + tuple(FORMS)

# subject.type and the form of its key.
SUBJECTS = {
    "self": KEY.fullmatch,
    "session": KEY.fullmatch,
    "scope": KEY.fullmatch,
    "run": KEY.fullmatch,
    "record": HASH.fullmatch,
    "pair": _pair,
    "set": SET_ID.fullmatch,
}
ACTOR_KINDS = ("agent", "human", "service")
CONTENTS = ("blob", "inline", "rule-set")
ATS = ("clock", "derived")
PREVS = ("none", "replaces")
SCHEMA_MEMBERS = ("schema", "profile", "kind", "about", "subject", "actors", "content", "at", "prev", "ext",
                  "inline")


class ProfileError(ValueError):
    """A record the reference cannot build, or a schema file it refuses."""


Schema = namedtuple("Schema", "kind ref hash text value")


def _check_type(t, where):
    """Refuse a table type the reference does not know."""
    if isinstance(t, str):
        if t not in TYPES:
            raise ProfileError(f"{where}: unknown type {t!r}")
    elif isinstance(t, dict) and set(t) == {"enum"}:
        values = t["enum"]
        if not values or values != sorted(values, key=str.encode) or len(set(values)) != len(values) \
                or not all(isinstance(v, str) and (NAME.fullmatch(v) or MODEL_ID.fullmatch(v)) for v in values):
            raise ProfileError(f"{where}: an enum is a non-empty ascending list of names")
    elif isinstance(t, dict) and set(t) == {"object"}:
        if not isinstance(t["object"], dict):
            raise ProfileError(f"{where}: an object type maps names to types")
        for name, sub in t["object"].items():
            if not NAME.fullmatch(name):
                raise ProfileError(f"{where}: field {name!r} is not a name")
            _check_type(sub, f"{where}/{name}")
    elif isinstance(t, dict) and set(t) in ({"list", "min", "max"}, {"list", "min", "max", "set"}):
        lo, hi = t["min"], t["max"]
        if not (type(lo) is int and type(hi) is int and 0 <= lo <= hi) or t.get("set", True) is not True:
            raise ProfileError(f"{where}: a list has 0 <= min <= max, and set only as true")
        _check_type(t["list"], f"{where}[]")
    else:
        raise ProfileError(f"{where}: not a type")


def load_schema(kind, data):
    """A Schema from a schema file's bytes, refusing a file that is not in
    the writer's layout or names another kind."""
    text = data.decode("utf-8")
    value, dups = canon.loads(text)
    if dups or canon.layout(value) != text:
        raise ProfileError(f"{kind}: a schema file is in canon.layout, with no repeated member")
    if not isinstance(value, dict) or tuple(value) != SCHEMA_MEMBERS:
        raise ProfileError(f"{kind}: a schema file has the members {SCHEMA_MEMBERS}, in that order")
    ref = f"pneuma/{kind}@1"
    if value["schema"] != ref or value["kind"] != kind or value["profile"] != PROFILE:
        raise ProfileError(f"{kind}: schema, kind or profile names another")
    if not value["subject"] or not set(value["subject"]) <= set(SUBJECTS) \
            or value["subject"] != sorted(set(value["subject"])):
        raise ProfileError(f"{kind}: subject is an ascending list of subject types")
    if not value["actors"] or not set(value["actors"]) <= set(ACTOR_KINDS) \
            or value["actors"] != sorted(set(value["actors"])):
        raise ProfileError(f"{kind}: actors is an ascending list of actor kinds")
    if value["content"] not in CONTENTS or value["at"] not in ATS or value["prev"] not in PREVS:
        raise ProfileError(f"{kind}: content, at or prev is not one of its values")
    _check_type({"object": value["ext"]}, f"{kind}/ext")
    if (value["inline"] is None) != (value["content"] != "inline"):
        raise ProfileError(f"{kind}: an inline table exactly when content is inline")
    if value["inline"] is not None:
        _check_type({"object": value["inline"]}, f"{kind}/inline")
    return Schema(kind, ref, canon.sha256_hex(data), text, value)


def schemas(folder=SCHEMAS):
    """{kind: Schema} for the 25 kinds; a missing or extra file is refused."""
    names = sorted(p.name for p in folder.iterdir() if p.is_file()) if folder.is_dir() else []
    want = sorted(f"{k}@1.json" for k in KINDS)
    if names != want:
        raise ProfileError(f"{folder}: holds {names}, not one file per kind")
    return {k: load_schema(k, (folder / f"{k}@1.json").read_bytes()) for k in KINDS}


# ---------------------------------------------------------------------------
# Building and sealing


def to_object(record, table=None):
    """The evidence/0 object of a record, without its id. Raises
    ProfileError for a kind it does not know or content of the wrong form;
    every other rule is check()'s."""
    table = table or schemas()
    record = json.loads(json.dumps(record))
    kind = record["kind"]
    if kind not in table:
        raise ProfileError(f"unknown kind {kind!r}")
    schema = table[kind]
    content = record["content"]
    if schema.value["content"] == "blob":
        if set(content) != {"hash"}:
            raise ProfileError(f"{kind}: a blob kind's content is its hash alone")
        content = {"media_type": BLOB_MEDIA, "hash": content["hash"]}
    else:
        if set(content) != {"inline"}:
            raise ProfileError(f"{kind}: this kind's content is inline")
        content = {"media_type": JSON_MEDIA, "hash": canon.digest(content["inline"]), "inline": content["inline"]}
    return {
        "v": VERSION,
        "op": "assert",
        "schema": {"ref": schema.ref, "hash": schema.hash},
        "subject": {"system": SYSTEM, "type": record["subject"]["type"], "key": record["subject"]["key"]},
        "content": content,
        "actor": dict(record["actor"]),
        "at": record["at"],
        "prev": list(record["prev"]),
        "ext": {PROFILE: record["data"]},
    }


def object_id(obj):
    """CER's compute_id: the digest of the object without "id"."""
    return canon.digest({k: v for k, v in obj.items() if k != "id"})


def sealed(obj):
    """(id, canonical text) of an object with its id set."""
    out = dict(obj)
    out["id"] = object_id(obj)
    return out["id"], canon.canonical(out).decode("utf-8")


def sealed_any(obj):
    """(id, canonical text) of any object CER's parser gives, a number such
    as 1e2 included, which canon.canonical does not write: RFC 8785 by the
    writer a set's order uses, as CER's seal writes it."""
    body = {k: v for k, v in obj.items() if k != "id"}
    rid = canon.sha256_hex(_rfc8785(body).encode("utf-8"))
    return rid, _rfc8785(dict(body, id=rid))


def seal(record, table=None):
    """(id, canonical text) of a record's sealed object."""
    return sealed(to_object(record, table))


# ---------------------------------------------------------------------------
# The profile check


def pointer(*parts):
    """A JSON pointer (RFC 6901): "~" as "~0" and "/" as "~1"."""
    return "".join("/" + str(p).replace("~", "~0").replace("/", "~1") for p in parts)


def _es_number(x):
    """ECMAScript's Number::toString of a finite double, as RFC 8785 and
    CER's canon::format_number write it: repr gives the shortest digits
    that read back, and the rules below place the point."""
    if x == 0:
        return "0"
    sign, digits, exp = Decimal(repr(abs(x))).normalize().as_tuple()
    digits = "".join(map(str, digits))
    k = len(digits)
    point = exp + k
    if k <= point <= 21:
        body = digits + "0" * (point - k)
    elif 0 < point <= 21:
        body = digits[:point] + "." + digits[point:]
    elif -6 < point <= 0:
        body = "0." + "0" * -point + digits
    else:
        e = point - 1
        body = digits[0] + ("." + digits[1:] if k > 1 else "") + "e" + ("-" if e < 0 else "+") + str(abs(e))
    return ("-" if x < 0 else "") + body


_ESCAPES = {'"': '\\"', "\\": "\\\\", "\b": "\\b", "\f": "\\f", "\n": "\\n", "\r": "\\r", "\t": "\\t"}


def _rfc8785(value):
    """RFC 8785 text of a parsed JSON value, as CER's canon::canonicalize
    writes it: members sorted by their UTF-16 code units, numbers as
    ECMAScript writes them, and only the quote, the backslash and the
    control characters escaped."""
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        # CER's parser refuses a number beyond 2^53 - 1, so the check never
        # meets one; it is written as Python does, never crashing.
        return _es_number(float(value)) if abs(value) <= SAFE_INT else repr(value)
    if isinstance(value, str):
        return '"' + "".join(_ESCAPES.get(c) or (f"\\u{ord(c):04x}" if ord(c) < 0x20 else c) for c in value) + '"'
    if isinstance(value, list):
        return "[" + ",".join(_rfc8785(item) for item in value) + "]"
    names = sorted(value, key=lambda name: name.encode("utf-16-be", "surrogatepass"))
    return "{" + ",".join(_rfc8785(name) + ":" + _rfc8785(value[name]) for name in names) + "}"


def _order_key(item):
    """A set item's key: a string's bytes, or any other item's canonical
    bytes, as the crate's data::order_key gives it."""
    text = item if isinstance(item, str) else _rfc8785(item)
    return text.encode("utf-8", "surrogatepass")


def _type_code(value):
    if isinstance(value, bool):
        return "json-boolean"
    if isinstance(value, (int, float)):
        return "json-number"
    return "wrong-type"


def check_value(value, t, where, out, without=None):
    """Each problem of one value against its table type, appended to out,
    with the condition of the rule without names never run. The conditions
    on one string are disjoint: "" is only empty-value, and a decimal's form
    only bad-decimal's, so leaving one rule out never hands its value to
    another."""
    def on(code):
        return code != without

    def wrong_type():
        if on(_type_code(value)):
            out.append((_type_code(value), where))

    if isinstance(t, dict) and "object" in t:
        if not isinstance(value, dict):
            wrong_type()
            return
        fields = t["object"]
        for name in fields:
            if on("missing-field") and name not in value:
                out.append(("missing-field", f"{where}{pointer(name)}"))
        # An undeclared member's name is the object's own text, so the report
        # points at the object that holds it, once, and never echoes it.
        if on("unknown-field") and any(name not in fields for name in value):
            out.append(("unknown-field", where))
        for name, sub in fields.items():
            if name in value:
                check_value(value[name], sub, f"{where}{pointer(name)}", out, without)
    elif isinstance(t, dict) and "list" in t:
        if not isinstance(value, list):
            wrong_type()
            return
        for i, item in enumerate(value):
            check_value(item, t["list"], f"{where}{pointer(i)}", out, without)
        if on("list-size") and not t["min"] <= len(value) <= t["max"]:
            out.append(("list-size", where))
        if on("list-order") and t.get("set"):
            keys = [_order_key(item) for item in value]
            if any(a >= b for a, b in zip(keys, keys[1:])):
                out.append(("list-order", where))
    elif not isinstance(value, str):
        wrong_type()
    else:
        enum = isinstance(t, dict)
        if on("empty-value") and value == "":
            out.append(("empty-value", where))
        if on("bad-token") and value != "" and enum and value not in t["enum"]:
            out.append(("bad-token", where))
        if on("bad-decimal") and value != "" and t == "decimal" \
                and (not DECIMAL.fullmatch(value) or not _within(value)):
            out.append(("bad-decimal", where))
        if on("bad-format") and value != "" and not enum and t != "decimal" and not FORMS[t](value):
            out.append(("bad-format", where))


def at_ok(text):
    """at as format_millis writes it: three fraction digits, a real instant."""
    if not isinstance(text, str) or not AT.fullmatch(text):
        return False
    try:
        parse_at(text)
    except ValueError:
        return False
    return True


def problems(obj, table=None, without=None):
    """Every profile problem of an object CER's object check has passed, as
    (code, where) pairs sorted by the code's place in RULES, then by where's
    bytes, with the condition of the rule without names never run: the
    removal seam. Log rules (prev in one subject and lane, the deterministic
    at, the read seq and its period) are not here: they need the log."""
    table = table or schemas()
    out = []

    def on(code):
        return code != without
    if on("not-assert") and obj.get("op") != "assert":
        out.append(("not-assert", "/op"))
    subject = obj["subject"]
    if on("subject-system") and subject["system"] != SYSTEM:
        out.append(("subject-system", "/subject/system"))
    if on("at-form") and not at_ok(obj["at"]):
        out.append(("at-form", "/at"))
    ext = obj.get("ext")
    if on("ext-keys") and (not isinstance(ext, dict) or list(ext) != [PROFILE]):
        out.append(("ext-keys", "/ext"))
    m = REF.fullmatch(obj["schema"]["ref"])
    kind = m.group(1) if m and m.group(1) in table else None
    if kind is None:
        # No table to check the rest against, whether or not unknown-kind
        # is left out.
        if on("unknown-kind"):
            out.append(("unknown-kind", "/schema/ref"))
        return _sorted(out)
    schema = table[kind]
    spec = schema.value
    if on("schema-hash") and obj["schema"]["hash"] != schema.hash:
        out.append(("schema-hash", "/schema/hash"))
    stype = subject["type"]
    if on("subject-type") and stype not in spec["subject"]:
        out.append(("subject-type", "/subject/type"))
    # A key has a form to check only under a subject type the profile knows.
    if on("subject-key") and stype in SUBJECTS and not SUBJECTS[stype](subject["key"]):
        out.append(("subject-key", "/subject/key"))
    actor = obj["actor"]
    akind = actor["kind"]
    if on("actor-kind") and akind not in spec["actors"]:
        out.append(("actor-kind", "/actor/kind"))
    if on("actor-id") and not ACTOR_ID[akind].fullmatch(actor["id"]):
        out.append(("actor-id", "/actor/id"))
    sponsor = actor.get("on_behalf_of")
    if on("on-behalf-of") and ((akind == "agent" and not HUMAN.fullmatch(sponsor))
                               or (akind != "agent" and sponsor is not None)):
        out.append(("on-behalf-of", "/actor/on_behalf_of"))
    prev = obj["prev"]
    if on("prev-not-allowed") and spec["prev"] == "none" and prev:
        out.append(("prev-not-allowed", "/prev"))
    # prev's order whatever the kind's prev form.
    if on("list-order") and any(a.encode() >= b.encode() for a, b in zip(prev, prev[1:])):
        out.append(("list-order", "/prev"))
    content = obj["content"]
    want = BLOB_MEDIA if spec["content"] == "blob" else JSON_MEDIA
    if on("content-form") and (content["media_type"] != want or "uri" in content
                               or (("inline" in content) != (want == JSON_MEDIA))):
        out.append(("content-form", "/content"))
    data = ext.get(PROFILE) if isinstance(ext, dict) else None
    if isinstance(ext, dict) and PROFILE in ext:
        check_value(data, {"object": spec["ext"]}, pointer("ext", PROFILE), out, without)
    if spec["content"] == "inline" and "inline" in content:
        check_value(content["inline"], {"object": spec["inline"]}, "/content/inline", out, without)
    if on("rules-mismatch") and spec["content"] == "rule-set" and isinstance(data, dict):
        inline = content.get("inline")
        if not isinstance(inline, dict) or inline.get("id") != data.get("set") \
                or inline.get("engine") != data.get("engine") or content["hash"] != data.get("hash") \
                or subject["key"] != data.get("set"):
            out.append(("rules-mismatch", pointer("ext", PROFILE)))
    return _sorted(out)


def _sorted(out):
    return sorted(out, key=lambda p: (RULES.index(p[0]), p[1].encode("utf-8")))


def check(obj, table=None, without=None):
    """problems(obj), with the condition of one rule never run when without
    names it: ProfileRule's *_without seam, which skips the condition as
    the walk checker's does. No condition reads another rule's verdict, so
    the generator and the crate's tests find exactly the full list less
    that rule's reports."""
    if without is not None and without not in RULES:
        raise ProfileError(f"unknown rule {without!r}")
    return problems(obj, table, without)


# ---------------------------------------------------------------------------
# Time, as the evidence store's pneuma-evidence time.rs and pneuma-log clock.rs
# have it

NANOS = 1_000_000_000
MILLI = 1_000_000
PERIOD_SECS = 345_600
DAY_SECS = 86_400


def _leap(y):
    return y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)


def _days_in_month(y, m):
    return (31, 29 if _leap(y) else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)[m - 1]


def days_from_civil(y, m, d):
    y = y - 1 if m <= 2 else y
    era = y // 400
    yoe = y - era * 400
    mp = (m + 9) % 12
    doy = (153 * mp + 2) // 5 + d - 1
    doe = yoe * 365 + yoe // 4 - yoe // 100 + doy
    return era * 146_097 + doe - 719_468


def civil_from_days(z):
    z += 719_468
    era = z // 146_097
    doe = z - era * 146_097
    yoe = (doe - doe // 1_460 + doe // 36_524 - doe // 146_096) // 365
    doy = doe - (365 * yoe + yoe // 4 - yoe // 100)
    mp = (5 * doy + 2) // 153
    d = doy - (153 * mp + 2) // 5 + 1
    m = mp + 3 if mp < 10 else mp - 9
    return yoe + era * 400 + (1 if m <= 2 else 0), m, d


def parse_at(text):
    """(secs, nanos) of an at CER accepts: its pattern, then a real date and
    time. Raises ValueError otherwise."""
    if not isinstance(text, str) or not CER_AT.fullmatch(text):
        raise ValueError(f"{text!r} is not an at")
    y, mo, d = int(text[0:4]), int(text[5:7]), int(text[8:10])
    h, mi, s = int(text[11:13]), int(text[14:16]), int(text[17:19])
    if not (1 <= mo <= 12 and 1 <= d <= _days_in_month(y, mo) and h <= 23 and mi <= 59 and s <= 59):
        raise ValueError(f"{text!r} is not a real UTC instant")
    frac = text[19:-1]
    nanos = int(frac[1:].ljust(9, "0")) if frac else 0
    return days_from_civil(y, mo, d) * DAY_SECS + h * 3_600 + mi * 60 + s, nanos


def _normal(t):
    secs, nanos = t
    return secs + nanos // NANOS, nanos % NANOS


def truncate_millis(t):
    secs, nanos = _normal(t)
    return secs, nanos - nanos % MILLI


def ceil_millis(t):
    t = _normal(t)
    down = truncate_millis(t)
    if down == t:
        return t
    nanos = down[1] + MILLI
    return (t[0] + 1, nanos - NANOS) if nanos >= NANOS else (t[0], nanos)


def service_at(now, prev_ats):
    return max([truncate_millis(now)] + [ceil_millis(p) for p in prev_ats])


def format_millis(t):
    secs, nanos = _normal(t)
    y, m, d = civil_from_days(secs // DAY_SECS)
    rem = secs % DAY_SECS
    return f"{y:04}-{m:02}-{d:02}T{rem // 3600:02}:{rem % 3600 // 60:02}:{rem % 60:02}.{nanos // MILLI:03}Z"


def deterministic_at(read, prev_ats=()):
    """The at of an event read at a seq whose received_at is read."""
    return format_millis(service_at(read, list(prev_ats)))


def period_of(t):
    return t[0] // PERIOD_SECS


def day_of(t):
    return t[0] // DAY_SECS


# ---------------------------------------------------------------------------
# Lanes, as the evidence store's pneuma-log lane.rs has them


def lane_of(obj):
    if obj["op"] != "assert" or "capture/0" in (obj.get("ext") or {}):
        return "record"
    return "assert:" + obj["schema"]["ref"].split("@", 1)[0]


# ---------------------------------------------------------------------------
# The idempotency key


class IdemError(ValueError):
    """A refused key input; code is one of IDEM_ERRORS."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


MIN_KEY = 32
WITNESS_HASH = 32


def _field(data):
    return len(data).to_bytes(4, "big") + data


def idem_message(fields):
    """b"pneuma-idem/1", 0x00, then each field as its length in four bytes,
    big-endian, and its bytes."""
    return LABELS[0].encode("ascii") + b"\x00" + b"".join(_field(f) for f in fields)


def turn_fields(client, session, turn, path, delivery):
    """A turn's fields; delivery is ("event", the client's event or message
    id) or ("witness", the 32-byte keyed witness hash of the bytes)."""
    tag, value = delivery
    if tag == "witness" and len(value) != WITNESS_HASH:
        raise IdemError("bad-witness-hash")
    if tag not in ("event", "witness"):
        raise ProfileError(f"unknown delivery {tag!r}")
    return [b"turn", client.encode("ascii"), session, turn, path.encode("ascii"), tag.encode("ascii"), value]


def prompt_fields(client, session, prompt):
    return [b"prompt", client.encode("ascii"), session, prompt]


def idem_key(id_key, message):
    """HMAC-SHA256 under the vault's id key, as 64 lowercase hex."""
    if len(id_key) < MIN_KEY:
        raise IdemError("short-key")
    return hmac.new(id_key, message, hashlib.sha256).hexdigest()
