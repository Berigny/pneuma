const attributeName = /^[a-z][a-z0-9]{0,31}$/;
const declarationKey = /^[a-z][a-z0-9-]{0,31}$/;
const subjectName = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const unnamed = new Set(['it', 'this', 'that', 'these', 'those', 'my', 'our', 'your', 'his', 'her', 'their',
  'theirs', 'hers', 'ours', 'yours', 'mine', 'its', 'he', 'she', 'they', 'them', 'we', 'us', 'i', 'me', 'you', 'him']);
const maxHops = 4;

const named = text => typeof text === 'string' && text.length <= 32
  && /^[\x20-\x7e]+$/.test(text) && subjectName.test(text.toLowerCase()) && !unnamed.has(text.toLowerCase());
const present = text => typeof text === 'string' && text.trim().length > 0;
const refuse = reason => ({ rows: [], reason });

function question(query) {
  if (typeof query !== 'string') return null;
  const text = query.trim().replace(/^find +memory +/i, '').replace(/\?$/, '').trimEnd();
  // A personal slot must be named literally. No domain vocabulary,
  // synonyms or guesses from the value are needed to locate it.
  const personal = /^what is my ([a-z][a-z0-9 -]*)$/i.exec(text)
    ?? /^what ([a-z][a-z0-9 -]*) do i use$/i.exec(text);
  if (personal) {
    const words = personal[1].toLowerCase().split(/ +/);
    const slot = words.join('-');
    if (!named(slot) || words.some(w => unnamed.has(w) || ['and','or','of'].includes(w))) {
      return { reason: 'unsupported-scope' };
    }
    return { slot };
  }
  const of = /^what is (?:the )?([a-z][a-z0-9]*) of (.+)$/i.exec(text);
  const possessive = of ? null : /^what is (.+)['’]s ([a-z][a-z0-9]*)$/i.exec(text);
  const short = /^what ([a-z][a-z0-9]*) is (.+)$/i.exec(text);
  const match = possessive || of || short;
  if (!match) return null;
  const attribute = (possessive ? match[2] : match[1]).toLowerCase();
  const phrase = possessive ? match[1] : match[2];
  const parts = phrase.split(/ +of +/i).map(part => part.replace(/^the +/i, ''));
  if (parts.length > maxHops + 1) return { reason: 'too-deep' };

  // "Badge holder" is shorthand for "holder of the badge". A literal
  // multi-part subject uses a hyphenated name.
  const shorthand = parts.length === 1 && /^(\S+) +(\S+)$/.exec(parts[0]);
  const [subject, ...roles] = shorthand ? shorthand.slice(1) : parts.reverse();
  if (!named(subject) || !attributeName.test(attribute)
    || roles.some(role => !/^[a-z][a-z0-9]{0,31}$/i.test(role))) {
    return { reason: 'unsupported-scope' };
  }
  return { subject: subject.toLowerCase(), roles: roles.map(role => role.toLowerCase()), attribute, shorthand: Boolean(shorthand) };
}

function index(anchors) {
  const bySlot = new Map();
  const identities = new Set();
  const duplicates = new Set();
  for (const row of anchors) {
    if (row?.support !== 'owner-declaration') continue;
    const { kind, key, record_id: id } = row;
    if (identities.has(id)) duplicates.add(id);
    identities.add(id);
    if (!['fact', 'relationship', 'preference'].includes(kind) || typeof key !== 'string' || !declarationKey.test(key)) continue;
    const slot = kind + ':' + key;
    if (bySlot.has(slot)) bySlot.set(slot, null);
    else bySlot.set(slot, row);
  }
  return { bySlot, duplicates };
}

function checked(row, duplicates) {
  return row && present(row.record_id) && present(row.source_id)
    && present(row.value) && !duplicates.has(row.record_id);
}

// Anchors and focus come from the same checked, current session read.
// A posting can seed a walk. Only declared links and facts can complete it.
export function subjectFocus(query, anchors, focus) {
  const request = question(query);
  if (!request) return null;
  if (request.reason) return refuse(request.reason);
  if (!Array.isArray(anchors) || !Array.isArray(focus)) return refuse('missing-seed');

  const { subject, roles, attribute, shorthand } = request;
  const { bySlot, duplicates } = index(anchors);
  if (request.slot) {
    const rows = ['fact', 'preference'].map(kind => bySlot.get(kind + ':' + request.slot))
      .filter(row => row !== undefined);
    if (rows.length !== 1 || !checked(rows[0], duplicates)) return refuse('unresolved-slot');
    if (!focus.includes(rows[0].record_id)) return refuse('missing-seed');
    return { rows, reason: 'resolved' };
  }
  if (shorthand && bySlot.has('fact:' + subject + '-' + roles[0] + '-' + attribute)) {
    return refuse('ambiguous-subject');
  }

  const visited = new Set([subject]);
  const rows = [];
  let current = subject;
  for (const role of roles) {
    const row = bySlot.get('relationship:' + current + '-' + role);
    if (row === undefined) return refuse('missing-link');
    if (row === null) return refuse('ambiguous-link');
    if (!checked(row, duplicates) || !named(row.value)) return refuse('invalid-link');
    if (!rows.length && !focus.includes(row.record_id)) return refuse('missing-seed');
    current = row.value.toLowerCase();
    if (visited.has(current)) return refuse('cycle');
    visited.add(current);
    rows.push(row);
  }

  const row = bySlot.get('fact:' + current + '-' + attribute);
  if (row === undefined) return refuse('missing-attribute');
  if (row === null) return refuse('ambiguous-attribute');
  if (!checked(row, duplicates)) return refuse('invalid-attribute');
  if (!rows.length && !focus.includes(row.record_id)) return refuse('missing-seed');
  rows.push(row);
  return { rows, reason: 'resolved' };
}
