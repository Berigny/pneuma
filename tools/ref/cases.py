"""The case ids in a contract's case tables, and which no vector case covers.

A case table is a Markdown table whose header's first cell is "Case". Each
row's first cell is one case id: capital letters, then a number without a
leading zero (X1, T22, P9). A vector case covers an id when its name is the
id, or the id followed by "-" and more (X1, X1-shuffled; never X10 for X1).

Each generator's --check runs uncovered() over its contract and every case
it writes (tools/ref/run.py), so a case id in a contract with no vector
fails the run. Tables inside fenced code blocks are examples and are not
read. A malformed case table is an error, never skipped: a row whose first
cell is not one id, a header with no delimiter row under it, or an id that
two rows give.
"""

import re

ID = re.compile(r"[A-Z]+[1-9][0-9]*")
DELIMITER = re.compile(r":?-+:?")
FENCE = re.compile(r" {0,3}(`{3,}|~{3,})")
ROW = re.compile(r" {0,3}\|")


class CaseTableError(ValueError):
    """Every problem found in a contract's case tables, one per line."""

    def __init__(self, problems):
        super().__init__("\n".join(problems))
        self.problems = problems


def cells(line):
    """The cells of a table row, split on "|" unless a backslash escapes it,
    as GitHub's tables split them (code spans do not protect a pipe)."""
    text = line.strip()
    if text.startswith("|"):
        text = text[1:]
    if text.endswith("|") and not text.endswith("\\|"):
        text = text[:-1]
    return [cell.strip() for cell in re.split(r"(?<!\\)\|", text)]


def _blocks(lines):
    """(number, line) for each line outside fenced code blocks."""
    fence = None
    for number, line in enumerate(lines, 1):
        opened = FENCE.match(line)
        if fence is None:
            if opened:
                fence = opened.group(1)
                continue
            yield number, line
        elif opened and opened.group(1)[0] == fence[0] and len(opened.group(1)) >= len(fence) \
                and line.strip() == opened.group(1):
            fence = None


def _tables(markdown):
    """Each run of consecutive table rows outside fenced code blocks, as a
    list of (number, line)."""
    table = []
    for number, line in _blocks(markdown.splitlines()):
        if ROW.match(line) and table and table[-1][0] == number - 1:
            table.append((number, line))
            continue
        if table:
            yield table
        table = [(number, line)] if ROW.match(line) else []
    if table:
        yield table


def _is_delimiter(line, width):
    row = cells(line)
    return len(row) == width and all(DELIMITER.fullmatch(cell) for cell in row)


def case_ids(markdown):
    """The case ids of every case table in the text, in order. Raises
    CaseTableError listing every malformed row, table and repeated id."""
    problems = []
    ids = []
    seen = {}
    for table in _tables(markdown):
        number, header = table[0]
        if cells(header)[0] != "Case":
            continue
        if len(table) < 2 or not _is_delimiter(table[1][1], len(cells(header))):
            problems.append(f"line {number}: a case table's header has no delimiter row under it")
            continue
        for number, line in table[2:]:
            first = cells(line)[0]
            if not ID.fullmatch(first):
                problems.append(f"line {number}: a case table row whose first cell is not one case id")
            elif first in seen:
                problems.append(f"line {number}: case {first} is also on line {seen[first]}")
            else:
                seen[first] = number
                ids.append(first)
    if problems:
        raise CaseTableError(problems)
    return ids


def covers(case_id, name):
    """Whether a vector case of this name covers this case id."""
    return name == case_id or name.startswith(case_id + "-")


def uncovered(ids, names):
    """The ids, in order, that no name covers."""
    names = list(names)
    return [case_id for case_id in ids if not any(covers(case_id, name) for name in names)]
