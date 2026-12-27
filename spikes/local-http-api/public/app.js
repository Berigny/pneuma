(function () {
  'use strict';

  const PALETTE = ['#7c3aed', '#3b82f6', '#10b981', '#f59e0b', '#ef4444', '#8b5cf6', '#06b6d4'];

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
      const d = new Date(ts);
      return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    } catch (_e) {
      return '';
    }
  }

  function init() {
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
    let turnCounter = 0;
    let mode = 'input';
    let history = [];
    let currentTurn = null;
    let selectedSourceId = null;

    function showToast(msg) {
      toast.textContent = msg;
      toast.classList.add('show');
      setTimeout(function () { toast.classList.remove('show'); }, 2400);
    }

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

    editIdentityBtn.addEventListener('click', async function () {
      try {
        const res = await fetch('/api/identity');
        const id = await res.json();
        idNameInput.value = id.name || '';
        idPurposeInput.value = id.purpose || '';
        idPersonalityInput.value = id.personality || '';
      } catch (_err) {}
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
            titleEl.textContent = p.label;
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
          titleEl.textContent = providers[0].label;
        }
        renderModels();
      } catch (err) {
        groupsEl.innerHTML = '<div class="nav-item muted">Failed to load models</div>';
      }
    }

    function renderHistory() {
      historyCards.innerHTML = '';
      // Chronological (date) order, oldest first.
      const sorted = history.slice().sort(function (a, b) { return a.ts - b.ts; });
      sorted.forEach(function (item, idx) {
        const card = document.createElement('div');
        card.className = 'record-card' + (currentTurn && currentTurn.id === item.id ? ' selected' : '');
        card.style.borderLeftColor = PALETTE[idx % PALETTE.length];
        card.setAttribute('data-history-id', item.id);
        const snippet = (item.reply || '').replace(/\s+/g, ' ').slice(0, 90);
        card.innerHTML =
          '<div class="rc-title">' + escapeHtml(formatTime(item.ts)) + ' · ' + escapeHtml(item.providerLabel) + '</div>' +
          '<div class="rc-skim">' + escapeHtml(snippet) + (item.reply && item.reply.length > 90 ? '…' : '') + '</div>' +
          (item.grade ? '<div class="rc-id">grade ' + escapeHtml(item.grade) + '</div>' : '');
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
        rightLabel.textContent = 'CONVERSATION HISTORY';
        return;
      }
      rightLabel.textContent = 'SOURCES & HISTORY';
      sources.forEach(function (s, i) {
        const card = document.createElement('div');
        card.className = 'record-card' + (selectedSourceId === s.id ? ' selected' : '');
        card.id = 'source-card-' + i;
        card.style.borderLeftColor = PALETTE[i % PALETTE.length];
        let html = '<div class="rc-title">' + escapeHtml(s.kind) + ' · ' + escapeHtml(s.grade || '') + '</div>';
        html += '<div class="rc-id">' + escapeHtml(s.id) + '</div>';
        if (s.text) {
          html += '<div class="rc-quote">' + escapeHtml(s.text.slice(0, 240)) + (s.text.length > 240 ? '…' : '') + '</div>';
        }
        card.innerHTML = html;
        card.addEventListener('click', function (e) {
          e.stopPropagation();
          selectedSourceId = s.id;
          renderSourceCards(sources);
          highlightSourceCard(i);
        });
        sourceCards.appendChild(card);
      });
    }

    function highlightSourceCard(index) {
      const cards = sourceCards.querySelectorAll('.record-card');
      cards.forEach(function (c) { c.classList.remove('selected'); });
      if (cards[index]) {
        cards[index].classList.add('selected');
        cards[index].scrollIntoView({ behavior: 'smooth', block: 'center' });
      }
    }

    function findHistoryIndexBySourceId(sourceId) {
      for (let i = 0; i < history.length; i++) {
        const h = history[i];
        if (h.replyId === sourceId || h.promptId === sourceId) return i;
      }
      return -1;
    }

    function renderInputMode() {
      mode = 'input';
      currentTurn = null;
      selectedSourceId = null;
      sourceCards.innerHTML = '';
      rightLabel.textContent = 'CONVERSATION HISTORY';
      statusBadge.className = 'capture-badge';
      statusBadge.textContent = 'Ready';
      stage.className = 'stage input-mode';
      stage.innerHTML =
        '<form id="input-form" class="input-box">' +
        '<textarea id="stage-input" placeholder="Ask anything..." rows="4" aria-label="Prompt"></textarea>' +
        '<div class="input-footer"><span class="hint">Click away to clear · ⌘ + Enter to send</span>' +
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
      stage.onclick = function () {
        inputEl.focus();
      };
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
      selectedSourceId = null;
      const sources = item.contextUsed || [];
      // Also include a fallback reference card for sources we can match.
      renderSourceCards(sources);
      renderHistory();

      statusBadge.className = 'capture-badge done';
      const gradeText = item.grade ? 'grade: ' + item.grade : 'recorded';
      statusBadge.textContent = gradeText;

      stage.className = 'stage display-mode';
      const promptDiv = '<div class="display-prompt">' + escapeHtml(item.prompt) + '</div>';
      const replyDiv = '<div class="display-reply" id="display-reply"></div>';

      // Build sources line with underlined links.
      let linksHtml = '';
      if (sources.length) {
        linksHtml = '<div class="sources-line">Connections: ' +
          sources.map(function (s, idx) {
            return '<button type="button" class="connection-link" data-source-index="' + idx + '">' + escapeHtml(s.kind + ' ' + (idx + 1)) + '</button>';
          }).join(' · ') +
          '</div>';
      }

      stage.innerHTML =
        '<div class="display-card">' +
        '<div class="display-meta">' + escapeHtml(formatTime(item.ts)) + ' · ' + escapeHtml(item.providerLabel) + ' · ' + escapeHtml(gradeText) + '</div>' +
        promptDiv + replyDiv + linksHtml +
        '<div class="clear-note">Click the reply or background to clear and return to history.</div>' +
        '</div>';

      document.getElementById('display-reply').textContent = item.reply;

      // Attach underline link handlers (stop propagation so click does not clear).
      stage.querySelectorAll('.connection-link').forEach(function (btn) {
        btn.addEventListener('click', function (e) {
          e.stopPropagation();
          const idx = Number(btn.getAttribute('data-source-index'));
          const s = sources[idx];
          if (!s) return;
          selectedSourceId = s.id;
          renderSourceCards(sources);
          highlightSourceCard(idx);

          // Also highlight the corresponding history entry if matched.
          const hi = findHistoryIndexBySourceId(s.id);
          if (hi >= 0) {
            const cards = historyCards.querySelectorAll('.record-card');
            cards.forEach(function (c) { c.classList.remove('selected'); });
            const sorted = history.slice().sort(function (a, b) { return a.ts - b.ts; });
            const target = sorted[hi];
            const targetCard = historyCards.querySelector('[data-history-id="' + target.id + '"]');
            if (targetCard) {
              targetCard.classList.add('selected');
              targetCard.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
            }
          }
        });
      });

      stage.onclick = function (e) {
        if (e.target.closest('.connection-link')) return;
        renderInputMode();
      };
    }

    async function sendPrompt(text) {
      mode = 'busy';
      stage.className = 'stage input-mode';
      stage.innerHTML = '<div class="hint" style="font-size:16px">Thinking…</div>';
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

        turnCounter += 1;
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
          record: data.record,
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
      turnCounter = 0;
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
    module.exports = { escapeHtml: escapeHtml };
  }
})();
