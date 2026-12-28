// A self-contained demonstration. Open the exported file or serve it on loopback.
// Only this copy of the client has a synthetic transport. No vault or provider.
import { createServer } from 'node:http';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

function demo() {
  const turns = [
    ['Where are we holding the field workshop?',
      'At the North Quay studio, on the second floor. The entrance is on the river side of the building.',
      ['The venue is the North Quay studio, on the second floor. Use the entrance facing the river.']],
    ['What should participants bring?',
      'A notebook and a soft pencil will be enough. We’ll supply the sample sheets and tracing paper.',
      ['Participants should bring a notebook and a soft pencil. We have the paper covered.']],
    ['How much time have we set aside for the walk?',
      'Allow forty minutes for the walk. That leaves time to stop and draw at the footbridge before returning to the studio.',
      ['Keep forty minutes for the walk. Stop by the footbridge on the return leg.']],
    ['Did we settle on a paper stock?',
      'We’re using uncoated ivory paper for the field notes. The cover will be a heavier stock in the same colour.',
      ['Use uncoated ivory paper for the field notes. Keep the heavier cover the same colour.']],
    ['What time are we opening the doors?',
      'Doors open at 9:30 am. The first session starts at ten, so there’s half an hour for coffee and arrivals.',
      ['Doors open at 9:30 am. The workshop itself begins at ten.']],
    ['What’s the plan if it rains?',
      'We’ll move the drawing session to the covered courtyard. The start time stays the same.\n\nThe studio has a spare set of folding stools, so nobody needs to bring one.',
      ['If it rains, use the covered courtyard for drawing. Keep the original time.', 'There is a spare set of folding stools at the studio.']],
  ];
  let identity = { name: 'Pneumeral', purpose: 'Workshop planning', personality: 'Concise' };
  window.fetch = async (path, opts = {}) => {
    const data = opts.body ? JSON.parse(opts.body) : {};
    let result = {};
    if (path === '/api/providers') result = [{ id: 'mock', label: 'Offline preview', kind: 'mock' }];
    if (path === '/api/identity') {
      if (opts.body) identity = data;
      result = identity;
    }
    if (path === '/api/chat') {
      const i = turns.findIndex(([q]) => q === data.prompt);
      const q = data.prompt.toLowerCase();
      const item = turns[i] || turns.find(([,a]) => q.split(/\W+/).some(w => w.length > 4 && a.toLowerCase().includes(w)));
      result = {
        providerLabel: 'Offline preview',
        reply: item?.[1] || 'This offline example covers the field workshop. Try asking about the courtyard, paper or studio.',
        contextUsed: (item?.[2] || []).map((text, n) => ({
          id: 'example-' + (turns.indexOf(item) + 1) + '-' + (n + 1), kind: 'Synthetic note', text,
        })),
      };
    }
    return { ok: true, json: async () => result };
  };
  window.addEventListener('load', async () => {
    const input = document.getElementById('stage-input');
    for (const [i, [question]] of turns.entries()) {
      input.value = question;
      input.dispatchEvent(new Event('input'));
      document.getElementById('input-form').requestSubmit();
      await new Promise(done => setTimeout(done, 0));
      const stamp = document.querySelector('.turn time');
      const date = new Date(2026, 4, 5, 10, [4, 8, 15, 23, 31, 42][i]);
      stamp.dateTime = date.toISOString();
      stamp.textContent = date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    }
    document.title = 'Pneumeral · Offline preview';
  });
}

export function preview() {
  const read = file => readFileSync(new URL('../public/' + file, import.meta.url), 'utf8');
  return read('index.html')
    .replace('<link rel="stylesheet" href="/styles.css">', () => '<style>' + read('styles.css') + '</style>')
    .replace('<script src="/app.js" defer></script>', '')
    .replace('</body>', () => '<script>(' + demo.toString() + ')();\n' + read('app.js') + '</script></body>');
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  if (process.argv[2] === '--export') {
    writeFileSync(process.argv[3], preview(), { flag: 'wx' });
  } else {
    const app = createServer((req, res) => {
      if (req.url !== '/') { res.writeHead(404).end(); return; }
      res.writeHead(200, {
        'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store',
        'content-security-policy': "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; frame-ancestors 'none'",
      });
      res.end(preview());
    });
    app.listen(0, '127.0.0.1', () => console.log('http://127.0.0.1:' + app.address().port + '/'));
  }
}
