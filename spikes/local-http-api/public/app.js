(() => {
  'use strict';

  const $ = id => document.getElementById(id);
  const input = $('stage-input');
  const history = $('history');
  const settings = $('settings');
  const sources = $('sources');
  const filter = $('model-filter');
  const root = document.documentElement;
  const reducedMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)');
  let session = crypto.randomUUID();
  let resumeKey = 'pneuma.trial.conversation';
  let resume = false;

  // Keep a conversation label across page
  // restarts. The bridge independently checks every turn and receipt.
  function selectSession(restore) {
    if (!resume) return;
    try {
      const saved = restore && localStorage.getItem(resumeKey);
      if (saved && /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(saved)) {
        session = saved;
        return true;
      } else {
        localStorage.setItem(resumeKey, session);
      }
    } catch {
      resume = false;
      notify('Browser storage unavailable. This session will only last until reload.');
    }
  }
  let providers = [];
  let selected = null;
  let recallOnly = false;
  const recallModeKey = 'pneuma.recall-only';
  let busy = false;
  let noticeTimer;

  function element(tag, value) {
    const node = document.createElement(tag);
    if (value != null) node.textContent = String(value);
    return node;
  }

  function notify(message) {
    clearTimeout(noticeTimer);
    $('toast').textContent = message;
    noticeTimer = setTimeout(() => { $('toast').textContent = ''; }, 4200);
  }

  async function request(path, data) {
    const res = await fetch(path, data === undefined ? {} : {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(data),
    });
    const json = await res.json();
    if (!res.ok) throw new Error(json.error || 'Request failed');
    const mode = res.headers?.get?.('Pneuma-Resume');
    if (path === '/api/providers' && !resume && ['numbered', 'verified'].includes(mode)) {
      if (mode === 'verified') resumeKey = 'pneuma.chat.conversation';
      resume = true;
      if (selectSession(true)) {
        if (mode === 'verified') await restoreRecent(session);
        else notify('Resuming the trial conversation. Earlier turns are in the vault.');
      }
    }
    return json;
  }

  // One scroll position controls both halves. The content stays in ordinary
  // document flow, including when the reply is much longer than its prompt.
  let frame = false;
  let previousRatio = -1;
  function layout() {
    frame = false;
    const distance = Math.min(240, window.innerHeight * .3);
    const ratio = Math.max(0, Math.min(1, window.scrollY / distance));
    const progress = reducedMotion?.matches ? .5 : ratio * ratio * (3 - 2 * ratio);
    $('compose').hidden = ratio < .95;
    if (progress === previousRatio) return;
    previousRatio = progress;
    const split = 60 - 29 * progress;
    root.style.setProperty('--split', 'max(270px, ' + split + '%)');
    root.style.setProperty('--question-size', (2.25 - .6 * progress) + 'vw');
    root.style.setProperty('--reply-size', (1.52 + .32 * progress) + 'vw');
    root.style.setProperty('--night', 'hsl(0 0% ' + (6.3 - 5 * progress) + '%)');
    $('wave').style.opacity = reducedMotion?.matches ? '.92' : String(.92 * (1 - progress));
  }
  function scheduleLayout() {
    if (frame) return;
    frame = true;
    requestAnimationFrame(layout);
  }
  window.addEventListener('scroll', scheduleLayout, { passive: true });
  window.addEventListener('resize', scheduleLayout);
  reducedMotion?.addEventListener('change', scheduleLayout);
  layout();

  function returnToPrompt(event) {
    event?.preventDefault();
    if (window.scrollY > 0) window.scrollTo({ top: 0, behavior: reducedMotion?.matches ? 'instant' : 'smooth' });
    input.focus({ preventScroll: true });
  }
  document.querySelector('.brand').addEventListener('click', returnToPrompt);
  $('compose').addEventListener('click', returnToPrompt);

  // A line drawing for the space opposite the composer. No animation loop.
  for (let n = 0; n < 76; n++) {
    const t = n / 75;
    const a = t * Math.PI * 2;
    const loop = document.createElementNS('http://www.w3.org/2000/svg', 'ellipse');
    const x = (t - .5) * 242;
    const y = -24 * Math.sin(a - .4);
    loop.setAttribute('rx', 28 + 16 * Math.cos(a * 2));
    loop.setAttribute('ry', 67 + 25 * Math.sin(a + .8));
    loop.setAttribute('transform', 'translate(' + x + ' ' + y + ') rotate(' + (42 * Math.cos(a) - 14) + ')');
    $('wave').append(loop);
  }

  function sizeInput() {
    input.style.height = '';
    if (input.value) input.style.height = input.scrollHeight + 2 + 'px';
    $('clear').hidden = !input.value;
    $('send').disabled = busy || (!recallOnly && !selected) || !input.value.trim();
  }
  input.addEventListener('input', sizeInput);
  if (window.ResizeObserver) {
    let width;
    new ResizeObserver(([entry]) => {
      if (entry.contentRect.width !== width) {
        width = entry.contentRect.width;
        sizeInput();
      }
    }).observe(input);
  }
  input.addEventListener('keydown', event => {
    if ((event.metaKey || event.ctrlKey) && event.key === 'Enter' && !event.isComposing) {
      event.preventDefault();
      $('input-form').requestSubmit();
    }
  });
  $('clear').onclick = () => {
    input.value = '';
    sizeInput();
    input.focus();
  };

  // Match contiguous phrases only within the snippets returned for THIS turn.
  // The links are reading aids. No match can change a record's standing.
  function words(text) {
    return Array.from(text.matchAll(/[\p{L}\p{N}]+(?:[.'’-][\p{L}\p{N}]+)*/gu),
      m => ({ start: m.index, end: m.index + m[0].length }));
  }

  function overlaps(reply, records) {
    const tokens = words(reply);
    const options = [];
    records.forEach((record, index) => {
      if (!record.id || typeof record.text !== 'string') return;
      const snippet = record.text;
      const source = words(snippet);
      const phrases = new Map();
      for (let i = 0; i < source.length; i++) {
        for (let j = i + 1; j < Math.min(i + 9, source.length); j++) {
          const start = source[i].start;
          const end = source[j].end;
          if (end - start >= 10) phrases.set(snippet.slice(start, end).toLowerCase(), { start, end });
        }
      }
      for (let i = 0; i < tokens.length; i++) {
        const start = tokens[i].start;
        for (let j = Math.min(i + 8, tokens.length - 1); j > i; j--) {
          const end = tokens[j].end;
          if (end - start > snippet.length) continue;
          const match = phrases.get(reply.slice(start, end).toLowerCase());
          if (match) {
            options.push({ start, end, index, match });
            break;
          }
        }
      }
    });
    const links = [];
    options.sort((a, b) => (b.end - b.start) - (a.end - a.start));
    for (const opt of options) {
      if (!links.some(v => v.index === opt.index || (opt.start < v.end && opt.end > v.start))) links.push(opt);
    }
    return links.sort((a, b) => a.start - b.start);
  }

  // Prepare the latest turn in the closed drawer too. The conversation
  // replay uses these same disclosure controls to check each displayed quote.
  function prepareRecords(turn) {
    const cards = $('source-cards');
    cards.replaceChildren();
    $('sources-title').textContent = turn.cited ? 'Cited record' : turn.context.length ? 'Related records' : 'Turn details';
    $('source-note').textContent = turn.cited
      ? 'The quoted value and its character positions refer to the original prompt. Positions start at zero and exclude the end.'
      : turn.context.length
      ? 'These excerpts were supplied as context. Shared wording alone cannot verify a reply.'
      : 'No related excerpts were supplied.';
    turn.context.forEach((record, n) => {
      const card = element('article');
      card.className = 'record-card';
      const info = ['Record ' + (n + 1), record.kind, record.grade, record.score != null && 'Score ' + record.score];
      if (turn.cited) info.push('Characters ' + record.start + '–' + record.end);
      const toggle = element('button', info.filter(Boolean).join(' · '));
      toggle.type = 'button';
      toggle.dataset.sourceCard = n;
      toggle.setAttribute('aria-expanded', 'false');
      const text = String(record.text || '');
      const short = element('small', text || 'No excerpt available');
      const detail = element('div');
      detail.id = 'excerpt-' + n;
      toggle.setAttribute('aria-controls', detail.id);
      toggle.onclick = () => {
        const expand = toggle.getAttribute('aria-expanded') === 'false';
        const active = cards.querySelector('[aria-expanded="true"]');
        if (active) {
          active.setAttribute('aria-expanded', 'false');
          active.nextElementSibling.hidden = false;
          $(active.getAttribute('aria-controls')).replaceChildren();
        }
        if (!expand) return;
        const excerpt = element('p', text || 'No excerpt available');
        excerpt.className = 'rc-quote';
        const id = element('code', record.id);
        id.className = 'rc-id';
        detail.append(excerpt, id);
        short.hidden = true;
        toggle.setAttribute('aria-expanded', 'true');
      };
      card.append(toggle, short, detail);
      cards.append(card);
    });
    const details = $('turn-details');
    details.replaceChildren(element('strong', turn.provider));
    if (turn.route) {
      details.append(element('div', 'Automatic · ' + turn.model));
      if (turn.route.skipped) details.append(element('div', 'Unavailable choices skipped · ' + turn.route.skipped));
    }
    if (turn.pii) {
      const hidden = Object.values(turn.pii.redacted).reduce((sum, count) => sum + count, 0);
      if (hidden || turn.pii.unmatched) details.append(element('div',
        hidden + ' masked · ' + turn.pii.restored + ' rebuilt · ' + turn.pii.unmatched + ' unmatched'));
    }
    if (turn.record) {
      const { prompt_id, reply_id, reply_grade } = turn.record;
      if (prompt_id) details.append(element('div', 'Prompt'), element('code', prompt_id));
      if (reply_id) details.append(element('div', 'Reply'), element('code', reply_id));
      if (reply_grade?.grade) details.append(element('div', 'Reply grade · ' + reply_grade.grade));
    } else {
      details.append(element('div', 'No capture receipt'));
    }
  }

  function inspect(turn, link) {
    prepareRecords(turn);
    const card = $('source-cards').children[link?.index ?? 0];
    const toggle = card?.querySelector('button');
    toggle?.click();
    if (link) {
      const excerpt = card.querySelector('p');
      const { start, end } = link.match;
      const text = excerpt.textContent;
      excerpt.replaceChildren(text.slice(0, start), element('mark', text.slice(start, end)), text.slice(end));
    }
    sources.showModal();
    sources.scrollTop = 0;
    if (link) {
      toggle.focus({ preventScroll: true });
      card.scrollIntoView({ block: 'nearest' });
    }
  }

  function renderReply(node, turn) {
    const text = turn.reply;
    const excerpt = turn.context[0]?.text;
    const links = turn.cited
      ? [{ start: text.lastIndexOf(excerpt), end: text.lastIndexOf(excerpt) + excerpt.length,
           index: 0, match: { start: 0, end: excerpt.length } }]
      : overlaps(text, turn.context);
    // Markup is limited to bold and inline code. All content stays text.
    const format = /\*\*([^*\n]+)\*\*|`([^`\n]+)`/g;
    function segment(parent, start, end) {
      let cursor = start;
      for (const link of links) {
        if (link.start < start || link.end > end) continue;
        const a = element('a', text.slice(link.start, link.end));
        a.className = 'conn-underline';
        a.href = '#sources';
        a.setAttribute('aria-haspopup', 'dialog');
        a.title = 'Open related record ' + (link.index + 1);
        a.addEventListener('click', event => {
          event.preventDefault();
          inspect(turn, link);
        });
        parent.append(text.slice(cursor, link.start), a);
        cursor = link.end;
      }
      parent.append(text.slice(cursor, end));
    }
    node.replaceChildren();
    let cursor = 0;
    for (const m of text.matchAll(format)) {
      segment(node, cursor, m.index);
      const inline = element(m[1] ? 'strong' : 'code');
      const offset = m[1] ? 2 : 1;
      cursor = m.index + m[0].length;
      segment(inline, m.index + offset, cursor - offset);
      node.append(inline);
    }
    segment(node, cursor, text.length);
  }

  function resetRecall() {
    $('recall-results').hidden = true;
    $('recall-status').textContent = '';
    $('recall-excerpts').replaceChildren();
  }

  function setRecallOnly(value, remember = false) {
    if (recallOnly && !value) {
      input.value = '';
      resetRecall();
    }
    recallOnly = value;
    if (remember) {
      try {
        if (value) localStorage.setItem(recallModeKey, 'true');
        else localStorage.removeItem(recallModeKey);
      } catch {
        // The mode still works for this page when storage is unavailable.
      }
    }
    $('recall-only').setAttribute('aria-pressed', String(value));
    $('recall-mode-note').hidden = !value;
    $('model-btn').hidden = value;
    input.placeholder = value ? 'Search the vault' : 'Ask anything';
    input.setAttribute('aria-label', value ? 'Vault search' : 'Prompt');
    if (value) input.setAttribute('aria-describedby', 'recall-mode-note');
    else input.removeAttribute('aria-describedby');
    const label = value ? 'Search vault' : 'Send prompt';
    $('send').setAttribute('aria-label', label);
    $('send').title = label + ' (Ctrl or ⌘ Enter)';
    sizeInput();
  }

  function recallExplanation(text, query, checked) {
    const excerpt = text.toLowerCase();
    const terms = [...new Set(query.toLowerCase().split(/\s+/))];
    const matches = checked ?? terms.filter(term => new Blob([term]).size > 2 && excerpt.includes(term));
    return matches.length
      ? 'This excerpt matches ' + matches.map(term => '“' + term + '”').join(', ') + '.'
      : 'Returned by the vault search. The excerpt shows no matching search term.';
  }

  async function searchVault(query) {
    const status = $('recall-status');
    const excerpts = $('recall-excerpts');
    $('recall-results').hidden = false;
    excerpts.replaceChildren();
    status.textContent = 'Searching the local vault…';
    try {
      const { records } = await request('/api/recall', { query, limit: 6 });
      if (!Array.isArray(records) || records.some(record =>
        !record || ['id', 'kind', 'text'].some(key => typeof record[key] !== 'string' || !record[key].trim())
      )) throw new Error('Invalid recall results');
      for (const { id, kind, text, matched_terms } of records) {
        const row = element('li');
        const source = element('p', kind + ' · ');
        source.append(element('code', id));
        const quote = element('blockquote', text);
        row.append(source, quote, element('p', recallExplanation(text, query, matched_terms)));
        excerpts.append(row);
      }
      status.textContent = records.length
        ? records.length + (records.length === 1 ? ' unverified excerpt.' : ' unverified excerpts.')
        : 'No excerpts found. Try a different search.';
    } catch {
      status.textContent = 'Vault recall is unavailable. Check the local bridge and try again.';
    }
  }

  let savedRecallOnly = false;
  try {
    savedRecallOnly = localStorage.getItem(recallModeKey) === 'true';
  } catch {
    // Storage is optional for recall.
  }
  setRecallOnly(savedRecallOnly || navigator.onLine === false);
  $('recall-only').onclick = () => setRecallOnly(!recallOnly, true);
  document.addEventListener('pneumeral:recall-only', () => setRecallOnly(true, true));
  window.addEventListener('offline', () => setRecallOnly(true));

  function toggleBusy(value) {
    busy = value;
    for (const id of ['end-session-btn', 'new-chat-btn', 'model-btn', 'menu-btn', 'clear', 'recall-only']) $(id).disabled = value;
    input.readOnly = value;
    sizeInput();
  }

  $('input-form').addEventListener('submit', async event => {
    event.preventDefault();
    const prompt = input.value.trim();
    if (busy || (!recallOnly && !selected) || !prompt) return;
    toggleBusy(true);
    if (recallOnly) {
      try {
        await searchVault(prompt);
      } finally {
        toggleBusy(false);
      }
      return;
    }
    const row = $('pair').content.firstElementChild.cloneNode(true);
    const now = new Date();
    const time = row.querySelector('time');
    time.dateTime = now.toISOString();
    time.textContent = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    row.querySelector('.prompt').textContent = prompt;
    row.querySelector('.prompt').classList.toggle('long', prompt.length > 160);
    const speaker = row.querySelector('.speaker');
    speaker.textContent = $('identity-name').textContent;
    const reply = row.querySelector('.reply');
    const records = row.querySelector('.records');
    records.hidden = true;
    row.classList.add('busy');
    reply.setAttribute('role', 'status');
    reply.textContent = 'Thinking…';
    history.prepend(row);
    input.value = '';
    sizeInput();
    if (window.scrollY > 0) window.scrollTo({ top: 0, behavior: 'instant' });
    try {
      const data = await request('/api/chat', { session_id: session, model: selected.id, prompt });
      // A previously displayed declaration may now be withdrawn or
      // superseded. Do not leave its detail button or text in the history.
      if (resumeKey === 'pneuma.chat.conversation') {
        for (const old of history.querySelectorAll('[data-declaration]')) old.remove();
        if (data.declaration) {
          row.dataset.declaration = 'true';
          row.querySelector('.prompt').textContent = data.declarationLabel || prompt.split(' = ', 1)[0];
          speaker.textContent = 'Personal memory';
        }
      }
      const turn = {
        reply: data.declaration && typeof data.reconfirmation === 'string'
          ? data.reconfirmation : String(data.reply || '(empty reply)'),
        provider: data.providerLabel || data.provider || selected.label,
        model: data.model_id ?? data.model, route: data.route, pii: data.pii,
        context: Array.isArray(data.contextUsed) ? data.contextUsed.filter(Boolean) : [],
        record: data.record,
      };
      // Only the isolated checked route supplies a citation. A text match in
      // ordinary provider context never acquires this status.
      const source = turn.context[0];
      turn.cited = data.cited === true && turn.context.length === 1 &&
        source.kind === 'prompt' && typeof source.id === 'string' && !!source.id &&
        typeof source.text === 'string' && !!source.text &&
        (turn.reply === source.text || turn.reply === 'The reported value is "' + source.text + '".') &&
        Number.isInteger(source.start) && source.start >= 0 && Number.isInteger(source.end) &&
        source.end - source.start === Array.from(source.text).length;
      if (data.cited === true && !turn.cited) throw new Error('Missing citation');
      row.classList.remove('busy');
      renderReply(reply, turn);
      $('display-reply')?.removeAttribute('id');
      reply.id = 'display-reply';
      prepareRecords(turn);
      const n = turn.context.length;
      records.hidden = false;
      records.textContent = turn.cited ? 'Cited record ↗' : n ? n + (n === 1 ? ' record ↗' : ' records ↗') : 'Details ↗';
      records.onclick = () => inspect(turn);
    } catch (err) {
      row.remove();
      input.value = prompt;
      notify('Could not send. ' + err.message);
    } finally {
      toggleBusy(false);
    }
  });

  async function restoreRecent(label) {
    try {
      const { recent, withheld } = await request('/api/session/recent', { session_id: label });
      if (label !== session || history.childElementCount) return;
      if (withheld) notify('Private commands were left out of this history.');
      else if (!recent.length) notify('No numbered turns to restore. Older unnumbered turns cannot be resumed.');
      for (const { prompt, reply } of recent) {
        const row = $('pair').content.firstElementChild.cloneNode(true);
        row.querySelector('time').textContent = 'Earlier';
        row.querySelector('.prompt').textContent = prompt;
        row.querySelector('.prompt').classList.toggle('long', prompt.length > 160);
        row.querySelector('.speaker').textContent = 'Assistant';
        row.querySelector('.reply').textContent = reply;
        row.querySelector('.records').hidden = true;
        history.prepend(row);
      }
    } catch {
      if (label === session) notify('Could not verify the previous conversation. Start a new chat or retry.');
    }
  }

  function newSession() {
    session = crypto.randomUUID();
    selectSession(false);
    history.replaceChildren();
    resetRecall();
    $('source-cards').replaceChildren();
    $('turn-details').replaceChildren();
    input.value = '';
    sizeInput();
    returnToPrompt();
  }
  $('new-chat-btn').onclick = newSession;
  $('end-session-btn').onclick = async () => {
    if (busy) return;
    toggleBusy(true);
    try {
      await request('/api/session/end', { session_id: session });
      if (settings.open) settings.close();
      newSession();
      notify(resumeKey === 'pneuma.chat.conversation' ? 'Conversation label changed. Earlier records remain in the vault.' : 'Session ended');
    } catch (err) {
      $('settings-error').textContent = 'Could not end session. ' + err.message;
      if (!settings.open) notify('Could not end session');
    } finally {
      toggleBusy(false);
    }
  };

  function renderModels() {
    const list = $('model-groups');
    list.replaceChildren();
    const term = filter.value.trim().toLowerCase();
    const groups = new Map();
    for (const model of providers) {
      if (!(model.label + ' ' + model.id).toLowerCase().includes(term)) continue;
      const kind = model.kind === 'automatic' ? 'Global preferences' : model.kind === 'api' ? 'API' : model.kind === 'playwright' ? 'Browser' : 'Offline';
      if (!groups.has(kind)) groups.set(kind, []);
      groups.get(kind).push(model);
    }
    groups.forEach((models, name) => {
      list.append(element('small', name));
      for (const model of models) {
        const button = element('button', model.label);
        button.dataset.model = model.id;
        button.setAttribute('aria-pressed', String(selected === model));
        button.onclick = () => {
          selected = model;
          $('current-model-title').textContent = model.label;
          settings.close();
          sizeInput();
        };
        list.append(button);
      }
    });
    if (!list.childElementCount) list.textContent = term ? 'No matching models' : 'No models available';
  }

  async function loadLeaderboard() {
    const body = $('leaderboard-body');
    body.replaceChildren(element('small', 'Computing from captured turns…'));
    try {
      const report = await request('/api/leaderboard');
      body.replaceChildren();
      if (report.tasks?.length) {
        body.append(element('h3', 'Automatic work this month'));
        body.append(element('small', 'Job value combines task checks, delivery reliability and quoted price against your rate limits. Cost per full result includes reservations. Record grades are separate.'));
        for (const task of report.tasks) {
          const line = element('article', 'board-entry');
          line.append(element('strong', task.task + ' · ' + task.provider + ' / ' + task.model));
          line.append(element('small', 'Revision ' + task.revision.slice(0, 10) + ' · ' +
            task.correct + '/' + task.cases + ' checks · ' + task.delivered + '/' + task.calls + ' delivered'));
          line.append(element('p', (task.value336 == null ? 'Unpriced' : task.value336 + '/336 job value') + ' · ' +
            (task.costPerFull === null ? 'Cost unknown' : '$' + (task.costPerFull / 1e6).toFixed(6) + ' per full result') +
            ' · ' + (task.graded ? task.fullScores + '/' + task.graded + ' full grades, average ' + task.averageGrade
              : 'No recorded grade')));
          body.append(line);
        }
      }
      if (!report.providers.length) {
        body.append(element('small', 'No captured turns yet. Full score is 336 (6 × 7 × 8).'));
        return;
      }
      const table = element('table', 'board-table');
      table.innerHTML = '<thead><tr><th>Provider</th><th>Turns</th><th>336</th><th>Rate</th><th>Avg</th><th>PII</th></tr></thead>';
      const tbody = element('tbody');
      for (const p of report.providers) {
        const row = element('tr');
        for (const value of [p.id, p.turns, p.fullScoreTurns, Math.round(p.complianceRate * 100) + '%', p.averageScore, p.redactions]) {
          row.append(element('td', value));
        }
        tbody.append(row);
      }
      table.append(tbody);
      body.append(table);
      const list = element('div', 'board-entries');
      for (const entry of report.entries.slice(0, 10)) {
        const card = element('article', 'board-entry');
        card.append(element('small', entry.provider + ' · ' + entry.score + ' · ' + new Date(entry.at).toLocaleString()));
        const prompt = element('p', entry.prompt);
        prompt.className = 'board-prompt';
        card.append(prompt);
        const reply = element('p', entry.reply.length > 200 ? entry.reply.slice(0, 200) + '…' : entry.reply);
        reply.className = 'board-reply';
        card.append(reply);
        list.append(card);
      }
      body.append(list);
      if (!report.entries.length) {
        body.append(element('small', 'No full-score entries yet. Only turns whose recorded grade reaches 336 are listed.'));
      }
    } catch (err) {
      body.replaceChildren(element('small', 'Leaderboard unavailable: ' + err.message));
    }
  }

  const routingForm = $('inference-form');
  const control = key => routingForm.elements.namedItem(key);
  const rates = { maxInput: 1e6, maxOutput: 1e6, monthly: 1e6, targetMs: 1000 };

  async function updatePreferences(path = '/api/inference', data) {
    const status = $('inference-status');
    const fieldset = routingForm.querySelector('fieldset');
    fieldset.disabled = true;
    try {
      const report = await request(path, data);
      const p = report.preferences;
      for (const [key, unit] of Object.entries(rates)) control(key).value = String(p[key] / unit);
      for (const key of ['mode', 'privacy']) control(key).value = p[key];
      for (const key of ['discover', 'automatic', 'allowContactTokens']) control(key).checked = p[key];
      $('refresh-catalog').disabled = !p.discover;
      const count = report.libraries.reduce((n, d) => n + d.count, 0);
      status.textContent = (data && path === '/api/inference' ? 'Saved. ' : '')
        + count + ' discovered · $' + (report.used / 1e6).toFixed(6) + ' spent or reserved this month. '
        + (report.ready ? 'Only verified workers qualify.' : 'Automatic calls need a signed registry and task evaluations.');
      const history = $('inference-history');
      history.replaceChildren();
      for (const library of report.libraries) {
        history.append(element('small', library.label + ' · ' + library.count + ' candidates'));
      }
      for (const row of report.history.slice(0, 8)) {
        history.append(element('small', [row.task, row.provider, row.model, row.revision.slice(0, 8),
          row.calls + ' calls', row.failures + ' failed', row.latencyMs + ' ms',
          '$' + (row.chargedOrReserved / 1e6).toFixed(6) + ' spent or reserved',
          ...(row.cases ? [row.correct + '/' + row.cases + ' correct',
            row.abstentions + '/' + row.expected + ' appropriate silences', row.grade == null ? 'No capture grade' : row.grade + '/336 mean score'] : []),
        ].join(' · ')));
      }
      if (path === '/api/inference' && data) {
        providers = await request('/api/providers');
        selected = providers.find(item => item.id === (p.automatic ? 'auto' : selected?.id))
          || providers.find(item => item.id === 'mock');
        $('current-model-title').textContent = selected?.label || 'Choose a worker';
        renderModels();
        if (!selected) setRecallOnly(true);
        else if (p.automatic && selected.id === 'auto') setRecallOnly(false);
        sizeInput();
      }
      fieldset.disabled = false;
    } catch {
      status.textContent = 'Inference settings unavailable. Reopen settings to retry.';
    }
  }

  $('inference-preferences').ontoggle = () => {
    if ($('inference-preferences').open) updatePreferences();
  };
  routingForm.onsubmit = event => {
    event.preventDefault();
    const next = {};
    for (const key of ['mode', 'privacy']) next[key] = control(key).value;
    for (const key of ['automatic', 'discover', 'allowContactTokens']) next[key] = control(key).checked;
    for (const [key, unit] of Object.entries(rates)) next[key] = Math.round(control(key).valueAsNumber * unit);
    updatePreferences('/api/inference', next);
  };
  $('refresh-catalog').onclick = () => updatePreferences('/api/inference/refresh', {});

  function openSettings(search) {
    if (busy || sources.open || settings.open) return;
    $('identity-form').hidden = true;
    $('edit-identity-btn').hidden = false;
    $('settings-error').textContent = '';
    const count = history.childElementCount;
    $('session-summary').textContent = count + (count === 1 ? ' turn' : ' turns') + (resume ? ' on this page' : '') + ' · ' + session;
    loadLeaderboard();
    if ($('inference-preferences').open) updatePreferences();
    filter.value = '';
    renderModels();
    if (window.createProviderForm) {
      window.createProviderForm($('provider-form'), {
        onSaved: async (created) => {
          try {
            if (created.library) {
              if ($('inference-preferences').open) await updatePreferences();
              else $('inference-preferences').open = true;
              return;
            }
            providers = await request('/api/providers');
            selected = providers.find(p => p.id === created.id) || selected;
            if (selected) $('current-model-title').textContent = selected.label;
            renderModels();
            sizeInput();
            notify(created.label + ' added and selected');
          } catch (err) {
            notify('Provider added: ' + err.message);
          }
        },
      });
    }
    if (window.connectOpenRouter) {
      const orBtn = element('button', 'Connect OpenRouter ↗');
      orBtn.id = 'connect-openrouter';
      orBtn.type = 'button';
      orBtn.addEventListener('click', async () => {
        orBtn.disabled = true;
        orBtn.textContent = 'Approve in your browser…';
        try {
          const created = await window.connectOpenRouter($('provider-form').querySelector('[aria-label="Model id"]')?.value.trim() || 'auto');
          if (created.library) {
            if ($('inference-preferences').open) await updatePreferences();
            else $('inference-preferences').open = true;
            notify('Library connected. Automatic use requires an authorised worker.');
            return;
          }
          providers = await request('/api/providers');
          selected = providers.find(p => p.id === created.id) || selected;
          if (selected) $('current-model-title').textContent = selected.label;
          renderModels();
          sizeInput();
          notify('OpenRouter connected and selected');
        } catch (err) {
          notify(err.message);
        } finally {
          orBtn.disabled = false;
          orBtn.textContent = 'Connect OpenRouter ↗';
        }
      });
      $('provider-form').prepend(orBtn);
    }
    settings.showModal();
    settings.scrollTop = 0;
    if (search) filter.focus();
  }
  document.addEventListener('pneumeral:inference-preferences', () => {
    openSettings(false);
    $('inference-preferences').open = true;
  });
  $('model-btn').onclick = () => openSettings(true);
  $('menu-btn').onclick = () => openSettings(false);
  document.addEventListener('keydown', e => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (settings.open) settings.close();
      else openSettings(true);
    }
  });
  filter.oninput = renderModels;
  for (const dialog of [settings, sources]) {
    dialog.querySelector('.close').onclick = () => dialog.close();
    dialog.addEventListener('click', event => {
      if (event.target === dialog && event.clientX < dialog.getBoundingClientRect().left) dialog.close();
    });
  }

  let identity = { name: 'Pneumeral' };
  const fields = ['name', 'purpose', 'personality'];
  function setIdentity(value) {
    identity = value;
    $('identity-name').textContent = identity.name || 'Pneumeral';
  }
  function editIdentity(show) {
    $('identity-form').hidden = !show;
    $('edit-identity-btn').hidden = show;
    if (show) {
      for (const field of fields) $('identity-' + field + '-input').value = identity[field] || '';
      $('identity-name-input').focus();
    } else $('edit-identity-btn').focus();
  }
  $('edit-identity-btn').onclick = () => editIdentity(true);
  $('identity-cancel').onclick = () => editIdentity(false);
  $('identity-form').onsubmit = async event => {
    event.preventDefault();
    const updates = {};
    for (const field of fields) updates[field] = $('identity-' + field + '-input').value;
    try {
      setIdentity(await request('/api/identity', updates));
      $('settings-error').textContent = '';
      editIdentity(false);
    } catch (err) {
      $('settings-error').textContent = 'Could not save identity. ' + err.message;
    }
  };

  document.addEventListener('pneumeral:select-model', event => {
    const model = providers.find(p => p.id === event.detail);
    if (!model) return;
    selected = model;
    $('current-model-title').textContent = model.label;
    renderModels();
    sizeInput();
  });

  request('/api/identity').then(setIdentity).catch(() => notify('Identity unavailable'));
  request('/api/providers').then(list => {
    if (!Array.isArray(list)) throw new Error('Invalid provider list');
    providers = list;
    selected = list.find(p => p.id === 'auto') || list.find(p => p.id === 'claude-api') || list.find(p => p.id === 'mock') || list[0];
    $('current-model-title').textContent = selected?.label || 'No model';
    renderModels();
    if (!selected) setRecallOnly(true);
    sizeInput();
  }).catch(() => {
    $('current-model-title').textContent = 'No model';
    setRecallOnly(true);
    notify('Providers unavailable. Switched to recall only.');
  });
})();
