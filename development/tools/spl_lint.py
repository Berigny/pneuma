#!/usr/bin/env python3
"""Structural lint for pneuma's epic plans (Hence SPL files under development/epics).

A pre-check only. It never replaces `hence plan validate <plan> --strict`, which
is the authoritative check and runs on the owner's Mac (development/INITIATION.md).
A plan that passes this lint has not thereby passed Hence's validation.

It checks each plan's forms, its ticket files and that every task reaches the
epic's closure rule. In the "hence" profile it also checks that every fact a
reviewer records later (a body literal the plan does not define) has its pending
default, (normally r-pending-FACT agent-reviewer-available (not FACT)): without
it, `hence plan validate --strict` refuses the plan. Profile "hence" (the default) follows Hence's
plan-authoring guide: the plan meta has id, title and description; root tasks
have a no-deps fact; assignment rules are r-assign-TASK-ROLE over ready-TASK and
agent-ROLE-available. Profile "basic" skips those three conventions.

Usage, from the repository root:
    python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl
    spl_lint.py [--root REPO] [--strict] [--profile hence|basic] FILE.spl...
Exit status 1 on any error (or any warning with --strict)."""
import re, sys, os, glob

def tokenize(src, path):
    toks, i, n, line = [], 0, len(src), 1
    while i < n:
        c = src[i]
        if c == '\n': line += 1; i += 1
        elif c.isspace(): i += 1
        elif c == ';':
            while i < n and src[i] != '\n': i += 1
        elif c in '()': toks.append((c, line)); i += 1
        elif c == '"':
            j, buf = i + 1, []
            while j < n and src[j] != '"':
                if src[j] == '\\': buf.append(src[j:j+2]); j += 2; continue
                if src[j] == '\n': line += 1
                buf.append(src[j]); j += 1
            if j >= n: raise SyntaxError(f'{path}:{line}: unterminated string')
            toks.append(('"' + ''.join(buf), line)); i = j + 1
        else:
            j = i
            while j < n and not src[j].isspace() and src[j] not in '();"': j += 1
            toks.append((src[i:j], line)); i = j
    return toks

def parse(toks, path):
    out, stack = [], []
    for t, line in toks:
        if t == '(':
            stack.append(([], line))
        elif t == ')':
            if not stack: raise SyntaxError(f'{path}:{line}: unbalanced )')
            node, l0 = stack.pop()
            item = (node, l0)
            (stack[-1][0] if stack else out).append(item)
        else:
            (stack[-1][0] if stack else out).append((t, line))
    if stack: raise SyntaxError(f'{path}:{stack[-1][1]}: unclosed (')
    return out

def head(node): return node[0][0] if isinstance(node, list) and node and isinstance(node[0][0], str) else None
def is_list(x): return isinstance(x[0], list)

def literals(expr):
    """Literals in a body: a symbol, (and ...), (not x)."""
    e, _ = expr
    if isinstance(e, str): return [e]
    h = e[0][0] if e else None
    if h == 'and': return [l for sub in e[1:] for l in literals(sub)]
    if h == 'not': return ['~' + l for l in literals(e[1])]
    return ['?' + str(h)]

ROLES = {'engineer', 'reviewer'}
EXTERNAL = [r'^epic-\d\d-handoff-accepted$', r'^claim-\d\d-\d\d-(reviewed|remediation-verified)$',
            r'^contract-rules-hold$', r'^review-evidence-recorded$', r'^stretch-[a-z0-9-]+-selected$',
            r'^[a-z0-9-]+-approved$', r'^gate-[a-d]-(holds|recorded|amended)$',
            # Facts Hence's own propagation rules read, which it appends when a
            # task completes: a recorded failure, timeout or staleness of an upstream task.
            r'^(failed|permanently-failed|stale-v\d+|timeout-v\d+|upstream-blocked)-[a-z0-9-]+$']

def lint(path, root=None, profile='hence'):
    errs, warns = [], []
    src = open(path, encoding='utf-8').read()
    try: forms = parse(tokenize(src, path), path)
    except SyntaxError as e: return [str(e)], []
    given, metas, rules, prefers, completed_claims, kinds = {}, {}, {}, [], [], {}
    plan = None
    for node, line in forms:
        if not isinstance(node, list) or not node: errs.append(f'{path}:{line}: stray atom'); continue
        h = node[0][0]
        if h == 'given':
            if len(node) != 2 or not isinstance(node[1][0], str): errs.append(f'{path}:{line}: given takes one literal'); continue
            given[node[1][0]] = line
        elif h == 'meta':
            name = node[1][0]
            fields = {}
            for f, fl in node[2:]:
                if not isinstance(f, list) or len(f) != 2 or not isinstance(f[1][0], str) or not f[1][0].startswith('"'):
                    errs.append(f'{path}:{fl}: meta field must be (key "string")'); continue
                fields[f[0][0]] = f[1][0][1:]
            if name == 'plan': plan = (fields, line)
            else: metas[name] = (fields, line)
        elif h in ('normally', 'always', 'except'):
            if len(node) != 4: errs.append(f'{path}:{line}: {h} takes a label, a body and a head (label it explicitly)'); continue
            rid = node[1][0]
            if rid in rules: errs.append(f'{path}:{line}: duplicate rule id {rid}')
            body = literals(node[2]); hd = literals(node[3])
            if len(hd) != 1: errs.append(f'{path}:{line}: rule {rid} head must be one literal')
            rules[rid] = (body, hd[0] if hd else '', line)
            kinds[rid] = h
        elif h == 'prefer':
            if len(node) < 3: errs.append(f'{path}:{line}: prefer takes two or more rule labels'); continue
            for k in range(1, len(node) - 1): prefers.append((node[k][0], node[k + 1][0], line))
        elif h == 'claims':
            for sub, sl in node[1:]:
                if isinstance(sub, list) and sub and sub[0][0] == 'given': completed_claims.append(sub[1][0])
        else:
            warns.append(f'{path}:{line}: unknown top-level form ({h}')
    if not plan: errs.append(f'{path}: no (meta plan ...)')
    else:
        f, line = plan
        need = ('id', 'title', 'description', 'version', 'status', 'spec') if profile == 'hence' else ('id', 'title', 'version', 'status', 'spec')
        for k in need:
            if k not in f: errs.append(f'{path}:{line}: plan meta lacks {k}')
        if root and 'spec' in f and not os.path.exists(os.path.join(root, f['spec'])):
            errs.append(f'{path}:{line}: plan spec path does not exist: {f["spec"]}')
    heads = {r[1] for r in rules.values()}
    tasks = [g for g in given if g.startswith('task-')]
    if not tasks: errs.append(f'{path}: no tasks')
    epic_dir = os.path.dirname(os.path.abspath(path))
    ticket_files = [os.path.basename(p) for p in glob.glob(os.path.join(epic_dir, 'tickets', '*.md'))]
    for t in tasks:
        x = t[len('task-'):]
        m = metas.get(t)
        if not m: errs.append(f'{path}:{given[t]}: {t} has no meta'); continue
        fields, ml = m
        for k in ('description', 'acceptance'):
            if not fields.get(k): errs.append(f'{path}:{ml}: {t} meta lacks {k}')
        tid = re.match(r'^(E\d\d-T\d\d)\b', fields.get('description', ''))
        if not tid: errs.append(f'{path}:{ml}: {t} description must start with a ticket id like E01-T01')
        elif ticket_files and not any(fn.startswith(tid.group(1) + '-') for fn in ticket_files):
            errs.append(f'{path}:{ml}: no ticket file for {tid.group(1)} in tickets/')
        r = rules.get('r-ready-' + x)
        if not r or r[1] != 'ready-' + x or t not in r[0]:
            errs.append(f'{path}:{given[t]}: {t} needs r-ready-{x} with {t} in its body and head ready-{x}')
        elif profile == 'hence' and not any(l.startswith('completed-') for l in r[0]):
            if 'no-deps-' + x not in given or 'no-deps-' + x not in r[0]:
                errs.append(f'{path}:{r[2]}: root task {t} needs (given no-deps-{x}) and no-deps-{x} in r-ready-{x}')
        if profile == 'hence':
            found = [(rid, v) for rid, v in rules.items() if re.match('^r-assign-' + re.escape(x) + '-(' + '|'.join(ROLES) + ')$', rid)]
            if len(found) != 1:
                errs.append(f'{path}:{given[t]}: {t} needs one r-assign-{x}-<engineer|reviewer>')
            else:
                rid, (body, hd, al) = found[0]; role = rid.rsplit('-', 1)[1]
                if sorted(body) != sorted(['ready-' + x, f'agent-{role}-available']) or hd != f'assign-to-{x}-{role}':
                    errs.append(f'{path}:{al}: {rid} must be (and ready-{x} agent-{role}-available) -> assign-to-{x}-{role}')
                if f'agent-{role}-available' not in given:
                    errs.append(f'{path}: (given agent-{role}-available) is missing')
        else:
            a = rules.get('r-assign-' + x)
            if not a or a[0] != ['ready-' + x] or not re.match('^assign-to-' + re.escape(x) + '-(' + '|'.join(ROLES) + ')$', a[1]):
                errs.append(f'{path}:{given[t]}: {t} needs r-assign-{x}: ready-{x} -> assign-to-{x}-<engineer|reviewer>')
    for rid, (body, hd, line) in rules.items():
        for lit in body:
            l = lit.lstrip('~')
            if l.startswith('?'): errs.append(f'{path}:{line}: {rid} body has an unsupported form {l[1:]}')
            elif l.startswith('completed-'):
                if 'task-' + l[len('completed-'):] not in given:
                    errs.append(f'{path}:{line}: {rid} uses {l} but task-{l[len("completed-"):]} is not in this plan (cross-epic prerequisites go through epic-NN-handoff-accepted)')
            elif l in given or l in heads: pass
            elif any(re.match(p, l) for p in EXTERNAL): pass
            else:
                trig = [r for r in rules.values() if l in r[0] and r[1].startswith('~')]
                if trig: pass  # overturn condition's trigger fact, asserted when a defect is demonstrated
                else: warns.append(f'{path}:{line}: {rid} uses {l}, which nothing derives (recorded fact?)')
    if profile == 'hence':
        # Hence's --strict refuses a body literal that nothing defines. A fact a
        # reviewer records later gets a pending default that keeps it false until
        # the asserted (given ...) beats it.
        tasks_set = set(tasks)
        used = []
        for rid, (body, hd, line) in rules.items():
            if rid.startswith('r-pending-'): continue
            for lit in body:
                l = lit.lstrip('~')
                if l.startswith('?') or l in given or l in heads or l in used: continue
                if l.startswith('completed-') and 'task-' + l[len('completed-'):] in tasks_set: continue
                used.append(l)
                p = rules.get('r-pending-' + l)
                if not p:
                    errs.append(f'{path}:{line}: {rid} uses {l}, which nothing defines; add '
                                f'(normally r-pending-{l} agent-reviewer-available (not {l}))')
        for rid, (body, hd, line) in rules.items():
            if not rid.startswith('r-pending-'): continue
            l = rid[len('r-pending-'):]
            if kinds[rid] != 'normally' or body != ['agent-reviewer-available'] or hd != '~' + l:
                errs.append(f'{path}:{line}: {rid} must be (normally {rid} agent-reviewer-available (not {l})); '
                            'an always or except default would never yield to the asserted fact')
            elif l not in used:
                errs.append(f'{path}:{line}: {rid} is a pending default for {l}, which no rule waits on or which the plan defines')
            elif not any(re.match(x, l) for x in EXTERNAL) and 'd-' + l not in rules:
                errs.append(f'{path}:{line}: {rid}: {l} is neither a recorded-fact name nor the trigger of a d-{l} rule (misspelt?)')
        # An overturn rule d-X is triggered by exactly the fact X, the name the header,
        # claim register and reviewer use.
        for rid, (body, hd, line) in rules.items():
            if rid.startswith('d-') and hd.startswith('~') and body != [rid[2:]]:
                errs.append(f'{path}:{line}: {rid} must have exactly {rid[2:]} as its body')
    for a, b, line in prefers:
        for r in (a, b):
            if r not in rules: errs.append(f'{path}:{line}: prefer names unknown rule {r}')
    closure = [r for r in rules.values() if r[1].endswith('-closure-ready')]
    if len(closure) != 1: errs.append(f'{path}: expected exactly one *-closure-ready rule, found {len(closure)}')
    else:
        body = closure[0][0]
        nonstretch = [t for t in tasks if not any(lit.startswith('stretch-') for lit in rules.get('r-ready-' + t[5:], ([], '', 0))[0])]
        for t in nonstretch:
            if 'completed-' + t[5:] not in body: errs.append(f'{path}: closure does not require completed-{t[5:]}')
    for c in completed_claims:
        if c.startswith('completed-') and 'task-' + c[10:] not in given: errs.append(f'{path}: claims block completes unknown task {c}')
    return errs, warns

def main(argv):
    root, strict, profile, files = None, False, 'hence', []
    it = iter(argv)
    for a in it:
        if a == '--root': root = next(it)
        elif a == '--strict': strict = True
        elif a == '--profile': profile = next(it)
        else: files.append(a)
    if profile not in ('hence', 'basic'): print('unknown profile', profile); return 2
    total_e = total_w = 0
    for f in files:
        e, w = lint(f, root, profile)
        for x in e: print('error:', x)
        for x in w: print('warning:', x)
        total_e += len(e); total_w += len(w)
    print(f'{len(files)} plan(s), {total_e} error(s), {total_w} warning(s)')
    return 1 if total_e or (strict and total_w) else 0

if __name__ == '__main__': sys.exit(main(sys.argv[1:]))
