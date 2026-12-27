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

  function init() {
    const filterInput = document.getElementById('model-filter');
    const groupsEl = document.getElementById('model-groups');
    const form = document.getElementById('prompt-form');
    const input = document.getElementById('prompt-input');
    const sendBtn = document.getElementById('send-button');
    const messages = document.getElementById('messages');
    const titleEl = document.getElementById('current-model-title');
    const statusBadge = document.getElementById('capture-status');
    const recordCards = document.getElementById('record-cards');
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
          body: JSON.stringify({
            name: idNameInput.value,
            purpose: idPurposeInput.value,
            personality: idPersonalityInput.value,
          }),
        });
        const saved = await res.json();
        renderIdentity(saved);
        identityForm.style.display = 'none';
        showToast('Identity updated');
      } catch (err) {
        showToast('Identity save failed');
      }
    });

    let providers = [];
    let selectedModel = 'mock';
    let sessionId = uuid();
    let turnCounter = 0;

    function showToast(msg) {
      toast.textContent = msg;
      toast.classList.add('show');
      setTimeout(function () { toast.classList.remove('show'); }, 2600);
    }

    function updateSessionSummary() {
      sessionSummary.innerHTML = '<div><strong>Session</strong></div><div style="margin-top:4px;word-break:break-all">' + escapeHtml(sessionId) + '</div><div style="margin-top:6px">Turns: ' + turnCounter + '</div>';
    }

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

    function appendMessage(role, text, meta) {
      const div = document.createElement('div');
      div.className = 'message ' + role;
      div.innerHTML = escapeHtml(text);
      if (meta) {
        const metaDiv = document.createElement('div');
        metaDiv.className = 'message-meta';
        const span = document.createElement('span');
        span.textContent = meta;
        metaDiv.appendChild(span);
        if (role === 'assistant') {
          const btn = document.createElement('button');
          btn.type = 'button';
          btn.className = 'copy-btn';
          btn.textContent = 'Copy';
          btn.addEventListener('click', function () {
            if (navigator.clipboard) navigator.clipboard.writeText(text);
            showToast('Copied reply');
          });
          metaDiv.appendChild(btn);
        }
        div.appendChild(metaDiv);
      }
      messages.appendChild(div);
      messages.scrollTop = messages.scrollHeight;
      return div;
    }

    function animateReply(fullText, providerLabel, gradeInfo, contextUsed) {
      const div = document.createElement('div');
      div.className = 'message assistant';
      const textSpan = document.createElement('span');
      div.appendChild(textSpan);
      messages.appendChild(div);
      messages.scrollTop = messages.scrollHeight;

      let idx = 0;
      const step = Math.max(3, Math.floor(fullText.length / 40));
      function tick() {
        idx = Math.min(fullText.length, idx + step);
        textSpan.textContent = fullText.slice(0, idx);
        messages.scrollTop = messages.scrollHeight;
        if (idx < fullText.length) {
          setTimeout(tick, 14);
        } else {
          const meta = document.createElement('div');
          meta.className = 'message-meta';
          let text = providerLabel + (gradeInfo ? ' · ' + gradeInfo : '');
          if (contextUsed && contextUsed.length) {
            text += ' · ' + contextUsed.length + ' ledger source' + (contextUsed.length === 1 ? '' : 's');
          }
          meta.textContent = text;
          div.appendChild(meta);
          if (contextUsed && contextUsed.length) {
            const src = document.createElement('div');
            src.style.cssText = 'margin-top:6px;font-size:11px;color:#656d76;';
            src.textContent = 'Sources: ' + contextUsed.map(function (s) { return s.kind + ' ' + s.id.slice(0, 12) + '…'; }).join(', ');
            div.appendChild(src);
          }
        }
      }
      tick();
    }

    function addRecordCard(data, promptText, replyText) {
      const color = PALETTE[(turnCounter - 1) % PALETTE.length];
      const card = document.createElement('div');
      card.className = 'record-card';
      card.style.borderLeftColor = color;

      let html = '<div class="rc-title">' + escapeHtml(data.providerLabel || data.provider) + ' · ' + escapeHtml(data.model) + '</div>';
      if (data.record) {
        html += '<div class="rc-id">prompt: ' + escapeHtml((data.record.prompt_id || '').slice(0, 18)) + '…</div>';
        html += '<div class="rc-id">reply: ' + escapeHtml((data.record.reply_id || '').slice(0, 18)) + '…</div>';
        if (data.record.reply_grade && data.record.reply_grade.grade) {
          html += '<div class="rc-id" style="margin-top:4px">grade: ' + escapeHtml(data.record.reply_grade.grade) + ' (' + escapeHtml(data.record.reply_grade.score) + ')</div>';
        }
      } else {
        html += '<div class="rc-id">not recorded</div>';
      }
      card.innerHTML = html;
      recordCards.prepend(card);
    }

    form.addEventListener('submit', async function (e) {
      if (e) e.preventDefault();
      const prompt = input.value.trim();
      if (!prompt) return;

      const model = selectedModel;
      appendMessage('user', prompt);
      input.value = '';
      sendBtn.disabled = true;
      statusBadge.textContent = 'inferring…';
      statusBadge.className = 'capture-badge recording';

      try {
        const res = await fetch('/api/chat', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ session_id: sessionId, model: model, prompt: prompt }),
        });
        const data = await res.json();
        if (!res.ok) {
          throw new Error(data.error || 'request failed');
        }
        turnCounter += 1;
        updateSessionSummary();
        const gradeInfo = data.record && data.record.reply_grade ? 'grade: ' + data.record.reply_grade.grade : '';
        animateReply(data.reply || '(empty reply)', data.providerLabel || data.provider, gradeInfo, data.contextUsed);
        addRecordCard(data, prompt, data.reply || '');
        statusBadge.textContent = data.record ? 'recorded to ledger' : 'reply received';
        statusBadge.className = 'capture-badge done';
        if (data.record) showToast('Prompt & reply recorded to ledger');
      } catch (err) {
        appendMessage('assistant', 'Error: ' + err.message);
        statusBadge.textContent = 'error';
        statusBadge.className = 'capture-badge';
      } finally {
        sendBtn.disabled = false;
        input.focus();
      }
    });

    input.addEventListener('keydown', function (e) {
      if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        e.preventDefault();
        form.dispatchEvent(new Event('submit', { cancelable: true }));
      }
    });

    filterInput.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') {
        filterInput.value = '';
        filterInput.blur();
        renderModels();
      }
    });

    filterInput.addEventListener('input', renderModels);

    newChatBtn.addEventListener('click', function () {
      sessionId = uuid();
      turnCounter = 0;
      messages.innerHTML = '';
      recordCards.innerHTML = '';
      updateSessionSummary();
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
        turnCounter = 0;
        updateSessionSummary();
      } catch (err) {
        showToast('End session failed');
      }
    });

    document.addEventListener('keydown', function (e) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        filterInput.focus();
        filterInput.select();
      }
    });

    updateSessionSummary();
    loadProviders();
    loadIdentity();
    input.focus();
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
