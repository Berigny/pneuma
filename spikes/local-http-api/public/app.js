(function () {
  'use strict';

  // Pastel left-border colours matching the zetl linked-page cards.
  const CARD_COLOURS = ['#f472b6', '#60a5fa', '#34d399', '#fbbf24', '#a78bfa', '#fb7185', '#38bdf8'];

  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function uuid() {
    if (typeof crypto !== 'undefined' && crypto.randomUUID) return crypto.randomUUID();
    return 's-' + Math.random().toString(36).slice(2, 10) + '-' + Date.now();
  }

  function formatTime(ts) {
    try {
      return new Date(ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    } catch (_e) {
      return '';
    }
  }

  // Find non-overlapping spans in the reply that match a source's text.
  function findConnectionRanges(reply, sources) {
    const lowerReply = reply.toLowerCase();
    const ranges = [];
    sources.forEach(function (s, idx) {
      const src = s.text || '';
      const words = src.split(/\s+/).filter(function (w) { return w.length >= 4; });
      let found = null;
      const maxN = Math.min(6, words.length);
      for (let n = maxN; n >= 2 && !found; n--) {
        for (let i = 0; i <= words.length - n; i++) {
          const phrase = words.slice(i, i + n).join(' ');
          const pos = lowerReply.indexOf(phrase.toLowerCase());
          if (pos >= 0) {
            found = { start: pos, end: pos + phrase.length };
            break;
          }
        }
      }
      if (!found) {
        const kw = words.find(function (w) { return w.length > 5 && lowerReply.indexOf(w.toLowerCase()) >= 0; });
        if (kw) {
          const pos = lowerReply.indexOf(kw.toLowerCase());
          found = { start: pos, end: pos + kw.length };
        }
      }
      if (found) ranges.push({ start: found.start, end: found.end, idx: idx });
    });

    ranges.sort(function (a, b) {
      return a.start - b.start || (b.end - b.start) - (a.end - a.start);
    });
    const kept = [];
    ranges.forEach(function (r) {
      const overlaps = kept.some(function (k) { return r.start < k.end && r.end > k.start; });
      if (!overlaps) kept.push(r);
    });
    kept.sort(function (a, b) { return a.start - b.start; });
    return kept;
  }

  function renderReplyWithUnderlines(reply, sources) {
    const ranges = findConnectionRanges(reply, sources);
    let html = '';
    let pos = 0;
    ranges.forEach(function (r) {
      html += escapeHtml(reply.slice(pos, r.start));
      html += '<span class="conn-underline" data-source-index="' + r.idx + '">' + escapeHtml(reply.slice(r.start, r.end)) + '</span>';
      pos = r.end;
    });
    html += escapeHtml(reply.slice(pos));
    return html;
  }

  function init() {
    const appShell = document.getElementById('app-shell');
    const toggleLeft = document.getElementById('toggle-left');
    const filterInput = document.getElementById('model-filter');
    const groupsEl = document.getElementById('model-groups');
    const stage = document.getElementById('stage');
    const titleEl = document.getElementById('current-model-title');
    const statusBadge = document.getElementById('capture-status');
    const sourceCards = document.getElementById('source-cards');
    const historyCards = document.getElementById('history-cards');
    const rightLabel = document.getElementById('right-label');
    const sessionSummary = document.getElementById('session-summary');
    const newChatBtn = document.getElementById('new-chat-btn');
    const endSessionBtn = document.getElementById('end-session-btn');
    const connSvg = document.getElementById('conn-svg');
    const toast = document.getElementById('toast');

    const identityNameEl = document.getElementById('identity-name');
    const identityPurposeEl = document.getElementById('identity-purpose');
    const identityPersonalityEl = document.getElementById('identity-personality');
    const editIdentityBtn = document.getElementById('edit-identity-btn');
    const identityForm = document.getElementById('identity-form');
    const identityCancel = document.getElementById('identity-cancel');
    const idNameInput = document.getElementById('identity-name-input');
    const idPurposeInput = document.getElementById('identity-purpose-input');
    const idPersonalityInput = document.getElementById('identity-personality-input');

    let providers = [];
    let selectedModel = 'mock';
    let sessionId = uuid();
    let mode = 'input';
    let history = [];
    let currentTurn = null;
    let openSourceIndex = -1;
    let hideTimer = null;

    function showToast(msg) {
      toast.textContent = msg;
      toast.classList.add('show');
      setTimeout(function () { toast.classList.remove('show'); }, 2400);
    }

    function clearLine() {
      connSvg.innerHTML = '';
    }

    function drawLine(fromRect, toRect) {
      if (!fromRect || !toRect) return;
      const x1 = fromRect.right;
      const y1 = fromRect.top + fromRect.height / 2;
      const x2 = toRect.left;
      const y2 = toRect.top + 28;
      const dx = Math.max(60, (x2 - x1) * 0.55);
      const d = `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
      connSvg.innerHTML = `<path d="${d}" fill="none" stroke="#9ca3af" stroke-width="2.2"/>`;
    }

    toggleLeft.addEventListener('click', function (e) {
      e.stopPropagation();
      appShell.classList.toggle('left-collapsed');
    });

    function updateSessionSummary() {
      sessionSummary.innerHTML = '<div><strong>Session</strong></div><div style="margin-top:4px;word-break:break-all;font-size:11px">' + escapeHtml(sessionId) + '</div><div style="margin-top:4px">Entries: ' + history.length + '</div>';
    }

    function renderIdentity(id) {
      identityNameEl.textContent = id.name || 'Pneumeral';
      identityPurposeEl.textContent = id.purpose || '';
      identityPersonalityEl.textContent = id.personality || '';
    }

    async function loadIdentity() {
      try {
        const res = await fetch('/api/identity');
        if (res.ok) renderIdentity(await res.json());
      } catch (_err) {}
    }

    editIdentityBtn.addEventListener('click', function () {
      fetch('/api/identity').then(function (r) { return r.json(); }).then(function (id) {
        idNameInput.value = id.name || '';
        idPurposeInput.value = id.purpose || '';
        idPersonalityInput.value = id.personality || '';
      }).catch(function () {});
      identityForm.style.display = identityForm.style.display === 'none' ? 'block' : 'none';
    });

    identityCancel.addEventListener('click', function () {
      identityForm.style.display = 'none';
    });

    identityForm.addEventListener('submit', async function (e) {
      e.preventDefault();
      try {
        const res = await fetch('/api/identity', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ name: idNameInput.value, purpose: idPurposeInput.value, personality: idPersonalityInput.value }),
        });
        const saved = await res.json();
        renderIdentity(saved);
        identityForm.style.display = 'none';
        showToast('Identity updated');
      } catch (err) {
        showToast('Identity save failed');
      }
    });

    function groupProviders(list) {
      const groups = {};
      list.forEach(function (p) {
        const group = p.kind === 'api' ? 'API models' : p.kind === 'playwright' ? 'Browser (Playwright) models' : 'Offline models';
        if (!groups[group]) groups[group] = [];
        groups[group].push(p);
      });
      return groups;
    }

    function renderModels() {
      const filter = filterInput.value.trim().toLowerCase();
      const filtered = providers.filter(function (p) {
        return p.label.toLowerCase().indexOf(filter) >= 0 || p.id.toLowerCase().indexOf(filter) >= 0;
      });
      const groups = groupProviders(filtered);
      groupsEl.innerHTML = '';
      Object.keys(groups).forEach(function (label) {
        const labelEl = document.createElement('div');
        labelEl.className = 'model-group-label';
        labelEl.textContent = label;
        groupsEl.appendChild(labelEl);
        groups[label].forEach(function (p) {
          const btn = document.createElement('button');
          btn.type = 'button';
          btn.className = 'nav-item' + (p.id === selectedModel ? ' selected' : '');
          btn.textContent = p.label;
          btn.setAttribute('data-model', p.id);
          btn.addEventListener('click', function () {
            selectedModel = p.id;
            titleEl.textContent = 'Pneumeral · ' + p.label;
            renderModels();
          });
          groupsEl.appendChild(btn);
        });
      });
    }

    async function loadProviders() {
      try {
        const res = await fetch('/api/providers');
        providers = await res.json();
        if (!providers.find(function (p) { return p.id === selectedModel; }) && providers.length) {
          selectedModel = providers[0].id;
        }
        const p = providers.find(function (x) { return x.id === selectedModel; });
        titleEl.textContent = 'Pneumeral · ' + (p ? p.label : '');
        renderModels();
      } catch (err) {
        groupsEl.innerHTML = '<div class="nav-item muted">Failed to load models</div>';
      }
    }

    function renderHistory() {
      historyCards.innerHTML = '';
      const sorted = history.slice().sort(function (a, b) { return a.ts - b.ts; });
      sorted.forEach(function (item, idx) {
        const card = document.createElement('div');
        card.className = 'record-card' + (currentTurn && currentTurn.id === item.id ? ' open' : '');
        card.style.borderLeftColor = CARD_COLOURS[idx % CARD_COLOURS.length];
        card.setAttribute('data-history-id', item.id);
        const snippet = (item.reply || '').replace(/\s+/g, ' ').slice(0, 110);
        card.innerHTML =
          '<div class="rc-title">' + escapeHtml(formatTime(item.ts)) + ' · ' + escapeHtml(item.providerLabel) + '</div>' +
          '<div class="rc-skim">' + escapeHtml(snippet) + (item.reply && item.reply.length > 110 ? '…' : '') + '</div>' +
          (currentTurn && currentTurn.id === item.id && item.grade ? '<div class="rc-id">grade ' + escapeHtml(item.grade) + '</div>' : '');
        card.addEventListener('click', function (e) {
          e.stopPropagation();
          displayTurn(item.id);
        });
        historyCards.appendChild(card);
      });
    }

    function renderSourceCards(sources) {
      sourceCards.innerHTML = '';
      if (!sources || !sources.length) {
        sourceCards.style.display = 'none';
        return;
      }
      sourceCards.style.display = 'flex';
      sources.forEach(function (s, idx) {
        const open = idx === openSourceIndex;
        const card = document.createElement('div');
        card.className = 'record-card' + (open ? ' open' : '');
        card.style.borderLeftColor = CARD_COLOURS[idx % CARD_COLOURS.length];
        card.setAttribute('data-source-card', String(idx));
        let html = '<div class="rc-title">' + escapeHtml(s.kind) + (s.grade ? ' · ' + escapeHtml(s.grade) : '') + '</div>';
        if (open) {
          html += '<div class="rc-quote">' + escapeHtml(s.text || '') + '</div>';
          html += '<div class="rc-id">' + escapeHtml(s.id) + '</div>';
        }
        card.innerHTML = html;
        card.addEventListener('mouseenter', function (e) {
          e.stopPropagation();
          if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
        });
        card.addEventListener('click', function (e) {
          e.stopPropagation();
          openSourceIndex = idx;
          renderSourceCards(sources);
          redrawActiveLine();
        });
        sourceCards.appendChild(card);
      });
    }

    function redrawActiveLine() {
      clearLine();
      if (openSourceIndex < 0 || mode !== 'display') return;
      const span = stage.querySelector('.conn-underline[data-source-index="' + openSourceIndex + '"]');
      const card = sourceCards.querySelector('[data-source-card="' + openSourceIndex + '"]');
      if (!span || !card) return;
      drawLine(span.getBoundingClientRect(), card.getBoundingClientRect());
    }

    function openSource(idx, spanEl) {
      if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
      openSourceIndex = idx;
      const sources = currentTurn ? (currentTurn.contextUsed || []) : [];
      renderSourceCards(sources);
      if (spanEl) {
        drawLine(spanEl.getBoundingClientRect(), sourceCards.querySelector('[data-source-card="' + idx + '"]').getBoundingClientRect());
      }
    }

    function renderInputMode() {
      mode = 'input';
      currentTurn = null;
      openSourceIndex = -1;
      clearLine();
      sourceCards.innerHTML = '';
      sourceCards.style.display = 'none';
      rightLabel.textContent = 'LINKED RECORDS · HISTORY';
      statusBadge.className = 'capture-badge';
      statusBadge.textContent = 'Ready';
      stage.className = 'stage input-mode';
      stage.innerHTML =
        '<form id="input-form" class="editorial-input">' +
        '<textarea id="stage-input" placeholder="Write a prompt…" rows="4" aria-label="Prompt"></textarea>' +
        '<div class="input-actions"><span class="hint">⌘ + Enter to send</span>' +
        '<button id="stage-send" class="up-arrow-btn" type="submit" title="Send">↑</button></div></form>';

      const form = document.getElementById('input-form');
      const inputEl = document.getElementById('stage-input');
      form.addEventListener('submit', function (e) {
        e.preventDefault();
        e.stopPropagation();
        const text = inputEl.value.trim();
        if (text) sendPrompt(text);
      });
      inputEl.addEventListener('click', function (e) { e.stopPropagation(); });
      inputEl.addEventListener('keydown', function (e) {
        if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
          e.preventDefault();
          form.dispatchEvent(new Event('submit', { cancelable: true }));
        }
      });
      stage.onclick = function () { inputEl.focus(); };
      inputEl.focus();
      renderHistory();
      updateSessionSummary();
    }

    function displayTurn(turnId) {
      const item = history.find(function (h) { return h.id === turnId; });
      if (!item) return;
      renderDisplay(item);
    }

    function renderDisplay(item) {
      mode = 'display';
      currentTurn = item;
      openSourceIndex = -1;
      clearLine();
      const sources = item.contextUsed || [];
      renderSourceCards(sources);
      renderHistory();

      statusBadge.className = 'capture-badge done';
      statusBadge.textContent = item.grade ? 'grade ' + item.grade : 'recorded';
      stage.className = 'stage display-mode';
      stage.innerHTML =
        '<div class="editorial">' +
        '<div class="prompt-label">Prompt · ' + escapeHtml(formatTime(item.ts)) + ' · ' + escapeHtml(item.providerLabel) + '</div>' +
        '<div class="display-prompt">' + escapeHtml(item.prompt) + '</div>' +
        '<div class="display-reply" id="display-reply">' + renderReplyWithUnderlines(item.reply, sources) + '</div>' +
        '<div class="clear-note">Hover an underlined phrase to trace its ledger source · click elsewhere to clear</div>' +
        '</div>';

      stage.querySelectorAll('.conn-underline').forEach(function (span) {
        const idx = Number(span.getAttribute('data-source-index'));
        span.addEventListener('mouseenter', function (e) {
          e.stopPropagation();
          openSource(idx, span);
        });
        span.addEventListener('mouseleave', function () {
          hideTimer = setTimeout(function () { clearLine(); }, 300);
        });
        span.addEventListener('click', function (e) {
          e.stopPropagation();
          openSource(idx, span);
        });
      });

      stage.onclick = function (e) {
        if (e.target.closest('.conn-underline')) return;
        renderInputMode();
      };
    }

    async function sendPrompt(text) {
      mode = 'busy';
      stage.className = 'stage input-mode';
      stage.innerHTML = '<div class="hint" style="font-size:16px;margin:0 auto">Thinking…</div>';
      statusBadge.textContent = 'inferring…';
      statusBadge.className = 'capture-badge recording';

      try {
        const res = await fetch('/api/chat', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ session_id: sessionId, model: selectedModel, prompt: text }),
        });
        const data = await res.json();
        if (!res.ok) throw new Error(data.error || 'request failed');

        const item = {
          id: uuid(),
          ts: Date.now(),
          prompt: text,
          reply: data.reply || '(empty reply)',
          providerLabel: data.providerLabel || data.provider,
          grade: data.record && data.record.reply_grade ? data.record.reply_grade.grade : '',
          promptId: data.record ? data.record.prompt_id : null,
          replyId: data.record ? data.record.reply_id : null,
          contextUsed: data.contextUsed || [],
        };
        history.push(item);
        renderDisplay(item);
        if (item.promptId || item.replyId) showToast('Recorded to ledger');
      } catch (err) {
        renderInputMode();
        showToast('Error: ' + err.message);
      }
    }

    newChatBtn.addEventListener('click', function () {
      sessionId = uuid();
      history = [];
      renderInputMode();
      showToast('Started a new chat');
    });

    endSessionBtn.addEventListener('click', async function () {
      try {
        await fetch('/api/session/end', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ session_id: sessionId }),
        });
        showToast('Session ended');
        sessionId = uuid();
        history = [];
        renderInputMode();
      } catch (err) {
        showToast('End session failed');
      }
    });

    filterInput.addEventListener('input', renderModels);
    document.addEventListener('keydown', function (e) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        appShell.classList.remove('left-collapsed');
        filterInput.focus();
        filterInput.select();
      }
      if (e.key === 'Escape' && mode === 'display') {
        renderInputMode();
      }
    });

    renderInputMode();
    updateSessionSummary();
    loadProviders();
    loadIdentity();
  }

  if (typeof document !== 'undefined') {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', init);
    } else {
      init();
    }
  }

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { escapeHtml: escapeHtml, renderReplyWithUnderlines: renderReplyWithUnderlines };
  }
})();
