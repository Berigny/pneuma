// Shared "Add provider" form for settings and the onboarding inference step.
// Presets contain base URLs. The model id is an optional manual override.

(function () {
  'use strict';

  const PRESETS = [
    { label: 'Groq', base_url: 'https://api.groq.com/openai/v1' },
    { label: 'OpenRouter', base_url: 'https://openrouter.ai/api/v1' },
    { label: 'NVIDIA NIM', base_url: 'https://integrate.api.nvidia.com/v1' },
    { label: 'Cloudflare Workers AI', base_url: 'https://api.cloudflare.com/client/v4/accounts/ACCOUNT_ID/ai/v1' },
    { label: 'Cerebras', base_url: 'https://api.cerebras.ai/v1' },
    { label: 'SambaNova Cloud', base_url: 'https://api.sambanova.ai/v1' },
    { label: 'Ollama (local)', base_url: 'http://localhost:11434/v1' },
    { label: 'vLLM (local)', base_url: 'http://localhost:8000/v1' },
    { label: 'SGLang (local)', base_url: 'http://localhost:30000/v1' },
    { label: 'Local gateway (9Router)', base_url: 'http://127.0.0.1:20128/v1', model: 'free-auto', remote: true },
    { label: 'Custom OpenAI-compatible', base_url: '' },
  ];

  function field(labelText, input) {
    const label = document.createElement('label');
    label.textContent = labelText;
    label.append(input);
    return label;
  }

  function createProviderForm(container, { onSaved } = {}) {
    const form = document.createElement('form');
    form.className = 'provider-add-form';
    const preset = document.createElement('select');
    preset.setAttribute('aria-label', 'Provider preset');
    for (const p of PRESETS) {
      const option = document.createElement('option');
      option.value = p.base_url;
      option.textContent = p.label;
      preset.append(option);
    }
    const baseUrl = document.createElement('input');
    baseUrl.placeholder = 'Base URL, e.g. https://api.groq.com/openai/v1';
    baseUrl.required = true;
    baseUrl.value = PRESETS[0].base_url;
    baseUrl.setAttribute('aria-label', 'Base URL');
    preset.addEventListener('change', () => {
      if (preset.value) baseUrl.value = preset.value;
      const chosen = PRESETS[preset.selectedIndex];
      model.value = chosen.model || '';
      remote.checked = chosen.remote === true;
      remote.disabled = chosen.remote === true;
    });
    const model = document.createElement('input');
    model.placeholder = 'Model id (from the provider)';
    const manual = document.createElement('details');
    const summary = document.createElement('summary');
    summary.textContent = 'Advanced · pin a model manually';
    manual.append(summary, field('Model id', model));
    model.setAttribute('aria-label', 'Model id');
    const key = document.createElement('input');
    key.type = 'password';
    key.placeholder = 'API key · uses the system keychain when available';
    key.setAttribute('aria-label', 'API key');
    key.autocomplete = 'off';
    const remote = document.createElement('input');
    remote.type = 'checkbox';
    remote.setAttribute('aria-label', 'Forwards to remote providers');
    const remoteField = field('Forwards to remote providers (a local gateway that routes online)', remote);
    const submit = document.createElement('button');
    submit.type = 'submit';
    submit.className = 'ob-primary';
    submit.textContent = 'Connect ↗';
    const status = document.createElement('p');
    status.className = 'ob-key-note';
    status.setAttribute('role', 'status');

    form.append(
      field('Preset', preset),
      field('Base URL', baseUrl),
      manual,
      field('API key (optional for local)', key),
      remoteField,
      submit,
      status,
    );
    container.replaceChildren(form);

    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      submit.disabled = true;
      status.textContent = 'Saving provider…';
      try {
        const res = await fetch('/api/providers/custom', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({
            label: preset.options[preset.selectedIndex].textContent === 'Custom OpenAI-compatible'
              ? (baseUrl.value.replace(/^https?:\/\//, '').split('/')[0] || 'Custom provider')
              : preset.options[preset.selectedIndex].textContent,
            base_url: baseUrl.value.trim(),
            ...(model.value.trim() ? { model: model.value.trim() } : { library: true }),
            api_key: key.value.trim(),
            ...(remote.checked || PRESETS[preset.selectedIndex].remote ? { remote: true } : {}),
          }),
        });
        const data = await res.json();
        if (!res.ok) throw new Error(data.error || 'Could not add provider');
        status.textContent = data.library
          ? data.count + ' discovered. Eligibility requires a verified evaluation.'
            + (key.value && !data.persistentKey ? ' Key available for this session only.' : '')
          : 'Added ' + data.label + '.';
        model.value = '';
        key.value = '';
        if (onSaved) onSaved(data);
      } catch (err) {
        status.textContent = err.message;
      } finally {
        submit.disabled = false;
      }
    });
    return form;
  }

  async function connectOpenRouter(model) {
    const res = await fetch('/api/connect/openrouter', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ model: model || 'auto' }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || 'OpenRouter connection failed');
    return data;
  }

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { createProviderForm, PRESETS, connectOpenRouter };
  } else {
    window.createProviderForm = createProviderForm;
    window.connectOpenRouter = connectOpenRouter;
  }
})();
