"""The one shape every vector file has (docs/contracts/README.md, "Envelope").

    {
      "about": "docs/contracts/<contract>.md section 3",
      "contract": "<contract>",
      "version": "1",
      "cases": [ { "name": "...", "input": { }, "expect": { } } ]
    }

`problems(value)` checks a parsed file and `check_text(data)` the bytes of a
committed one. Both list every problem, never only the first, each as a
(where, code) pair; the codes are the keys of WHAT, in the order of ALL.
"""

import re
from collections import namedtuple

from . import canon

WHAT = {
    "not-utf8": "the file is not UTF-8",
    "not-json": "the text does not parse as JSON, or a value is not one JSON holds",
    "duplicate-member": "an object names the same member twice",
    "not-in-layout": "the file is not as canon.dumps writes it",
    "not-an-object": "an object was expected here",
    "missing-member": "a required member is missing",
    "unknown-member": "a member the envelope does not have",
    "bad-contract": "contract is not a kebab-case name",
    "wrong-contract": "contract names another contract than this generator's",
    "bad-about": "about does not begin with docs/contracts/<contract>.md",
    "bad-version": "version is not a decimal string",
    "no-cases": "cases is not a non-empty list",
    "bad-name": "a case name is not 1 to 128 letters, digits, '.', '_' or '-', starting with a letter or digit",
    "duplicate-name": "two cases in one file have the same name",
    "expect-and-error": "a case has both expect and error",
    "no-expect-or-error": "a case has neither expect nor error",
    "input-not-object": "a case's input is not an object",
    "bad-error-code": "an error is not a kebab-case code",
    "unknown-error-code": "an error is not one of the contract's codes",
    "not-ascii": "text that is not printable ASCII outside utf8_hex",
    "unsafe-integer": "an integer beyond 2^53 - 1",
    "float": "a number with a fraction or exponent",
    "decimal-not-string": "a JSON number or boolean where a code, coordinate, seq, period, count, generation or id belongs",
    "bad-utf8-hex": "a utf8_hex carrier that is not lowercase hex of UTF-8 bytes, with at most a note beside it",
}
ALL = tuple(WHAT)


class Problem(namedtuple("Problem", "where code")):
    """One problem: where in the file (a path from "$"), and its code."""

    __slots__ = ()

    def __str__(self):
        return f"{self.where}: {self.code} ({WHAT[self.code]})"


TOP = ("about", "contract", "version", "cases")
CASE = ("name", "input", "expect", "error")

KEBAB = re.compile(r"[a-z][a-z0-9]*(-[a-z0-9]+)*")
DECIMAL = re.compile(r"0|[1-9][0-9]*")
NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,127}")
HEX = re.compile(r"(?:[0-9a-f]{2})*")
ABOUT = re.compile(r"docs/contracts/[a-z][a-z0-9]*(-[a-z0-9]+)*\.md( .*)?")
PRINTABLE = canon.PRINTABLE

# Members whose values are decimal strings or ids, never JSON numbers:
# codes and the coordinates they are, seqs, periods, counts, generations
# and record ids (foundation 2.2, and 3.3's profile data). A member matches
# when its name is one of these, its plural, or ends in "_" or "-" and one
# of them; a contract may add its own.
DECIMAL_MEMBERS = ("code", "coordinate", "seq", "period", "count", "generation", "id")


def is_decimal_member(name, extra=()):
    for base in DECIMAL_MEMBERS + tuple(extra):
        for form in (base, base + "s"):
            if name == form or name.endswith("_" + form) or name.endswith("-" + form):
                return True
    return False


def _carrier(value, where, out):
    """A utf8_hex carrier: {"utf8_hex": hex} with an optional ASCII note."""
    extra = set(value) - {"utf8_hex", "note"}
    hexed = value["utf8_hex"]
    ok = not extra and isinstance(hexed, str) and HEX.fullmatch(hexed) is not None
    if ok:
        try:
            bytes.fromhex(hexed).decode("utf-8")
        except UnicodeDecodeError:
            ok = False
    if ok and "note" in value and not isinstance(value["note"], str):
        ok = False
    if not ok:
        out.append(Problem(where, "bad-utf8-hex"))


def _values(value, where, out, extra_decimal, under_decimal):
    if isinstance(value, str):
        if not PRINTABLE.fullmatch(value):
            out.append(Problem(where, "not-ascii"))
    elif isinstance(value, bool) or value is None:
        if under_decimal and value is not None:
            out.append(Problem(where, "decimal-not-string"))
    elif isinstance(value, int):
        if under_decimal:
            out.append(Problem(where, "decimal-not-string"))
        elif abs(value) > canon.SAFE_INT:
            out.append(Problem(where, "unsafe-integer"))
    elif isinstance(value, float):
        out.append(Problem(where, "decimal-not-string" if under_decimal else "float"))
    elif isinstance(value, list):
        for i, item in enumerate(value):
            _values(item, f"{where}[{i}]", out, extra_decimal, under_decimal)
    elif isinstance(value, dict):
        if "utf8_hex" in value:
            _carrier(value, where, out)
        for key, item in value.items():
            if not PRINTABLE.fullmatch(key):
                out.append(Problem(where, "not-ascii"))
                continue
            decimal = under_decimal or is_decimal_member(key, extra_decimal)
            _values(item, f"{where}.{key}", out, extra_decimal, decimal)
    else:
        out.append(Problem(where, "not-json"))


def _members(value, where, allowed, required, out):
    for key in required:
        if key not in value:
            out.append(Problem(f"{where}.{key}", "missing-member"))
    for key in value:
        if key not in allowed:
            where_key = f"{where}.{key}" if PRINTABLE.fullmatch(key) else where
            out.append(Problem(where_key, "unknown-member"))


def _case(case, where, out, errors):
    if not isinstance(case, dict):
        out.append(Problem(where, "not-an-object"))
        return None
    _members(case, where, CASE, ("name", "input"), out)
    name = case.get("name")
    if "name" in case and not (isinstance(name, str) and NAME.fullmatch(name)):
        out.append(Problem(f"{where}.name", "bad-name"))
        name = None
    if "input" in case and not isinstance(case["input"], dict):
        out.append(Problem(f"{where}.input", "input-not-object"))
    if "expect" in case and "error" in case:
        out.append(Problem(where, "expect-and-error"))
    elif "expect" not in case and "error" not in case:
        out.append(Problem(where, "no-expect-or-error"))
    if "error" in case:
        code = case["error"]
        if not (isinstance(code, str) and KEBAB.fullmatch(code)):
            out.append(Problem(f"{where}.error", "bad-error-code"))
        elif errors is not None and code not in errors:
            out.append(Problem(f"{where}.error", "unknown-error-code"))
    return name


def problems(value, contract=None, errors=None, decimal_members=()):
    """Every problem with a parsed vector file.

    contract: the name the file must give, when the caller knows it.
    errors: the contract's error codes (its enum's ALL), when it has them.
    decimal_members: member names the contract adds to DECIMAL_MEMBERS.
    """
    out = []
    if not isinstance(value, dict):
        return [Problem("$", "not-an-object")]
    _members(value, "$", TOP, TOP, out)

    name = value.get("contract")
    if "contract" in value:
        if not (isinstance(name, str) and KEBAB.fullmatch(name)):
            out.append(Problem("$.contract", "bad-contract"))
            name = None
        elif contract is not None and name != contract:
            out.append(Problem("$.contract", "wrong-contract"))
    spec = contract if contract is not None else name
    if "about" in value:
        about = value["about"]
        ok = isinstance(about, str)
        if ok and spec is not None:
            path = f"docs/contracts/{spec}.md"
            ok = about == path or about.startswith(path + " ")
        elif ok:
            ok = ABOUT.fullmatch(about) is not None
        if not ok:
            out.append(Problem("$.about", "bad-about"))
    if "version" in value:
        version = value["version"]
        if not (isinstance(version, str) and DECIMAL.fullmatch(version)):
            out.append(Problem("$.version", "bad-version"))

    if "cases" in value:
        cases = value["cases"]
        if not isinstance(cases, list) or not cases:
            out.append(Problem("$.cases", "no-cases"))
        else:
            seen = set()
            for i, case in enumerate(cases):
                case_name = _case(case, f"$.cases[{i}]", out, errors)
                if case_name is not None:
                    if case_name in seen:
                        out.append(Problem(f"$.cases[{i}].name", "duplicate-name"))
                    seen.add(case_name)

    _values(value, "$", out, tuple(decimal_members), False)
    return out


def check_text(data, contract=None, errors=None, decimal_members=()):
    """Every problem with the bytes (or text) of a committed vector file:
    the parse, then problems(), then the layout."""
    if isinstance(data, bytes):
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            return [Problem("$", "not-utf8")]
    else:
        text = data
    try:
        value, dups = canon.loads(text)
    except ValueError:
        return [Problem("$", "not-json")]
    out = [Problem("$", "duplicate-member") for _ in dups]
    out += problems(value, contract, errors, decimal_members)
    if canon.layout(value) != text:
        out.append(Problem("$", "not-in-layout"))
    return out
