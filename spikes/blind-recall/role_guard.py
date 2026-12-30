"""Conservative overlap check added after the last independent panel."""
import re

import domain_check as ledger
import role_context
import role_scope


def decide(project, job, lines, question, proposal=None):
    if isinstance(question, str):
        entries = ledger.read(project, lines)
        names = {e.key.name for e in entries if e}
        seen = set()
        for clause in re.split(r"[.?!;]+", question.replace("’", "'")):
            mentioned = {n for n in names if ledger.contains(clause, re.escape(n))}
            if seen & mentioned and not role_context._ECHO.fullmatch(clause.strip()):
                return dict(direct=None, reason="overlapping roles", agrees=False)
            seen.update(mentioned)
    return role_scope.decide(project, job, lines, question, proposal)
