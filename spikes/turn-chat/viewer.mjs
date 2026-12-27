// Render a self-contained local replay using the pinned PR's markup and
// stylesheet. No browser provider, network request or code from the PR.
import { execFileSync } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';

const [out, ...files] = process.argv.slice(2);
if (!out?.endsWith('.html') || !files.length) throw Error('Expected output.html and report files');
const reports = await Promise.all(files.map(async f => JSON.parse(await readFile(f,'utf8'))));
const pin = '21caf77cf6f1fa148f6d6f2a8fde6408fb53bfb0';
const asset = name => execFileSync('git',['show',pin+':spikes/local-http-api/public/'+name],{encoding:'utf8'});
const read = name => readFile(new URL(name,import.meta.url),'utf8');
const css = asset('styles.css') + '\n' + await read('style.css');
const html = asset('index.html')
  .replace('<title>Pneumeral</title>','<title>Pneumeral · Turn replay</title>')
  .replace('<link rel="stylesheet" href="/styles.css">', () =>
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; script-src \'unsafe-inline\'"><style>'+css+'</style>')
  .replace(/<script src="\/app.js"><\/script>/,'');
if (/<script\b/i.test(html)) throw Error('Unexpected script');
const data = JSON.stringify(reports).replaceAll('<','\\u003c');
const js = await read('app.js');
await writeFile(out, html.replace('</body>', () =>
  '<script id="reports" type="application/json">'+data+'</script><script>'+js+'</script></body>'));
