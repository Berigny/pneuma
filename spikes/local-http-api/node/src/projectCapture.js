import { Buffer } from 'node:buffer';
import { randomUUID } from 'node:crypto';

const kinds = new Map([
  ['decision', 'fact'], ['conflict', 'fact'], ['commitment', 'commitment'], ['work', 'work'],
]);
const inputFields = new Map([
  ['record', ['action', 'kind', 'text', 'source']],
  ['correct', ['action', 'id', 'text', 'source']],
  ['complete', ['action', 'id']],
  ['withdraw', ['action', 'id']],
]);
const itemFields = ['id', 'kind', 'text', 'commit', 'source', 'recordId', 'sourceId'];
const payloadFields = ['kind', 'text', 'commit', 'source'];
const anchorFields = ['kind', 'key', 'value', 'record_id', 'source_id', 'support'];
const identifier = /^[a-z][a-z0-9-]{0,31}$/u;
const commitHash = /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/u;
const recordHash = /^sha256:[a-f0-9]{64}$/u;
const unsafe = /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}]/u;
const links = /\b(?:[a-z][a-z0-9+.-]*:\/\/|(?:https?|file|ftp|ssh|git|mailto|data):\S|www\.)/iu;
const outsidePaths = /(?:^|[\s([{"'<>=:#,;|])(?:\/|~\/|[a-z]:\S)|(?:^|[/\s([{"'<=:#,;])\.\.(?=$|[/\s)\]}"':,;])/iu;
const credentials = /\b(?:bearer\s+\S+|(?:api[-_ ]?key|token|secret|password|credential)\s*[:=]\s*\S+|(?:sk|api|key|token|secret)[-_][\w-]{12,}|[a-f0-9]{32,}|[a-z0-9_-]{40,}|eyJ[\w-]+\.[\w-]+\.[\w-]+)\b|-----BEGIN [A-Z ]*PRIVATE KEY-----/iu;
const sourceBytes = 160;
const valueBytes = 512;

function invalid() {
  return new TypeError('Invalid project capture data');
}

function hasFields(object, required, optional) {
  if (!object || typeof object !== 'object') return false;
  const prototype = Object.getPrototypeOf(object);
  if (prototype !== Object.prototype && prototype !== null) return false;
  const fields = optional && Object.hasOwn(object, optional) ? [...required, optional] : required;
  return Reflect.ownKeys(object).length === fields.length && fields.every(field => {
    const descriptor = Object.getOwnPropertyDescriptor(object, field);
    return descriptor?.enumerable && Object.hasOwn(descriptor, 'value');
  });
}

function singleLine(value) {
  return typeof value === 'string' && value.length > 0
    && value.trim() === value && !unsafe.test(value);
}

function matches(pattern, value) {
  return singleLine(value) && pattern.test(value);
}

function validSource(source) {
  if (!singleLine(source) || Buffer.byteLength(source, 'utf8') > sourceBytes) return false;
  // The reference is displayed as text. Screen obvious links, paths and
  // credentials without reading the filesystem or interpreting the reference.
  const plain = source.normalize('NFKC').replaceAll('\\', '/');
  return !unsafe.test(plain) && !links.test(plain)
    && !outsidePaths.test(plain) && !credentials.test(plain);
}

function encodePayload(item) {
  const { kind, text, commit, source, previous } = item;
  if (!kinds.has(kind) || !singleLine(text) || !matches(commitHash, commit) || !validSource(source)) {
    throw invalid();
  }
  const payload = { kind, text, commit, source };
  if (Object.hasOwn(item, 'previous')) {
    if (!matches(recordHash, previous)) throw invalid();
    payload.previous = previous;
  }
  const value = JSON.stringify(payload);
  if (Buffer.byteLength(value, 'utf8') > valueBytes) throw invalid();
  return value;
}

function indexItems(items) {
  if (!Array.isArray(items)) throw invalid();
  const byId = new Map();
  const records = new Set();
  const sources = new Set();
  for (let i = 0; i < items.length; i++) {
    if (!Object.hasOwn(items, i)) throw invalid();
    const item = items[i];
    if (!hasFields(item, itemFields, 'previous') || !matches(identifier, item.id)
        || !matches(recordHash, item.recordId) || !matches(recordHash, item.sourceId)
        || item.previous === item.recordId || byId.has(item.id)
        || records.has(item.recordId) || sources.has(item.sourceId)) {
      throw invalid();
    }
    encodePayload(item);
    byId.set(item.id, item);
    records.add(item.recordId);
    sources.add(item.sourceId);
  }
  return byId;
}

// The caller supplies the current project view and the repository commit.
// The bridge binds the resulting write to the verified read position.
export function prepareCapture(input, items, commit) {
  const action = input && Object.getOwnPropertyDescriptor(input, 'action')?.value;
  const fields = inputFields.get(action);
  if (!fields || !hasFields(input, fields) || !matches(commitHash, commit)) throw invalid();
  const byId = indexItems(items);

  if (action === 'record') {
    const value = encodePayload({ kind: input.kind, text: input.text, commit, source: input.source });
    let key;
    do {
      key = 'p' + randomUUID().replaceAll('-', '').slice(0, 31);
    } while (byId.has(key));
    return { operation: 'remember', kind: kinds.get(input.kind), key, value };
  }

  if (!matches(identifier, input.id)) throw invalid();
  const current = byId.get(input.id);
  if (!current) throw invalid();
  const kind = kinds.get(current.kind);
  if (action === 'correct') {
    const value = encodePayload({
      kind: current.kind, text: input.text, commit, source: input.source, previous: current.recordId,
    });
    return { operation: action, kind, key: current.id, value };
  }
  if (action === 'complete' && current.kind !== 'work' && current.kind !== 'commitment') {
    throw invalid();
  }
  return { operation: action, kind, key: current.id };
}

export function decodeItems(anchors) {
  if (!Array.isArray(anchors)) throw invalid();
  const items = [];
  for (let i = 0; i < anchors.length; i++) {
    if (!Object.hasOwn(anchors, i)) throw invalid();
    const anchor = anchors[i];
    if (!hasFields(anchor, anchorFields) || anchor.support !== 'owner-declaration'
        || !singleLine(anchor.value) || Buffer.byteLength(anchor.value, 'utf8') > valueBytes) {
      throw invalid();
    }

    let payload;
    try {
      payload = JSON.parse(anchor.value);
    } catch {
      throw invalid();
    }
    // In a flat JSON object, only colons outside strings separate fields.
    // A larger count exposes duplicate names discarded by JSON.parse.
    const separators = anchor.value.match(/"(?:[^"\\]|\\.)*"|:/gu)?.filter(token => token === ':');
    if (!hasFields(payload, payloadFields, 'previous') || separators?.length !== Object.keys(payload).length
        || kinds.get(payload.kind) !== anchor.kind) {
      throw invalid();
    }
    items.push({
      id: anchor.key, ...payload, recordId: anchor.record_id, sourceId: anchor.source_id,
    });
  }
  indexItems(items);
  return items;
}
