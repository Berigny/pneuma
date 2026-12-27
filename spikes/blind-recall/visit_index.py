"""Look up exact visits and their ancestor cautions within one read."""

from heapq import merge


_MARKS = {
    0: ("0", "O", "X", "1"),
    2: ("2", "O", "X", "3"),
    4: ("4", "O", "X", "5"),
    6: ("6", "O", "X", "7"),
}


def _key(scope, path, start, mark):
    if not isinstance(scope, str) or not scope:
        raise ValueError("scope must be a nonempty string")
    if (
        not isinstance(path, tuple)
        or len(path) > 8
        or any(not isinstance(part, str) or not part for part in path)
    ):
        raise ValueError("path must be a tuple of at most eight nonempty strings")
    if type(start) is not int or start not in _MARKS:
        raise ValueError("pass start must be 0, 2, 4 or 6")
    if not isinstance(mark, str) or mark not in _MARKS[start]:
        raise ValueError("mark must belong to the requested pass")
    return scope, path, start, mark


def _visit(row):
    if not isinstance(row, tuple) or len(row) != 5:
        raise ValueError("visit must be a tuple of five items")
    identifier, scope, path, start, mark = row
    if not isinstance(identifier, str):
        raise ValueError("visit ID must be a string")
    return identifier, _key(scope, path, start, mark)


def scan(rows, scope, path, start, mark):
    """Inspect every visit and return matching IDs in first matching order."""
    scope, path, start, mark = _key(scope, path, start, mark)
    hits = {}
    for row in rows:
        identifier, (row_scope, row_path, row_start, row_mark) = _visit(row)
        if (
            row_scope == scope
            and row_start == start
            and row_mark == mark
            and row_path == path[:len(row_path)]
        ):
            hits.setdefault(identifier)
    return tuple(hits)


class Directory:
    """Index one input snapshot by scope, exact path, pass and mark."""

    def __init__(self, rows):
        postings = {}
        for offset, row in enumerate(rows):
            identifier, key = _visit(row)
            postings.setdefault(key, []).append((offset, identifier))
        self._postings = {key: tuple(visits) for key, visits in postings.items()}

    def lookup(self, scope, path, start, mark):
        """Merge the exact prefix postings and keep each ID's first match."""
        scope, path, start, mark = _key(scope, path, start, mark)
        postings = []
        for depth in range(len(path) + 1):
            posting = self._postings.get((scope, path[:depth], start, mark))
            if posting:
                postings.append(posting)
        return tuple(dict.fromkeys(identifier for _, identifier in merge(*postings)))
