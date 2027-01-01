// A declaration proposal carries only text from a recognised declaration form.
// The caller is responsible for authorisation and any later write.

const COLOUR = /^(?:(?:dark|light|pale|deep) )?(?:black|blue|brown|green|grey|gray|orange|pink|purple|red|teal|violet|white|yellow|amber|gold|indigo|olive|silver)$/i;
const DISPLAY_MODE = /^(?:dark|light|high contrast) mode$/i;
const PAPER_SIZE = /^(?:a4|a5|letter|legal)$/i;
const COUNT = /^(?:0|[1-9][0-9]{0,3})$/;
const FIELDS = new Map([
  ['preferred ink', ['preference', 'ink', COLOUR]],
  ['preferred display mode', ['preference', 'display-mode', DISPLAY_MODE]],
  ['preferred paper size', ['preference', 'paper-size', PAPER_SIZE]],
  ['badge colour', ['fact', 'badge-colour', COLOUR]],
  ['badge color', ['fact', 'badge-colour', COLOUR]],
  ['label colour', ['fact', 'label-colour', COLOUR]],
  ['label color', ['fact', 'label-colour', COLOUR]],
  ['page count', ['fact', 'page-count', COUNT]],
]);

const OBJECT = '(?:(?:the|my|a) )?(?:(?:draft|final|monthly|quarterly|weekly|sample) )?'
  + '(?:checklist|drawing|form|inventory|minutes|notes|package|report|sample|sketch|summary)';
const WORK = new RegExp('^' + OBJECT + '$', 'i');
const COMMITMENT = new RegExp(
  '^(?:bring|check|collect|deliver|file|inspect|pack|prepare|read|return|review|send|submit|update|write) ' + OBJECT + '$', 'i',
);
const NON_NAME = /^(?:anonymous|anybody|anyone|confidential|everyone|maybe|nobody|none|pending|private|somebody|someone|unassigned|unknown|unsettled)$/i;

function fieldProposal(operation, label, value) {
  const field = FIELDS.get(label.toLowerCase());
  if (!field) return null;
  const [kind, key, accepts] = field;
  return accepts.test(value) ? { operation, kind, key, value } : null;
}

function taskProposal(operation, kind, phrase) {
  const accepts = kind === 'commitment' ? COMMITMENT : WORK;
  if (!accepts.test(phrase)) return null;
  const key = phrase.toLowerCase().replaceAll(' ', '-');
  if (key.length > 32) return null;
  return operation === 'remember' ? { operation, kind, key, value: phrase } : { operation, kind, key };
}

function proposeOriginal(statement) {
  let match = /^I (now )?prefer (.+)$/i.exec(statement);
  if (match) {
    const operation = match[1] ? 'correct' : 'remember';
    const value = match[2];
    if (DISPLAY_MODE.test(value)) return { operation, kind: 'preference', key: 'display-mode', value };
    const ink = /^(.+) ink$/i.exec(value);
    return ink ? fieldProposal(operation, 'preferred ink', ink[1]) : null;
  }

  match = /^My (.+?) is (now )?(.+)$/i.exec(statement);
  if (match) return fieldProposal(match[2] ? 'correct' : 'remember', match[1], match[3]);
  match = /^I (?:correct|changed) my (.+?) to (.+)$/i.exec(statement);
  if (match) return fieldProposal('correct', match[1], match[2]);

  match = /^I (now )?name (\S+) as my (reviewer|collaborator)$/i.exec(statement);
  if (match) {
    const [, change, value, role] = match;
    if (!/^[A-Z][a-z]{1,23}$/.test(value) || NON_NAME.test(value)) return null;
    return { operation: change ? 'correct' : 'remember', kind: 'relationship', key: role.toLowerCase(), value };
  }

  match = /^I will (.+)$/i.exec(statement);
  if (match) return taskProposal('remember', 'commitment', match[1]);
  match = /^I am working on (.+)$/i.exec(statement);
  if (match) return taskProposal('remember', 'work', match[1]);
  match = /^I (withdraw|completed|finished) my (commitment to|work on) (.+)$/i.exec(statement);
  if (match) {
    const operation = match[1].toLowerCase() === 'withdraw' ? 'withdraw' : 'complete';
    const kind = match[2].toLowerCase() === 'commitment to' ? 'commitment' : 'work';
    return taskProposal(operation, kind, match[3]);
  }

  match = /^I withdraw my (preference for|fact about) (.+)$/i.exec(statement);
  if (match) {
    const preference = match[1].toLowerCase() === 'preference for';
    const field = FIELDS.get((preference ? 'preferred ' : '') + match[2].toLowerCase());
    if (!field || field[0] !== (preference ? 'preference' : 'fact')) return null;
    return { operation: 'withdraw', kind: field[0], key: field[1] };
  }
  match = /^I withdraw my (reviewer|collaborator) declaration$/i.exec(statement);
  if (match) return { operation: 'withdraw', kind: 'relationship', key: match[1].toLowerCase() };

  return null;
}

const KEY = '[a-zA-Z][a-zA-Z0-9-]{0,31}';
const NAME = '\\p{Lu}[\\p{L}\\p{M}0-9]*(?:[- ]\\p{Lu}[\\p{L}\\p{M}0-9]*)?';
const OBJECT_NAME = new RegExp('^' + NAME + '$', 'u');
const PAIR = new RegExp('^(' + NAME + ') paired with (' + NAME + ')$', 'u');
const WORD = '[\\p{L}\\p{N}][\\p{L}\\p{M}\\p{N}]*(?:-[\\p{L}\\p{N}][\\p{L}\\p{M}\\p{N}]*)*';
const PHRASE = new RegExp('^' + WORD + '(?: ' + WORD + '){0,5}$', 'u');
const UNRESOLVED = /\b(?:and|or|nor|either|if|unless|when|while|until|before|after|but|because|per|according|apparently|perhaps|maybe|probably|possibly|potentially|conceivably|kinda|sorta|arguably|tentatively|usually|sometimes|occasionally|generally|mostly|typically|historically|initially|formerly|recently|currently|also|not|never|no|might|could|would|should|must|said|says|reported|quoted|seems|think|guess|suspect|believe|unsure|uncertain|undecided|unknown|unconfirmed|unresolved|allegedly|supposedly|approximately|around|roughly|almost|nearly|about|estimated|used to|instead|is|are|was|were|has|have|had|am|do|does|did|will|can|to|for|of|on|in|at|with|without|over|under|then|i|you|he|she|we|they|it|my|your|his|her|our|their|its|this|that|these|those|something|anything|nothing|whatever|wherever|whoever|there|here)\b/i;
const ACTION = /^(?:assemble|baste|bring|check|clean|collect|compare|count|deliver|draft|file|fit|inspect|label|measure|pack|paint|prepare|print|read|record|repair|return|review|send|sort|submit|test|trim|update|wrap|write) (.+?)(?: (before|after) (.+))?$/i;
function quantity(units) {
  return new RegExp('^(?:0|[1-9][0-9]{0,8})(?:\\.[0-9]{1,6})? (?:' + units + ')$');
}

const PROPERTY_TYPES = [
  [/\b(?:length|width|height|depth|diameter|radius|thickness|distance|clearance|spacing)$/i, quantity('mm|cm|m|km|in|ft')],
  [/\b(?:capacity|volume)$/i, quantity('ml|mL|l|L|litres?|liters?')],
  [/\b(?:weight|mass)$/i, quantity('g|kg|oz|lb')],
  [/\b(?:temperature)$/i, quantity('°C|°F')],
  [/\b(?:duration|delay|latency)$/i, quantity('ms|s|min|h')],
  [/\b(?:time)$/i, /^(?:[01][0-9]|2[0-3]):[0-5][0-9]$/],
  [/\b(?:count)$/i, COUNT],
  [/\b(?:colour|color|finish|material|shape)$/i, PHRASE],
  [/\b(?:text|wording|inscription)$/i, null],
];

function slot(phrase) {
  const key = phrase.toLowerCase().replaceAll(' ', '-');
  return /^[a-z][a-z0-9-]{0,31}$/.test(key) ? key : null;
}

function simplePhrase(text) {
  return PHRASE.test(text) && !UNRESOLVED.test(text) && !/\bonly\b/i.test(text);
}

function preference(operation, subject, value) {
  subject = subject.replace(/^(?:the|a|an) /i, '');
  const key = simplePhrase(subject) && slot(subject);
  if (!key || (value !== undefined && !simplePhrase(value))) return null;
  return value === undefined
    ? { operation, kind: 'preference', key }
    : { operation, kind: 'preference', key, value };
}

function preferFinish(scope, property, value) {
  scope = scope.replace(/^(?:the|a|an) /i, '');
  // Common plural inventory nouns identify a scope, not a different slot.
  scope = scope.replace(/\b([a-z]{3,})(?<![siu])s$/i, '$1');
  return preference('remember', scope + ' ' + property, value);
}

function fact(operation, object, property, value, verb = 'is') {
  if (!OBJECT_NAME.test(object) || !simplePhrase(object) || NON_NAME.test(object) || !simplePhrase(property)) return null;
  const type = PROPERTY_TYPES.find(([pattern]) => pattern.test(property));
  const key = slot(object + ' ' + property.replace(/\bcolor$/i, 'colour'));
  if (!key || !type) return null;
  if (operation === 'withdraw') return { operation, kind: 'fact', key };

  const [, format] = type;
  if (format === null) {
    const quoted = /^(?:"([^"]+)"|“([^”]+)”)$/u.exec(value);
    value = quoted?.[1] ?? quoted?.[2];
    if (!value || !PHRASE.test(value) || UNRESOLVED.test(value)) return null;
  } else if (verb.toLowerCase() === 'reads' || !format.test(value) || (format === PHRASE && !simplePhrase(value))) {
    return null;
  }
  return { operation, kind: 'fact', key, value };
}

function namedTask(operation, kind, name, value) {
  const key = slot(name);
  if (!key) return null;
  if (value === undefined) return { operation, kind, key };
  const parts = ACTION.exec(value);
  if (!parts || !simplePhrase(parts[1]) || (parts[3] && !simplePhrase(parts[3]))) return null;
  return { operation, kind, key, value };
}

function proposeScoped(statement) {
  let match = /^I (now )?prefer (.+) for (.+)$/i.exec(statement);
  if (match) return preference(match[1] ? 'correct' : 'remember', match[3], match[2]);
  match = /^For (.+), (?:I (now )?prefer|I(?: would|['’]d) rather have) (.+)$/i.exec(statement);
  if (match) return preference(match[2] ? 'correct' : 'remember', match[1], match[3]);

  match = /^My preference for (.+?) is (.+)$/i.exec(statement);
  if (match) return preference('remember', match[1], match[2]);
  match = /^My go-to (finish|colour|color|material|style|size|format) for (.+?) is (.+)$/i.exec(statement);
  if (match) return preferFinish(match[2], match[1], match[3]);

  match = /^(?:Please )?(?:correct my|I(?: am|['’]m) correcting my) (.+?) preference(?: from (.+?))? to (.+)$/i.exec(statement);
  if (match) return (!match[2] || simplePhrase(match[2])) ? preference('correct', match[1], match[3]) : null;
  match = /^(?:Please |I )?withdraw my preference(?: entry)? for (.+)$/i.exec(statement);
  if (match) return preference('withdraw', match[1]);

  match = /^The (.+?) (?:on|of|for) (.+?) (is|reads) (.+)$/i.exec(statement);
  if (match) return fact('remember', match[2], match[1], match[4], match[3]);
  match = /^(.+?)['’]s (.+?) (is|reads) (.+)$/i.exec(statement);
  if (match) return fact('remember', match[1], match[2], match[4], match[3]);
  match = /^I measured (.+?)['’]s (.+?) at (.+)$/i.exec(statement);
  if (match) return fact('remember', match[1], match[2], match[3]);
  match = /^I measured the (.+?) (?:on|of|for) (.+?) at (.+)$/i.exec(statement);
  if (match) return fact('remember', match[2], match[1], match[3]);
  match = /^(?:Please )?correct the (.+?) (?:on|of|for) (.+?) to (.+)$/i.exec(statement);
  if (match) return fact('correct', match[2], match[1], match[3]);
  match = /^(?:Please )?remove the (.+?) fact for (.+?) from my declarations$/i.exec(statement);
  if (match) return fact('withdraw', match[2], match[1]);

  match = /^I (?:commit|promise) to (.+?)(?:, under |\. The commitment is )([a-z][a-z0-9-]{0,31})$/i.exec(statement);
  if (match) return namedTask('remember', 'commitment', match[2], match[1]);
  match = new RegExp('^My commitment for (' + KEY + ') is to (.+)$', 'i').exec(statement);
  if (match) return namedTask('remember', 'commitment', match[1], match[2]);
  match = new RegExp('^(?:Please )?(?:update|correct) my (' + KEY + ') (commitment|work item) to (.+)$', 'i').exec(statement);
  if (match) return namedTask('correct', match[2].toLowerCase() === 'commitment' ? 'commitment' : 'work', match[1], match[3]);
  match = new RegExp('^(?:Please )?(?:add|put) (' + KEY + ') (?:to|on) my work list: (.+)$', 'i').exec(statement);
  if (match) return namedTask('remember', 'work', match[1], match[2]);
  match = new RegExp('^I (finished|completed|withdraw) (?:the|my) (' + KEY + ') (commitment|work item)$', 'i').exec(statement);
  if (match) return namedTask(match[1].toLowerCase() === 'withdraw' ? 'withdraw' : 'complete',
    match[3].toLowerCase() === 'commitment' ? 'commitment' : 'work', match[2]);
  match = new RegExp('^(?:On my work list, (?:please )?mark (' + KEY + ') (?:done|complete)|The (' + KEY
    + ') work item is finished\\. Please mark it complete)$', 'i').exec(statement);
  if (match) return namedTask('complete', 'work', match[1] ?? match[2]);

  match = /^In my (.+?) notes, the ([a-z][a-z0-9-]{0,31}) relationship is (.+)$/i.exec(statement);
  if (match && simplePhrase(match[1])) {
    const pair = PAIR.exec(match[3]);
    if (pair && pair.slice(1).every(name => simplePhrase(name) && !NON_NAME.test(name))) {
      return { operation: 'remember', kind: 'relationship', key: slot(match[2]), value: match[3] };
    }
  }
  return null;
}

// Keep the command path independent of experimental scope inference.
// Every field and object must pass the original bounded grammar.
export function requestedSlot(text) {
  if (typeof text !== 'string' || text.length > 512 || text.trim() !== text ||
      !/^(?:I prefer |My (?:preferred (?:ink|display mode|paper size)|(?:badge|label) colou?r|page count) is |I will )[a-z0-9 ]+\.?$/i.test(text)) return null;
  const p = proposeOriginal(text.endsWith('.') ? text.slice(0, -1) : text);
  return p?.operation === 'remember' && p.value && text.includes(p.value) ? p : null;
}

/** Propose one bounded declaration, or return null when the form is unresolved. */
export function proposeDeclaration(text) {
  if (typeof text !== 'string' || Buffer.byteLength(text, 'utf8') > 512 || text.trim() !== text
      || !/^[\p{L}\p{M}\p{N} .,'’"“”:%°-]+$/u.test(text)) return null;
  const statement = text.endsWith('.') ? text.slice(0, -1) : text;
  return proposeOriginal(statement) ?? proposeScoped(statement);
}