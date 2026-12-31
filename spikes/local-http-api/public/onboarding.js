// First-run setup wizard for Pneumeral. Prototype of the local Mac/Windows
// onboarding flow: vault, recovery key, inference provider, guided first record.
(() => {
  'use strict';

  const $ = id => document.getElementById(id);
  const SAMPLE_PROMPT = 'Who are you, and what can you recall from the record so far?';
  const PROVIDER_PREFERENCE = ['claude-api', 'ollama', 'openai-api', 'duck-ai', 'google-search-ai', 'mock'];
  const STEPS = [
    { title: 'Local first', copy: 'A signed record of your conversations, kept on this machine. No account, no cloud vault.' },
    { title: 'Your way back in', copy: 'One recovery key stands between you and a lost device. It is shown once, here.' },
    { title: 'Connected tools', copy: 'One record serves every client. The chat and its capture bridge are checked live, here.' },
    { title: 'Swappable engines', copy: 'Change provider whenever you like. The record — and who you are to it — stays yours.' },
    { title: 'Grounded answers', copy: 'Every reply can show the records it used. Shared wording is a reading aid, not proof.' },
  ];

  let data = null;
  let dialog = null;
  let step = 0;
  let selectedProvider = null;
  let lockEnabled = false;

  async function request(path, body) {
    const res = await fetch(path, body === undefined ? {} : {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
    });
    const json = await res.json();
    if (!res.ok) throw new Error(json.error || 'Request failed');
    return json;
  }

  function notify(message) {
    const toast = $('toast');
    if (!toast) return;
    toast.textContent = message;
    setTimeout(() => { toast.textContent = ''; }, 3200);
  }

  async function save(update) {
    const providers = data ? data.providers : undefined;
    data = await request('/api/onboarding', update);
    if (providers) data.providers = providers;
    return data;
  }

  function open() {
    if (!dialog) return;
    if (typeof dialog.showModal === 'function') {
      if (!dialog.open) dialog.showModal();
    } else {
      dialog.setAttribute('open', '');
    }
    render();
  }

  function close() {
    if (!dialog) return;
    if (typeof dialog.close === 'function' && dialog.open) dialog.close();
    else dialog.removeAttribute('open');
  }

  function el(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  }

  function primaryButton(label, onClick) {
    const btn = el('button', 'ob-primary', label);
    btn.type = 'button';
    btn.addEventListener('click', onClick);
    return btn;
  }

  function kicker(text) {
    return el('p', 'ob-kicker', text);
  }

  function headline(lines) {
    const h = el('h1');
    h.innerHTML = lines;
    return h;
  }

  function nextStep() {
    step = Math.min(STEPS.length - 1, step + 1);
    render();
  }

  function renderWelcome(content) {
    content.append(
      kicker('01 · Your vault'),
      headline('A memory that stays<br>on this machine.'),
      el('p', 'ob-lead', 'Pneumeral keeps a signed, local record of your conversations. No account, no cloud vault. The only network traffic is the inference provider you choose next.'),
    );
    const pathBox = el('div', 'ob-path');
    pathBox.append(el('span', null, 'Your vault'), el('code', null, data.vault_dir || 'local vault'));
    content.append(pathBox);

    const lockLabel = el('label', 'ob-check');
    const lock = el('input');
    lock.type = 'checkbox';
    lock.id = 'ob-lock';
    lock.checked = lockEnabled;
    lock.addEventListener('change', () => { lockEnabled = lock.checked; });
    const lockText = el('span', null, 'Ask for my device unlock before opening the vault');
    lockText.append(el('small', null, 'Saved as a preference in this prototype; enforced by the signed desktop app.'));
    lockLabel.append(lock, lockText);
    content.append(lockLabel);

    content.append(primaryButton('Set up my vault →', async () => {
      await save({ lock_enabled: lockEnabled });
      nextStep();
    }));
  }

  function renderRecovery(content) {
    content.append(
      kicker('02 · Recovery key'),
      headline('One key.<br>Shown once.'),
      el('p', 'ob-lead', 'If you lose this device, this key is the only way back into your record. Store it somewhere safe — it cannot be recovered for you.'),
    );
    const key = data.recovery_key;
    if (!key) {
      content.append(el('p', 'ob-note', 'This vault was created before onboarding, so no recovery key was retained for it. A fresh vault shows its key here.'));
      content.append(primaryButton('Continue →', nextStep));
      return;
    }

    const keyBlock = el('code', 'ob-key', key.replace(/(.{8})/g, '$1 ').trim());
    keyBlock.id = 'ob-key';
    content.append(keyBlock);

    const copy = el('button', 'ob-ghost', 'Copy key');
    copy.type = 'button';
    copy.addEventListener('click', () => {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(key).then(() => notify('Recovery key copied')).catch(() => notify('Copy failed — select the key text instead'));
      } else {
        notify('Select the key text and copy it manually');
      }
    });
    content.append(copy);

    const confirmLabel = el('label', 'ob-confirm');
    confirmLabel.append(el('span', null, 'Type the last 8 characters to confirm'));
    const confirmInput = el('input');
    confirmInput.id = 'ob-confirm-input';
    confirmInput.maxLength = 8;
    confirmInput.autocomplete = 'off';
    confirmInput.spellcheck = false;
    confirmLabel.append(confirmInput);

    const safeLabel = el('label', 'ob-check');
    const safe = el('input');
    safe.type = 'checkbox';
    safe.id = 'ob-safe';
    safeLabel.append(safe, el('span', null, 'I have stored the key somewhere safe'));

    const next = primaryButton('Continue →', async () => {
      await save({ recovery_acknowledged: true });
      nextStep();
    });
    next.id = 'ob-recovery-next';
    next.disabled = true;

    function validate() {
      const ok = confirmInput.value.trim().toLowerCase() === key.slice(-8).toLowerCase() && safe.checked;
      next.disabled = !ok;
      confirmInput.classList.toggle('ob-invalid', confirmInput.value.length === 8 && confirmInput.value.trim().toLowerCase() !== key.slice(-8).toLowerCase());
    }
    confirmInput.addEventListener('input', validate);
    safe.addEventListener('change', validate);
    content.append(confirmLabel, safeLabel, next);
  }

  function healthBadge(state) {
    const ok = state === 'healthy' || state === 'detected';
    const label = state === 'healthy' ? 'Healthy'
      : state === 'detected' ? 'Detected'
      : state === 'not-found' ? 'Not found'
      : state === 'not-configured' ? 'Not configured'
      : state === 'detected-unverified' ? 'Detected · unverified'
      : state === 'unreachable' ? 'Unreachable'
      : state === 'unhealthy' ? 'Unhealthy'
      : 'Unknown';
    return el('span', 'ob-health' + (ok ? ' ok' : ''), label);
  }

  function renderClients(content) {
    content.append(
      kicker('03 · Your tools'),
      headline('Everything talks<br>to the same record.'),
      el('p', 'ob-lead', 'This chat and its capture bridge are checked live. Other clients connect through the desktop trial plugin, and their approvals are always yours.'),
    );
    const list = el('div', 'ob-clients');
    list.id = 'ob-clients';
    list.append(el('p', 'ob-note', 'Checking tools and bridge…'));
    content.append(list);

    async function check() {
      list.replaceChildren(el('p', 'ob-note', 'Checking tools and bridge…'));
      try {
        const report = await request('/api/clients');
        list.replaceChildren();
        const rows = [
          { label: 'This chat', state: report.chat ? report.chat.state : 'unknown', note: 'The page you are using now.' },
          { label: 'Capture bridge', state: report.bridge ? report.bridge.state : 'unknown', note: 'Writes prompts and replies to your vault.' },
          ...(report.clients || []),
        ];
        for (const row of rows) {
          const item = el('div', 'ob-client');
          const state = row.state || (row.detected ? 'detected' : 'not-found');
          item.append(el('strong', null, row.label), healthBadge(state));
          const note = [row.version, row.note].filter(Boolean).join(' · ');
          item.append(el('small', null, note || ' '));
          list.append(item);
        }
      } catch (err) {
        list.replaceChildren(el('p', 'ob-note', 'Health check failed: ' + err.message));
      }
    }

    const recheck = el('button', 'ob-ghost', 'Re-check');
    recheck.type = 'button';
    recheck.addEventListener('click', check);
    content.append(primaryButton('Continue →', nextStep), recheck);
    check();
  }

  function renderProviders(content) {
    content.append(
      kicker('04 · Inference'),
      headline('Choose how<br>you want to think.'),
      el('p', 'ob-lead', 'Connect a library to set global preferences, choose a provider manually or use local recall. PII is pseudonymised before external inference and rebuilt on this machine. Prompts and replies are written to your local vault either way. Claude Code and Codex connect separately through the desktop trial plugin.'),
    );
    const list = el('div', 'ob-providers');
    const providers = (data.providers || []).slice().sort((a, b) => {
      const ia = PROVIDER_PREFERENCE.indexOf(a.id);
      const ib = PROVIDER_PREFERENCE.indexOf(b.id);
      return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib);
    });
    if (!providers.length) list.append(el('p', 'ob-note', 'No providers reported. You can still finish setup and choose one later in settings.'));
    for (const p of providers) {
      const btn = el('button', 'ob-provider' + (selectedProvider === p.id ? ' selected' : ''));
      btn.type = 'button';
      btn.dataset.provider = p.id;
      btn.disabled = p.available === false && p.kind !== 'api';
      const kind = p.kind === 'api' ? 'API' : p.kind === 'playwright' ? 'Browser' : 'Offline';
      btn.append(el('strong', null, p.label), el('span', 'ob-provider-kind', kind));
      const stateNote = p.available === false
        ? 'Needs an API key — select to add one'
        : p.kind === 'playwright'
          ? (p.connected ? 'Connected · session on this machine' : 'Ready · connect for a persistent session')
          : 'Ready';
      btn.append(el('small', null, stateNote));
      if (p.available === false && p.kind === 'api') {
        btn.addEventListener('click', () => showKeyForm(p));
      } else {
        btn.addEventListener('click', () => {
          selectedProvider = p.id;
          list.querySelectorAll('.ob-provider').forEach(node => node.classList.toggle('selected', node.dataset.provider === p.id));
          $('ob-provider-next').disabled = false;
          showConnectForm(p);
        });
      }
      list.append(btn);
    }
    content.append(list);
    const keyArea = el('div');
    keyArea.id = 'ob-key-area';
    content.append(keyArea);
    const current = providers.find(x => x.id === selectedProvider);
    if (current) showConnectForm(current);

    if (window.connectOpenRouter) {
      const orBtn = el('button', 'ob-ghost', 'Connect OpenRouter ↗');
      orBtn.type = 'button';
      orBtn.id = 'ob-connect-openrouter';
      orBtn.addEventListener('click', async () => {
        orBtn.disabled = true;
        orBtn.textContent = 'Approve in your browser…';
        try {
          const created = await window.connectOpenRouter(formHost.querySelector('[aria-label="Model id"]')?.value.trim() || 'auto');
          if (created.library) {
            await save({ completed: true });
            close();
            document.dispatchEvent(new Event('pneumeral:inference-preferences'));
            return;
          }
          data = await request('/api/onboarding');
          selectedProvider = created.id;
          render();
          notify('OpenRouter connected and selected');
        } catch (err) {
          orBtn.disabled = false;
          orBtn.textContent = 'Connect OpenRouter ↗';
          keyArea.append(el('p', 'ob-note', err.message));
        }
      });
      content.append(orBtn);
    }

    const addDetails = el('details', 'ob-add');
    addDetails.append(el('summary', null, 'Connect a model library or add a provider'));
    const formHost = el('div');
    addDetails.append(formHost);
    content.append(addDetails);
    if (window.createProviderForm) {
      window.createProviderForm(formHost, {
        onSaved: async (created) => {
          data = await request('/api/onboarding');
          if (created.library) {
            await save({ completed: true });
            close();
            document.dispatchEvent(new Event('pneumeral:inference-preferences'));
            return;
          }
          selectedProvider = created.id;
          render();
          notify(created.label + ' added and selected');
        },
      });
    }

    async function showKeyForm(p) {
      keyArea.replaceChildren(el('p', 'ob-note', 'Checking key custody…'));
      let info;
      try {
        info = await request('/api/provider-key?provider=' + encodeURIComponent(p.id));
      } catch (err) {
        keyArea.replaceChildren(el('p', 'ob-note', 'Key custody check failed: ' + err.message));
        return;
      }
      keyArea.replaceChildren();
      if (info.backend !== 'keychain') {
        keyArea.append(el('p', 'ob-note', 'Platform key custody is unavailable here. Set the key in the server environment instead; the wizard never writes it to a file.'));
        return;
      }
      const form = el('form', 'ob-key-form');
      const label = el('label', 'ob-confirm');
      label.append(el('span', null, 'API key for ' + p.label));
      const input = el('input');
      input.type = 'password';
      input.id = 'ob-api-key';
      input.autocomplete = 'off';
      input.required = true;
      label.append(input);
      const submitBtn = el('button', 'ob-primary', 'Save to Keychain');
      submitBtn.type = 'submit';
      form.append(label, submitBtn, el('p', 'ob-key-note', 'Stored in your macOS Keychain. Never written to a file.'));
      form.addEventListener('submit', async (event) => {
        event.preventDefault();
        submitBtn.disabled = true;
        try {
          await request('/api/provider-key', { provider: p.id, key: input.value.trim() });
          data = await request('/api/onboarding');
          selectedProvider = p.id;
          render();
          notify('Key saved to Keychain');
        } catch (err) {
          submitBtn.disabled = false;
          keyArea.append(el('p', 'ob-note', 'Could not save the key: ' + err.message));
        }
      });
      keyArea.append(form);
      input.focus();
    }

    function showConnectForm(p) {
      keyArea.replaceChildren();
      if (p.kind !== 'playwright') return;
      if (p.connected) {
        keyArea.append(el('p', 'ob-key-note', 'Connected. The signed-in profile stays on this machine.'));
        return;
      }
      const btn = el('button', 'ob-primary', 'Connect ' + p.label + ' ↗');
      btn.type = 'button';
      btn.id = 'ob-connect';
      keyArea.append(btn, el('p', 'ob-key-note', 'One click opens a browser window so you can sign in yourself. The session profile stays on this machine.'));
      btn.addEventListener('click', async () => {
        btn.disabled = true;
        btn.textContent = 'Opening browser… sign in if asked';
        try {
          await request('/api/connect', { provider: p.id });
          data = await request('/api/onboarding');
          selectedProvider = p.id;
          render();
          notify(p.label + ' connected');
        } catch (err) {
          btn.disabled = false;
          btn.textContent = 'Connect ' + p.label + ' ↗';
          keyArea.append(el('p', 'ob-note', 'Connection failed: ' + err.message));
        }
      });
    }

    const next = primaryButton('Use this provider →', async () => {
      if (selectedProvider) {
        await save({ provider: selectedProvider });
        document.dispatchEvent(new CustomEvent('pneumeral:select-model', { detail: selectedProvider }));
      }
      nextStep();
    });
    next.id = 'ob-provider-next';
    next.disabled = !selectedProvider;
    const recallOnly = el('button', 'ob-ghost', 'Use recall only');
    recallOnly.type = 'button';
    recallOnly.id = 'ob-recall-only';
    recallOnly.addEventListener('click', async () => {
      recallOnly.disabled = true;
      document.dispatchEvent(new Event('pneumeral:recall-only'));
      try {
        await save({ completed: true });
      } catch {
        notify('Recall only is on. Setup progress could not be saved.');
      } finally {
        close();
        $('stage-input')?.focus();
      }
    });
    content.append(next, recallOnly);
  }

  function renderTour(content) {
    content.append(
      kicker('05 · Your first record'),
      headline('Ask, then check<br>where it came from.'),
    );
    const tour = el('ul', 'ob-tour');
    const items = [
      ['Underlined phrases', ' link a reply to the exact records it used.'],
      ['Records ↗', ' opens those sources and the capture receipt for the turn.'],
      ['Your identity', ' — name, purpose, personality — guides every reply. Edit it in settings.'],
    ];
    for (const [strong, rest] of items) {
      const li = el('li');
      li.append(el('strong', null, strong), document.createTextNode(rest));
      tour.append(li);
    }
    content.append(tour);
    content.append(primaryButton('Try a sample prompt ↑', async () => {
      await save({ completed: true });
      close();
      const input = $('stage-input');
      if (input) {
        input.value = SAMPLE_PROMPT;
        input.dispatchEvent(new Event('input', { bubbles: true }));
        input.focus();
      }
    }));
    const skip = el('button', 'ob-ghost', 'Skip the tour');
    skip.type = 'button';
    skip.addEventListener('click', async () => {
      await save({ completed: true });
      close();
    });
    content.append(skip);
  }

  function render() {
    if (!dialog || !data) return;
    $('ob-step-count').textContent = '0' + (step + 1) + ' / 05';
    $('ob-side-title').textContent = STEPS[step].title;
    $('ob-side-copy').textContent = STEPS[step].copy;
    $('ob-back').disabled = step === 0;
    const dots = $('ob-dots');
    dots.replaceChildren();
    for (let i = 0; i < STEPS.length; i++) {
      dots.append(el('span', 'ob-dot' + (i === step ? ' active' : i < step ? ' done' : '')));
    }
    const content = $('ob-content');
    content.replaceChildren();
    if (step === 0) renderWelcome(content);
    else if (step === 1) renderRecovery(content);
    else if (step === 2) renderClients(content);
    else if (step === 3) renderProviders(content);
    else renderTour(content);
    content.scrollTop = 0;
  }

  function build() {
    dialog = el('dialog', 'ob');
    dialog.id = 'onboarding';
    dialog.setAttribute('aria-labelledby', 'ob-side-title');
    dialog.innerHTML =
      '<div class="ob-split">' +
        '<div class="ob-main">' +
          '<div class="ob-brandline"><strong>Pneumeral</strong><span>First-run setup</span></div>' +
          '<div id="ob-content" class="ob-content"></div>' +
          '<div class="ob-foot">' +
            '<button id="ob-back" type="button">← Back</button>' +
            '<div id="ob-dots" class="ob-dots"></div>' +
            '<button id="ob-later" type="button">Set up later</button>' +
          '</div>' +
        '</div>' +
        '<div class="ob-side night">' +
          '<div id="ob-step-count" class="ob-step-count">01 / 04</div>' +
          '<h2 id="ob-side-title"></h2>' +
          '<p id="ob-side-copy"></p>' +
          '<div class="ob-art" aria-hidden="true"></div>' +
        '</div>' +
      '</div>';
    document.body.append(dialog);
    const wave = $('wave');
    if (wave) {
      const art = wave.cloneNode(true);
      art.id = 'ob-wave';
      dialog.querySelector('.ob-art').append(art);
    }
    $('ob-back').addEventListener('click', () => { step = Math.max(0, step - 1); render(); });
    $('ob-later').addEventListener('click', close);
    const reopen = $('onboarding-open');
    if (reopen) {
      reopen.addEventListener('click', async () => {
        const settings = $('settings');
        if (settings && typeof settings.close === 'function') settings.close();
        step = 0;
        await refresh();
        if (data && data.state) open();
        else notify('Setup needs the capture bridge running');
      });
    }
  }

  function pickDefaultProvider() {
    const providers = (data && data.providers) || [];
    const usable = providers.filter(p => p.available !== false);
    const stored = providers.find(p => p.id === data.state.provider && p.available !== false);
    if (stored) return stored.id;
    for (const id of PROVIDER_PREFERENCE) {
      if (usable.some(p => p.id === id)) return id;
    }
    return usable.length ? usable[0].id : null;
  }

  async function refresh() {
    try {
      data = await request('/api/onboarding');
      if (data && data.state) {
        lockEnabled = Boolean(data.state.lock_enabled);
        selectedProvider = pickDefaultProvider();
      }
    } catch (_err) {
      data = null;
    }
  }

  async function init() {
    build();
    await refresh();
    if (data && data.available !== false && data.state && !data.state.completed) {
      open();
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
