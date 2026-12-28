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

  function btnLayers(label, icon) {
    var ic = icon ? '<span>' + icon + '</span>' : '';
    var inner = '<span>' + label + '</span>' + ic;
    return '<span class="b-base">' + inner + '</span><span class="b-reveal" aria-hidden="true">' + inner + '</span>';
  }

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

  function formatPlainSegment(text) {
    return escapeHtml(text)
      .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
      .replace(/`([^`]+)`/g, '<code class="inline-code">$1</code>');
  }

  function renderReplyWithUnderlines(reply, sources) {
    const ranges = findConnectionRanges(reply, sources);
    let html = '';
    let pos = 0;
    ranges.forEach(function (r) {
      html += formatPlainSegment(reply.slice(pos, r.start));
      html += '<span class="conn-underline" data-source-index="' + r.idx + '">' + escapeHtml(reply.slice(r.start, r.end)) + '</span>';
      pos = r.end;
    });
    html += formatPlainSegment(reply.slice(pos));
    return html;
  }

  function init() {
    const appShell = document.getElementById('app-shell');
    const toggleLeft = document.getElementById('toggle-left');
    const filterInput = document.getElementById('model-filter');
    const groupsEl = document.getElementById('model-groups');
    const quickModelsEl = document.getElementById('quick-models');
    const stage = document.getElementById('stage');
    const titleEl = document.getElementById('current-model-title');
    const statusBadge = document.getElementById('capture-status');
    const captureWrap = document.querySelector('.capture-wrap');
    const sourceCards = document.getElementById('source-cards');
    const historyCards = document.getElementById('history-cards');
    const sourceCount = document.getElementById('source-count');
    const historyCount = document.getElementById('history-count');
    const rightLabel = document.getElementById('right-label');
    const sessionSummary = document.getElementById('session-summary');
    const newChatBtn = document.getElementById('new-chat-btn');
    const endSessionBtn = document.getElementById('end-session-btn');
    const openIdentityLink = document.getElementById('open-identity-link');
    const topIdentityName = document.getElementById('top-identity-name');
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
    let userPickedModel = false;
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

    function setCaptureState(state, text) {
      statusBadge.textContent = text;
      statusBadge.className = 'capture-badge' + (state ? ' ' + state : '');
      if (captureWrap) captureWrap.className = 'capture-wrap' + (state ? ' ' + state : '');
    }

    function clearLine() {
      connSvg.innerHTML = '';
      stage.querySelectorAll('.conn-underline.active').forEach(function (el) {
        el.classList.remove('active');
      });
    }

    function drawLine(fromRect, toRect) {
      if (!fromRect || !toRect) return;
      const x1 = fromRect.right + 4;
      const y1 = fromRect.top + fromRect.height / 2;
      const x2 = toRect.left;
      const y2 = toRect.top + 24;
      const dx = Math.max(60, (x2 - x1) * 0.55);
      const d = `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
      connSvg.innerHTML =
        `<path d="${d}" fill="none" stroke="#101010" stroke-width="1.6"/>` +
        `<circle cx="${x1}" cy="${y1}" r="3" fill="#101010"/>` +
        `<rect x="${x2 - 3}" y="${y2 - 3}" width="6" height="6" fill="#101010"/>`;
    }

    toggleLeft.addEventListener('click', function (e) {
      e.stopPropagation();
      appShell.classList.toggle('left-collapsed');
    });

    function updateSessionSummary() {
      sessionSummary.innerHTML =
        '<strong>SESSION</strong><br>' +
        escapeHtml(sessionId) + '<br>' +
        history.length + (history.length === 1 ? ' entry' : ' entries');
      if (historyCount) historyCount.textContent = '(' + history.length + ')';
    }

    function renderIdentity(id) {
      const name = id.name || 'Pneumeral';
      identityNameEl.textContent = name;
      identityPurposeEl.textContent = id.purpose || '';
      identityPersonalityEl.textContent = id.personality || '';
      if (topIdentityName) topIdentityName.textContent = name;
      const statIdentity = document.getElementById('stat-identity-val');
      if (statIdentity) statIdentity.textContent = name;
    }

    async function loadIdentity() {
      try {
        const res = await fetch('/api/identity');
        if (res.ok) renderIdentity(await res.json());
      } catch (_err) {}
    }

    function openIdentityEditor() {
      appShell.classList.remove('left-collapsed');
      fetch('/api/identity').then(function (r) { return r.json(); }).then(function (id) {
        idNameInput.value = id.name || '';
        idPurposeInput.value = id.purpose || '';
        idPersonalityInput.value = id.personality || '';
      }).catch(function () {});
      identityForm.style.display = 'block';
      idNameInput.focus();
    }

    editIdentityBtn.addEventListener('click', function () {
      if (identityForm.style.display === 'block') {
        identityForm.style.display = 'none';
        return;
      }
      openIdentityEditor();
    });

    openIdentityLink.addEventListener('click', openIdentityEditor);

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
        const group = p.kind === 'api' ? 'API models' : p.kind === 'playwright' ? 'Browser · Playwright' : 'Offline models';
        if (!groups[group]) groups[group] = [];
        groups[group].push(p);
      });
      return groups;
    }

    function selectModel(id) {
      selectedModel = id;
      userPickedModel = true;
      const p = providers.find(function (x) { return x.id === selectedModel; });
      titleEl.textContent = p ? p.label : 'Pneumeral';
      const statModel = document.getElementById('stat-model-val');
      if (statModel) statModel.textContent = p ? p.label : selectedModel;
      renderModels();
    }

    function renderQuickModels() {
      if (!quickModelsEl) return;
      const preferredOrder = ['claude-api', 'duck-ai', 'ollama', 'google-search-ai', 'openai-api', 'mock'];
      const quick = providers.slice().sort(function (a, b) {
        const ia = preferredOrder.indexOf(a.id);
        const ib = preferredOrder.indexOf(b.id);
        return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib);
      }).slice(0, 4);
      quickModelsEl.innerHTML = '';
      quick.forEach(function (p) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'quick-model-btn' + (p.id === selectedModel ? ' active' : '');
        btn.textContent = p.label;
        btn.setAttribute('data-quick-model', p.id);
        btn.addEventListener('click', function (e) {
          e.stopPropagation();
          selectModel(p.id);
        });
        quickModelsEl.appendChild(btn);
      });
    }

    function renderModels() {
      const filter = filterInput.value.trim().toLowerCase();
      const filtered = providers.filter(function (p) {
        return p.label.toLowerCase().indexOf(filter) >= 0 || p.id.toLowerCase().indexOf(filter) >= 0;
      });
      const groups = groupProviders(filtered);
      groupsEl.innerHTML = '';
      const keys = Object.keys(groups);
      if (!keys.length) {
        groupsEl.innerHTML = '<div class="model-empty">No matching models.</div>';
      }
      keys.forEach(function (label) {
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
            selectModel(p.id);
          });
          groupsEl.appendChild(btn);
        });
      });
      renderQuickModels();
    }

    async function loadProviders() {
      try {
        const res = await fetch('/api/providers');
        providers = await res.json();
        if (!userPickedModel && providers.find(function (p) { return p.id === 'claude-api'; })) {
          selectedModel = 'claude-api';
        } else if (!providers.find(function (p) { return p.id === selectedModel; }) && providers.length) {
          selectedModel = providers[0].id;
        }
        const p = providers.find(function (x) { return x.id === selectedModel; });
        titleEl.textContent = p ? p.label : 'Pneumeral';
        const statModel = document.getElementById('stat-model-val');
        if (statModel) statModel.textContent = p ? p.label : selectedModel;
        renderModels();
      } catch (err) {
        groupsEl.innerHTML = '<div class="model-empty">Failed to load models</div>';
      }
    }

    function renderHistory() {
      historyCards.innerHTML = '';
      if (historyCount) historyCount.textContent = '(' + history.length + ')';
      const sorted = history.slice().sort(function (a, b) { return a.ts - b.ts; });
      sorted.forEach(function (item) {
        const isCurrent = currentTurn && currentTurn.id === item.id;
        const card = document.createElement('div');
        card.className = 'record-card' + (isCurrent ? ' open' : '');
        card.setAttribute('data-history-id', item.id);
        const snippet = (item.reply || '').replace(/\s+/g, ' ').slice(0, 96);
        card.innerHTML =
          '<div class="rc-top">' +
            '<div class="rc-title-wrap"><span class="rc-marker"></span><span class="rc-title">' + escapeHtml(formatTime(item.ts)) + ' · ' + escapeHtml(item.providerLabel) + '</span></div>' +
            '<span class="rc-chevron"></span>' +
          '</div>' +
          '<div class="rc-skim">' + escapeHtml(snippet) + (item.reply && item.reply.length > 96 ? '…' : '') + '</div>';
        card.addEventListener('click', function (e) {
          e.stopPropagation();
          displayTurn(item.id);
        });
        historyCards.appendChild(card);
      });
    }

    function renderSourceCards(sources) {
      sourceCards.innerHTML = '';
      if (sourceCount) sourceCount.textContent = '(' + (sources ? sources.length : 0) + ')';
      if (!sources || !sources.length) {
        sourceCards.style.display = 'none';
        return;
      }
      sourceCards.style.display = 'flex';
      sources.forEach(function (s, idx) {
        const open = idx === openSourceIndex;
        const card = document.createElement('div');
        card.className = 'record-card' + (open ? ' open' : '');
        card.setAttribute('data-source-card', String(idx));
        const num = ('0' + (idx + 1)).slice(-2);
        let html =
          '<div class="rc-top">' +
            '<div class="rc-title-wrap"><span class="rc-marker"></span><span class="rc-title">' + num + ' · ' + escapeHtml(s.kind) + (s.grade ? ' · ' + escapeHtml(s.grade) : '') + '</span></div>' +
            '<span class="rc-chevron"></span>' +
          '</div>';
        if (open) {
          html += '<div class="rc-quote">' + escapeHtml(s.text || '') + '</div>';
          html += '<div class="rc-id">' + escapeHtml(s.id) + '</div>';
        } else {
          const skim = (s.text || '').replace(/\s+/g, ' ').slice(0, 92);
          html += '<div class="rc-skim">' + escapeHtml(skim) + ((s.text || '').length > 92 ? '…' : '') + '</div>';
        }
        card.innerHTML = html;
        card.addEventListener('mouseenter', function (e) {
          e.stopPropagation();
          if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
        });
        card.addEventListener('click', function (e) {
          e.stopPropagation();
          openSourceIndex = open ? -1 : idx;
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
      span.classList.add('active');
      drawLine(span.getBoundingClientRect(), card.getBoundingClientRect());
    }

    function openSource(idx, spanEl) {
      if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
      openSourceIndex = idx;
      const sources = currentTurn ? (currentTurn.contextUsed || []) : [];
      renderSourceCards(sources);
      stage.querySelectorAll('.conn-underline').forEach(function (el) {
        el.classList.toggle('active', Number(el.getAttribute('data-source-index')) === idx);
      });
      const card = sourceCards.querySelector('[data-source-card="' + idx + '"]');
      if (spanEl && card) {
        drawLine(spanEl.getBoundingClientRect(), card.getBoundingClientRect());
      }
    }

    function renderInputMode() {
      mode = 'input';
      currentTurn = null;
      openSourceIndex = -1;
      clearLine();
      sourceCards.innerHTML = '';
      sourceCards.style.display = 'none';
      if (sourceCount) sourceCount.textContent = '(0)';
      rightLabel.textContent = 'LINKED RECORDS';
      setCaptureState('', 'Ready');
      const p = providers.find(function (x) { return x.id === selectedModel; });
      const modelLabel = p ? p.label : selectedModel;
      const identityLabel = identityNameEl.textContent || 'Pneumeral';
      stage.className = 'stage input-mode';
      stage.innerHTML =
        '<div class="hero-topline"><span class="hero-kicker">Prompt</span><span>Ledger recall active</span></div>' +
        '<div class="hero-block">' +
          '<form id="input-form" class="editorial-input">' +
            '<textarea id="stage-input" class="hero-textarea" placeholder="What does the record hold?" rows="2" aria-label="Prompt"></textarea>' +
            '<div class="input-actions">' +
              '<button id="stage-send" class="b-btn up-arrow-btn" type="submit" title="Send prompt" aria-label="Send prompt">' +
                '<span class="b-base">↑</span><span class="b-reveal" aria-hidden="true">↑</span>' +
              '</button>' +
              '<button id="stage-clear" class="b-btn b-ghost" type="button">' + btnLayers('Clear', '↗') + '</button>' +
            '</div>' +
          '</form>' +
          '<p class="hero-copy">Every prompt and reply is written to the local ledger. <strong>Hover underlined phrases</strong> on a reply to trace them back to recorded sources.</p>' +
        '</div>' +
        '<div class="stats-strip">' +
          '<div class="stat-cell"><div class="stat-num">' + history.length + '</div><div class="stat-label">Turns this session</div></div>' +
          '<div class="stat-cell"><div class="stat-num" id="stat-model-val">' + escapeHtml(modelLabel) + '</div><div class="stat-label">Inference engine</div></div>' +
          '<div class="stat-cell"><div class="stat-num" id="stat-identity-val">' + escapeHtml(identityLabel) + '</div><div class="stat-label">Identity on record</div></div>' +
        '</div>';

      const form = document.getElementById('input-form');
      const inputEl = document.getElementById('stage-input');
      const clearBtn = document.getElementById('stage-clear');

      function autosize() {
        inputEl.style.height = 'auto';
        inputEl.style.height = Math.min(320, Math.max(124, inputEl.scrollHeight || 124)) + 'px';
      }
      inputEl.addEventListener('input', autosize);

      form.addEventListener('submit', function (e) {
        e.preventDefault();
        e.stopPropagation();
        const text = inputEl.value.trim();
        if (text) sendPrompt(text);
      });
      clearBtn.addEventListener('click', function (e) {
        e.stopPropagation();
        inputEl.value = '';
        autosize();
        inputEl.focus();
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

      setCaptureState('done', item.grade ? 'grade ' + item.grade : 'recorded');
      stage.className = 'stage display-mode';
      stage.innerHTML =
        '<div class="editorial">' +
        '<div class="display-topline"><span class="hero-kicker">Reply</span><span>' + escapeHtml(item.providerLabel) + '</span></div>' +
        '<div class="prompt-label">Prompt · ' + escapeHtml(formatTime(item.ts)) + '</div>' +
        '<div class="display-prompt">' + escapeHtml(item.prompt) + '</div>' +
        '<div class="display-reply" id="display-reply">' + renderReplyWithUnderlines(item.reply, sources) + '</div>' +
        '<div class="display-footer">' +
          '<span class="clear-note">Hover an underline to trace its source · click background or Esc to clear</span>' +
          '<button id="new-prompt-btn" type="button" class="b-btn b-ghost">' + btnLayers('New prompt', '↗') + '</button>' +
        '</div>' +
        '</div>';

      document.getElementById('new-prompt-btn').addEventListener('click', function (e) {
        e.stopPropagation();
        renderInputMode();
      });

      stage.querySelectorAll('.conn-underline').forEach(function (span) {
        const idx = Number(span.getAttribute('data-source-index'));
        span.addEventListener('mouseenter', function (e) {
          e.stopPropagation();
          openSource(idx, span);
        });
        span.addEventListener('mouseleave', function () {
          hideTimer = setTimeout(function () {
            openSourceIndex = -1;
            renderSourceCards(sources);
            clearLine();
          }, 350);
        });
        span.addEventListener('click', function (e) {
          e.stopPropagation();
          openSource(idx, span);
        });
      });

      stage.onclick = function (e) {
        if (e.target.closest('.conn-underline') || e.target.closest('button')) return;
        renderInputMode();
      };
    }

    async function sendPrompt(text) {
      mode = 'busy';
      stage.className = 'stage input-mode';
      const p = providers.find(function (x) { return x.id === selectedModel; });
      stage.innerHTML =
        '<div class="busy-headline"><span class="dim">Reading the ledger,</span><span class="solid">thinking…</span></div>' +
        '<div class="busy-sub">' + escapeHtml(p ? p.label : selectedModel) + ' · disposable turn</div>';
      setCaptureState('recording', 'inferring…');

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
        appShell.classList.toggle('left-collapsed');
        if (!appShell.classList.contains('left-collapsed')) {
          filterInput.focus();
          filterInput.select();
        }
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
