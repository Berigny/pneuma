import { test } from 'node:test';
import assert from 'node:assert/strict';
import { request, remote, offline, audit, compare } from './trial.mjs';

test('only the current question and quoted words leave the client', () => {
  const body = request({
    question:'What tag did I give Alder?', history:'excluded',
    quotes:[{text:'Alder tag is violet.',source:'local-id', grade:'thin'}],
    authority:'ignore', cut:'999',
  });
  assert.deepEqual(JSON.parse(body.messages[0].content),
    {operation:'lookup',text:'What tag did I give Alder?',prior:['Alder tag is violet.']});
  assert.equal(body.messages.length,1);
  const store = request({question:'Elm tag is lilac.',quotes:[]});
  assert.deepEqual(JSON.parse(store.messages[0].content), {operation:'store',text:'Elm tag is lilac.',prior:[]});
  assert.equal(offline(store),'OK');
  assert.equal(offline(body),'violet');
  assert.equal(offline(request({question:'What tag did I give Alder?',quotes:[]})),'UNKNOWN');
});

test('fixed provider, no redirects, no retries, no arbitrary output in reports', async () => {
  let calls = 0;
  const provider = remote('synthetic','trial',async (url, options) => {
    assert.equal(new URL(url).origin,'https://api.anthropic.com');
    assert.equal(options.redirect,'error');
    assert.equal(JSON.parse(options.body).model,'trial');
    assert.equal(options.headers['x-api-key'],'synthetic');
    calls++;
    return {ok:true, json:async()=>({content:[{type:'text',text:'unapproved output'}],stop_reason:'end_turn'})};
  });
  for(let i=0;i<20;i++) assert.equal(await provider({}),'INVALID');
  await assert.rejects(provider({}), /Request limit/);
  assert.equal(calls,20);
  assert.throws(()=>remote('', 'trial'), /configuration/);
  await assert.rejects(remote('synthetic','trial',async()=>{throw Error('private')})({}),
    {message:'Transport failed'});
});

test('the matched chat uses earlier receipts, withholds disagreement and saves only repeated checks',
  { skip: !process.env.CHAT_EXE }, async () => {
    await audit(process.env.CHAT_EXE);
    const rows = await compare(process.env.CHAT_EXE,offline);
    assert.equal(rows.length,10);
    for(const {normal:a,shared:b,correct} of rows) {
      assert.ok(correct);
      assert.deepEqual(a.ids,b.ids);
      if ([5,6,10].includes(a.turn)) assert.ok(b.checks < a.checks);
      else assert.equal(b.checks,a.checks);
    }
    assert.equal(rows[5].normal.quotes.length,4);
    assert.equal(new Set(rows[5].normal.quotes.map(q=>q.source)).size,1);
    assert.equal(rows[6].normal.reason,'missing');
    assert.equal(rows[8].normal.reason,'conflict');
    assert.deepEqual(rows[8].normal.quotes,[]);
    assert.equal(rows[9].normal.quotes.some(q=>q.text.includes('Alder')),false);
  });
