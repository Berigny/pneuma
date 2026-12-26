(function () {
  'use strict';

  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function uuid() {
    if (typeof crypto !== 'undefined' && crypto.randomUUID) {
      return crypto.randomUUID();
    }
    return 's-' + Math.random().toString(36).slice(2, 10) + '-' + Date.now();
  }

  function init() {
    const select = document.getElementById('provider-select');
    const statusEl = document.getElementById('provider-status');
    const form = document.getElementById('prompt-form');
    const input = document.getElementById('prompt-input');
    const sendBtn = document.getElementById('send-button');
    const messages = document.getElementById('messages');
    const endBtn = document.getElementById('end-session');
    const sessionInfo = document.getElementById('session-info');

    const sessionId = uuid();
    if (sessionInfo) {
      sessionInfo.textContent = 'Session: ' + sessionId;
    }

    function appendMessage(role, text, meta) {
      const div = document.createElement('div');
      div.className = 'message ' + role;
      div.innerHTML = escapeHtml(text);
      if (meta) {
        const metaDiv = document.createElement('div');
        metaDiv.className = 'meta';
        metaDiv.textContent = meta;
        div.appendChild(metaDiv);
      }
      messages.appendChild(div);
      messages.scrollTop = messages.scrollHeight;
    }

    async function loadProviders() {
      try {
        const res = await fetch('/api/providers');
        const providers = await res.json();
        select.innerHTML = '';
        providers.forEach(function (p) {
          const option = document.createElement('option');
          option.value = p.id;
          option.textContent = p.label;
          select.appendChild(option);
        });
        statusEl.textContent = providers.length ? 'ready' : 'no providers';
      } catch (err) {
        statusEl.textContent = 'failed to load providers';
      }
    }

    form.addEventListener('submit', async function (e) {
      e.preventDefault();
      const prompt = input.value.trim();
      if (!prompt) return;

      const model = select.value || 'mock';
      appendMessage('user', prompt);
      input.value = '';
      sendBtn.disabled = true;
      statusEl.textContent = 'thinking...';

      try {
        const res = await fetch('/api/chat', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ session_id: sessionId, model: model, prompt: prompt }),
        });
        const data = await res.json();
        if (res.ok && data.reply) {
          let meta = data.providerLabel || data.provider || model;
          if (data.record && data.record.reply_grade && data.record.reply_grade.grade) {
            meta += ' · grade: ' + data.record.reply_grade.grade;
          }
          appendMessage('assistant', data.reply, meta);
        } else {
          appendMessage('assistant', 'Error: ' + (data.error || 'unknown error'));
        }
      } catch (err) {
        appendMessage('assistant', 'Error: ' + err.message);
      } finally {
        sendBtn.disabled = false;
        statusEl.textContent = 'ready';
      }
    });

    endBtn.addEventListener('click', async function () {
      try {
        await fetch('/api/session/end', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ session_id: sessionId }),
        });
        sessionInfo.textContent = 'Session ended: ' + sessionId;
      } catch (err) {
        sessionInfo.textContent = 'End session failed: ' + err.message;
      }
    });

    loadProviders();
  }

  if (typeof document !== 'undefined') {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', init);
    } else {
      init();
    }
  }

  // Export for tests.
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { escapeHtml: escapeHtml };
  }
})();
