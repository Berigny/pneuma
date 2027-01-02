import { Buffer } from 'node:buffer';

const VERSION = 'project-brief/1';
const ID = /^[a-z][a-z0-9-]{0,31}$/u;
const COMMIT = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/u;
const RECORD = /^sha256:[0-9a-f]{64}$/u;
const FIELDS = ['id', 'kind', 'text', 'commit', 'source', 'recordId', 'sourceId'];
const SECTIONS = [
  ['decisions', 'Decisions'],
  ['open', 'Open work and commitments'],
  ['conflicts', 'Unresolved conflicts'],
];
const REASONS = ['invalid', 'duplicate', 'stale', 'budget'];
const SOURCE_BYTES = 256;
const UNSAFE_TEXT = /[\p{Cc}\p{Bidi_Control}\p{Cs}\p{Zl}\p{Zp}]/u;
const FORMAT_CONTROL = /\p{Cf}/u;
const EXTERNAL_REF = /:\/\/|\b(?:https?|file|data|mailto|ssh|ftp):|\bwww\.|[^\s@]+@[^\s@]+\.[^\s@]+/iu;
const OUTSIDE_PATH = /(?:^|[^\p{L}\p{N}._\\/-])(?:[\\/]|[a-z]:|~[\\/])|(?:^|[^\p{L}\p{N}._-])\.\.(?:$|[^\p{L}\p{N}._-])|%[0-9a-f]{2}/iu;
const SECRET_REF = /\b(?:bearer\s+\S|(?:password|passphrase|token|secret|credential|api[ _-]?key)\s*(?:[:=]|\bis\b)|[a-z0-9_-]{32,}\b)/iu;

function bytes(value) {
  return Buffer.byteLength(value, 'utf8');
}

function record(value) {
  if (!value || typeof value !== 'object') return false;
  const proto = Object.getPrototypeOf(value);
  return proto === Object.prototype || proto === null;
}

function matches(value, pattern) {
  return typeof value === 'string' && value === value.trim() && pattern.test(value);
}

function sectionOf(kind) {
  switch (kind) {
    case 'decision': return 'decisions';
    case 'commitment':
    case 'work': return 'open';
    case 'conflict': return 'conflicts';
    default: return undefined;
  }
}

export function sourceReference(value) {
  if (typeof value !== 'string' || !value || value !== value.trim()
    || bytes(value) > SOURCE_BYTES || UNSAFE_TEXT.test(value) || FORMAT_CONTROL.test(value)) return false;
  const normalized = value.normalize('NFKC');
  return !EXTERNAL_REF.test(normalized) && !OUTSIDE_PATH.test(normalized)
    && !SECRET_REF.test(normalized);
}

function checkedItem(item) {
  if (!record(item)) return null;
  const fields = Object.hasOwn(item, 'previous') ? [...FIELDS, 'previous'] : FIELDS;
  const properties = Object.getOwnPropertyDescriptors(item);
  if (Reflect.ownKeys(properties).length !== fields.length
    || !fields.every((field) => Object.hasOwn(properties, field) && properties[field].enumerable
      && Object.hasOwn(properties[field], 'value'))) {
    return null;
  }
  const { id, kind, text, commit, source, recordId, sourceId, previous } = item;
  if (!matches(id, ID) || !sectionOf(kind) || typeof text !== 'string' || !text.trim()
    || UNSAFE_TEXT.test(text.replace(/[\r\n\t]/gu, '')) || !matches(commit, COMMIT)
    || !sourceReference(source) || !matches(recordId, RECORD) || !matches(sourceId, RECORD)) {
    return null;
  }
  const copy = { id, kind, text, commit, source, recordId, sourceId };
  if (fields.length > FIELDS.length) {
    if (!matches(previous, RECORD) || previous === recordId) return null;
    copy.previous = previous;
  }
  return copy;
}

function budgetLimit(maxBytes) {
  if (!Number.isSafeInteger(maxBytes) || maxBytes < 0) {
    throw new RangeError('Invalid project brief byte limit');
  }
}

// This is the private review artifact. Authority for an inference request is
// checked by the host separately. In particular, it must never send this artifact.
export function projectBrief(items, options) {
  if (!Array.isArray(items) || !record(options) || !matches(options.commit, COMMIT)
    || !Array.isArray(options.staleIds)) throw new TypeError('Invalid project brief input');
  const { commit, staleIds, maxBytes } = options;
  budgetLimit(maxBytes);
  const stale = new Set();
  for (const id of staleIds) {
    if (!matches(id, ID)) throw new TypeError('Invalid stale item identifier');
    stale.add(id);
  }
  const brief = {
    version: VERSION, commit, release: 'local-only', inference: false, sourceStatus: 'link-only',
    decisions: [], open: [], conflicts: [], omitted: { invalid: 0, duplicate: 0, stale: 0, budget: 0 },
  };
  const counts = new Map();
  for (const item of items) {
    if (!record(item)) continue;
    const id = Object.getOwnPropertyDescriptor(item, 'id')?.value;
    if (matches(id, ID)) counts.set(id, (counts.get(id) || 0) + 1);
  }
  const eligible = [];
  for (const candidate of items) {
    const item = checkedItem(candidate);
    if (!item) brief.omitted.invalid++;
    else if (counts.get(item.id) > 1) brief.omitted.duplicate++;
    else if (stale.has(item.id)) brief.omitted.stale++;
    else eligible.push(item);
  }
  eligible.sort((a, b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
  brief.omitted.budget = eligible.length;
  // Count each JSON row once, including escaping and any comma. Only
  // the decimal width of the remaining budget count changes in the header.
  let used = bytes(JSON.stringify(brief));
  if (used > maxBytes) throw new RangeError('Project brief metadata exceeds byte limit');
  for (const [key] of SECTIONS) {
    for (const item of eligible) {
      if (sectionOf(item.kind) !== key) continue;
      const remaining = brief.omitted.budget;
      const next = used + bytes(JSON.stringify(item)) + (brief[key].length ? 1 : 0)
        + String(remaining - 1).length - String(remaining).length;
      if (next > maxBytes) continue;
      brief[key].push(item);
      brief.omitted.budget--;
      used = next;
    }
  }
  return brief;
}

// Inline code makes links, HTML and Markdown punctuation inert. The delimiter
// is longer than every run inside the value and the row always starts with a label.
function literal(text) {
  const oneLine = text.replace(/\r\n|[\r\n]/gu, ' ↵ ').replace(/\t/gu, ' ⇥ ');
  let longest = 0;
  for (const match of oneLine.matchAll(/\x60+/gu)) longest = Math.max(longest, match[0].length);
  const fence = String.fromCharCode(96).repeat(longest + 1);
  return fence + ' ' + oneLine + ' ' + fence;
}

export function projectMarkdown(brief, maxBytes) {
  budgetLimit(maxBytes);
  if (!record(brief) || brief.version !== VERSION || !matches(brief.commit, COMMIT)
    || brief.release !== 'local-only' || brief.inference !== false || brief.sourceStatus !== 'link-only'
    || !record(brief.omitted)
    || !REASONS.every((key) => Number.isSafeInteger(brief.omitted[key]) && brief.omitted[key] >= 0)) {
    throw new TypeError('Invalid project brief');
  }
  const sections = new Map();
  const ids = new Set();
  for (const [key, title] of SECTIONS) {
    if (!Array.isArray(brief[key])) throw new TypeError('Invalid project brief section');
    const entries = [];
    sections.set(key, { title, entries, shown: [] });
    for (const input of brief[key]) {
      const item = checkedItem(input);
      if (!item || sectionOf(item.kind) !== key || ids.has(item.id)) {
        throw new TypeError('Invalid project brief item');
      }
      ids.add(item.id);
      entries.push(item);
    }
  }

  const header = '# Project handoff\n\nCommit ' + literal(brief.commit)
    + '\n\nLocal review only. Source references have no independent verification.\n';
  let hidden = ids.size;
  const footer = () => '\nOmitted from brief — invalid ' + brief.omitted.invalid
    + ', duplicate ' + brief.omitted.duplicate + ', stale ' + brief.omitted.stale
    + ', budget ' + brief.omitted.budget + '. Omitted from Markdown — ' + hidden + '.\n';
  let used = bytes(header);
  if (used + bytes(footer()) > maxBytes) {
    const fallback = 'Project handoff exceeds the Markdown byte limit.\n';
    return bytes(fallback) <= maxBytes ? fallback : '';
  }
  for (const { title, entries, shown } of sections.values()) {
    const heading = '\n## ' + title + '\n\n';
    for (const item of entries) {
      const row = '- ' + literal(item.id) + ' (' + item.kind + ') ' + literal(item.text)
        + '\n  Source ' + literal(item.source) + ' at ' + literal(item.commit)
        + (item.previous ? '\n  Corrects ' + literal(item.previous) : '') + '\n';
      const size = bytes(row) + (shown.length === 0 ? bytes(heading) : 0);
      hidden--;
      if (used + size + bytes(footer()) <= maxBytes) {
        if (shown.length === 0) shown.push(heading);
        shown.push(row);
        used += size;
      } else {
        hidden++;
      }
    }
  }
  return header + Array.from(sections.values(), ({ shown }) => shown.join('')).join('') + footer();
}
