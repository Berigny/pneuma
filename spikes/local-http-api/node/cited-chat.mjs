// Explicit synthetic trial only. No real profiles, previous chat or external API.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { createInterface } from 'node:readline';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';

const [python, bridge, ...runtime] = process.argv.slice(2);
const switching = runtime[0] === '--crossover';
if (switching) runtime.shift();
if (!python || !bridge || !(switching ? runtime.length === 2 : [0, 2].includes(runtime.length))) {
  throw new Error('Supply Python, the trial bridge and optionally a local entry module and weights.');
}
const worker = fileURLToPath(new URL(switching ? '../../blind-recall/switch_chat.py'
  : '../../blind-recall/cited_chat.py', import.meta.url));
const allowed = new Set(['PATH','SYSTEMROOT','WINDIR','PATHEXT','TEMP','TMP','TMPDIR',
  'HOME','USERPROFILE','LANG','LC_ALL','APPDATA','LOCALAPPDATA']);
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => allowed.has(k.toUpperCase())));
const child = spawn(python, ['-I', '-B', '-X', 'utf8', worker, resolve(bridge), ...runtime.map(f => resolve(f))],
  { env, stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true });
const replies = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
const models = switching ? ['a', 'b', 'c'].map(id => ({
  id, label: 'Model ' + id.toUpperCase() + ' · cited trial', kind: 'mock'
})) : [{ id: 'direct', label: 'Cited facts · synthetic', kind: 'mock' }];
if (!switching && runtime.length) models.push({ id: 'interpret', label: 'Interpret · synthetic', kind: 'mock' });
const page = new Map([['/', ['index.html', 'text/html']], ['/styles.css', ['styles.css', 'text/css']],
  ['/app.js', ['app.js', 'text/javascript']]]);
let waiting = false;
let origin;
let session;
const server = createServer(async (req, res) => {
  const send = (status, body) => {
    res.writeHead(status, { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store' });
    res.end(JSON.stringify(body));
  };
  res.setHeader('Content-Security-Policy', "default-src 'self'; frame-ancestors 'none'; base-uri 'none'");
  if ('http://' + req.headers.host !== origin || (req.headers.origin && req.headers.origin !== origin)) {
    return send(403, { error: 'Local trial only' });
  }
  if (req.method === 'GET') {
    if (req.url === '/api/providers') return send(200, models);
    if (req.url === '/api/identity') return send(200, { name: 'Pneumeral', purpose: 'Synthetic trial' });
    if (!page.has(req.url)) return send(404, {});
    const [file, type] = page.get(req.url);
    res.writeHead(200, { 'content-type': type + '; charset=utf-8' });
    return res.end(readFileSync(new URL('../public/' + file, import.meta.url)));
  }
  const end = req.url === '/api/session/end';
  if (req.method !== 'POST' || (!end && req.url !== '/api/chat')) {
    return send(404, { error: 'Unavailable in this trial' });
  }
  if (req.headers['content-type']?.split(';')[0] !== 'application/json') return send(415, {});
  if (waiting) return send(409, { error: 'A turn is already running' });
  waiting = true;
  try {
    let raw = '';
    req.setEncoding('utf8');
    for await (const chunk of req) {
      raw += chunk;
      if (raw.length > 4096) return send(413, {});
    }
    const { session_id: token, prompt, model } = JSON.parse(raw);
    if (typeof token !== 'string' || !token.trim()) return send(400, {});
    if (end && session !== token) return send(200, { ended: true });
    if (!end && (!models.some(m => m.id === model) || typeof prompt !== 'string' ||
                 !prompt.trim() || prompt.length > 240 || /[\r\n]/.test(prompt))) {
      return send(400, { error: 'Use one synthetic turn of 1 to 240 characters.' });
    }
    child.stdin.write(JSON.stringify({ session: token, prompt, mode: model, end }) + '\n');
    const message = await replies.next();
    if (message.done) throw new Error('Trial stopped');
    session = end ? undefined : token;
    return send(200, JSON.parse(message.value));
  } catch (err) {
    return send(err instanceof SyntaxError ? 400 : 503, { error: 'Trial request could not be completed.' });
  } finally {
    waiting = false;
  }
});
child.on('exit', code => {
  if (switching && code !== 0) process.exitCode = 1;
  server.close();
});
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => { server.close(); child.stdin.end(); });
}
// Allow the local test owner to shut down both processes without leaving a vault.
if (process.env.PNEUMA_TRIAL_PIPE === '1') {
  process.stdin.once('end', () => { server.close(); child.stdin.end(); }).resume();
}
server.listen(0, '127.0.0.1');
await once(server, 'listening');
origin = 'http://127.0.0.1:' + server.address().port;
console.log(origin);
