"""Checked delivery in disposable, single-writer synthetic sessions only."""

from collections import Counter
from functools import cache
import math
from time import perf_counter

import chat_decision
import delivery
import early_chat as old
import field_links
import phrasing
import readings
import relevance


def _topic(question):
    wanted = old.requests(question)
    if not wanted:
        return None
    shapes = {old.shape(q, phrasing.ask(q)[0]) for q in readings.propose(question)}
    if len(shapes) != 1:
        return None
    named, path = shapes.pop()
    return wanted, named, path


def _labels(wanted, path):
    return {part for label in (*path, *wanted) for part in (label, *relevance._words(label))}


def candidate(wanted, offered):
    # No rule walk is necessary to *retain* an uncatalogued field.
    if wanted == offered or wanted not in field_links._FIELDS or offered not in field_links._FIELDS:
        return False
    return field_links.separate(wanted, offered)


class Index(old.SessionIndex):
    """Routing sees only temporary labels and equality hints. Never supply a value from here."""

    def select(self, question, receipts):
        topic = _topic(question)
        if not topic:
            return self.view.select((), receipts, old.separate), {}
        wanted, named, path = topic
        protected = {old._tag(s) for s in _labels(wanted, path)}
        for field in wanted:
            protected.update(self.literals.get((field, path), ()))
        # select also checks the complete ordered cut, even for a zero-body read.
        potential = set(self.view.select(wanted, receipts, candidate))
        skipped = {}
        for pid, (field, (role, other), values) in self.fields.items():
            if field in self.protected or protected.intersection(values) or old.moved(path, other):
                continue
            distinct = named and role and len(path) == len(other) and path[-1] != other[-1]
            if pid not in potential and (distinct or not other or (role == named and path == other)):
                skipped[pid] = 'both' if distinct else 'field'
            elif distinct:
                skipped[pid] = 'name'
        return tuple(pid for pid, _ in receipts if pid not in skipped), Counter(skipped.values())


def exhaustive(question, turns):
    """Full-body reference, independent of the directory, tags and skip decisions."""
    topic = _topic(question)
    if not topic:
        return turns
    wanted, named, path = topic
    reports = [phrasing.read(r['text']) for r in turns]
    fields = [old.classify(r['text']) for r in turns]
    protected = {name for _, name in fields if name}
    target = {chat_decision._folded(label) for label in _labels(wanted, path)}
    for report in reports:
        if report and report['field'] in wanted and report['path'] == path:
            target.update(chat_decision._folded(v) for v in (report['old'], report['value']) if v)
    separate = cache(candidate)
    result = []
    for row, (field, _), report in zip(turns, fields, reports, strict=True):
        if field and field not in protected:
            other = report['path']
            role = bool(readings._NAMED.search(row['text']))
            if not old.moved(path, other) and chat_decision._folded(report['value']) not in target:
                if named and role and len(path) == len(other) and path[-1] != other[-1]:
                    continue
                if not other or (role == named and path == other):
                    if all(separate(f, field) for f in wanted):
                        continue
        result.append(row)
    return result


def read(post, question, index, receipts, *, complete=False, trial=None):
    start = perf_counter()
    if complete:
        ids, reasons = tuple(p for p, _ in receipts), {}
    else:
        ids, reasons = index.select(question, receipts)
    before = perf_counter()
    data = post('/trial/read', {'receipts': receipts, 'selected': ids})
    after = perf_counter()
    rows = old.verified_rows(data, ids, len(receipts))
    keep = exhaustive(question, rows) if complete else rows
    allowed = tuple(r['id'] for r in keep)
    assertion = None if old.objection(question, rows) else delivery.confirm(question, keep, list(allowed), trial=trial)
    elapsed = perf_counter() - start
    stats = dict(ms=elapsed * 1000, vaultMs=(after - before) * 1000, routeMs=(before - start) * 1000,
                 opened=data['opened'], available=len(receipts), bytes=sum(len(r['text'].encode()) for r in rows),
                 name=reasons.get('name', 0), field=reasons.get('field', 0), both=reasons.get('both', 0))
    if stats['opened'] + sum(reasons.values()) != len(receipts):
        raise ValueError('unaccounted body')
    return assertion, allowed, rows, stats


def record(post, index, receipts, prompt, reply):
    data = post('/record-turn', dict(session_id='synthetic', turn_id=f'pair-{len(receipts)}',
                                    model='offline', prompt=prompt, reply=reply))
    if data.get('written') != 'new':
        raise ValueError('unconfirmed turn')
    pair = data['prompt_id'], data['reply_id']
    start = perf_counter()
    index.record(pair, prompt)
    receipts.append(pair)
    return data, (perf_counter() - start) * 1000


def session(post, prompts):
    """Run before reading keys. The old policy uses the same complete cut."""
    receipts, index, probes = [], Index(), {}
    append = 0
    for i, prompt in enumerate(prompts):
        if prompt.endswith('?'):
            order = ('complete', 'early') if len(probes) % 2 == 0 else ('early', 'complete')
            outputs = {mode: read(post, prompt, index, receipts, complete=mode == 'complete') for mode in order}
            assertion, retained, rows, _ = outputs['complete']
            if outputs['early'][:2] != (assertion, retained):
                raise ValueError(f'early read disagrees at {i}')
            positions = {p: j for j, (p, _) in enumerate(receipts)}
            for output in outputs.values():
                if any(r['text'] != prompts[positions[r['id']]] for r in output[2]):
                    raise ValueError(f'source mismatch at {i}')
            if assertion:
                ev = assertion['evidence']
                original = prompts[positions[ev['id']]]
                if original[ev['start']:ev['end']] != ev['quote'] or ev['quote'] != assertion['value']:
                    raise ValueError(f'wrong span at {i}')
            prior_rows = old.exhaustive(prompt, rows)
            prior_ids = index.read(prompt, receipts)
            if prior_ids != tuple(r['id'] for r in prior_rows):
                raise ValueError('prior policy mismatch')
            prior = None if old.objection(prompt, rows) else old.check(prompt, prior_rows, list(prior_ids))
            probes[i] = (prior, len(prior_ids), assertion, {name:out[3] for name, out in outputs.items()})
        _, cost = record(post, index, receipts, prompt, 'Recorded.')
        append += cost
    post('/end-session', dict(session_id='synthetic'))
    return probes, [p for p, _ in receipts], append


def _summarize(rows, append):
    output = {k:sum(row[k] for row in rows) for k in ('available','opened','bytes','field','name','both')}
    for name in ('ms','vaultMs','routeMs'):
        values = sorted(r[name] for r in rows)
        output[name] = [round(values[math.ceil(len(values)*q)-1], 3) for q in (.5, .95)]
    output['appendMs'] = round(append, 3)
    output['totalMs'] = round(append + sum(r['ms'] for r in rows), 3)
    return output


def run(executable, histories, *, receipts_log=None):
    timings = {'early':[], 'complete':[]}
    examples, cases, answers = [], [], []
    append = prior_count = turns = 0
    for prompts, keys in histories:
        with old.vault(executable) as post:
            results, ids, elapsed = session(post, prompts)
        if receipts_log is not None:
            receipts_log.append(ids)
        if set(results) != set(keys):
            raise ValueError('missing probe')
        turns += len(ids)
        append += elapsed
        for i,(prior, count, assertion, costs) in results.items():
            prior_count += count
            key = keys[i]
            source = key['citation']
            if source is not None and not 0 <= source < i:
                raise ValueError('invalid key')
            expected = {**key, 'citation':ids[source] if source is not None else None}
            cases.append(dict(question=prompts[i], assertion=assertion))
            answers.append(dict(answer=key['answer'], citation=expected['citation']))
            packet = (assertion['evidence']['id'], assertion['value']) if assertion else None
            examples.append((dict(prior=prior, early=packet, complete=packet), expected))
            for mode in timings:
                timings[mode].append(costs[mode])
    report = old.summarize(examples)
    report['prior']['selected'] = prior_count
    for mode,rows in timings.items():
        report[mode].update(_summarize(rows, append if mode == 'early' else 0))
    report['turns'] = turns
    return report, cases, answers
