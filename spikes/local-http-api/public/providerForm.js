// Shared "Add provider" form for settings and the onboarding inference step.
// Presets carry base URLs only; model ids are typed by the person, never
// hardcoded (AGENTS.md forbids model names in code and docs).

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
    });
    const model = document.createElement('input');
    model.placeholder = 'Model id (from the provider)';
    model.required = true;
    model.setAttribute('aria-label', 'Model id');
    const key = document.createElement('input');
    key.type = 'password';
    key.placeholder = 'API key — stored in Keychain, never in a file';
    key.setAttribute('aria-label', 'API key');
    key.autocomplete = 'off';
    const submit = document.createElement('button');
    submit.type = 'submit';
    submit.className = 'ob-primary';
    submit.textContent = 'Add provider ↗';
    const status = document.createElement('p');
    status.className = 'ob-key-note';
    status.setAttribute('role', 'status');

    form.append(
      field('Preset', preset),
      field('Base URL', baseUrl),
      field('Model id', model),
      field('API key (optional for local)', key),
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
            model: model.value.trim(),
            api_key: key.value.trim(),
          }),
        });
        const data = await res.json();
        if (!res.ok) throw new Error(data.error || 'Could not add provider');
        status.textContent = 'Added ' + data.label + '.';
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

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { createProviderForm, PRESETS };
  } else {
    window.createProviderForm = createProviderForm;
  }
})();
