import assert from 'node:assert/strict';
import { test } from 'node:test';

import { selectWorkers } from '../src/selectionClient.js';

const pair = (providerId = 'bench-a', modelId = 'text/echo:trial') => ({ providerId, modelId });
const invalidResponse = { code: 'invalid-response', message: 'Worker selection refused' };

test('calls the selector once with only a frozen task and keeps its order', async () => {
  const suggested = [pair('bench-b'), pair(), pair('bench-a', 'text/alternate')];
  const calls = [];
  const result = await selectWorkers(async (...args) => {
    calls.push(args);
    return suggested;
  }, 'draft');

  assert.equal(calls.length, 1);
  assert.equal(calls[0].length, 1);
  assert.deepEqual(Reflect.ownKeys(calls[0][0]), ['task']);
  assert.deepEqual(calls[0][0], { task: 'draft' });
  assert.equal(Object.isFrozen(calls[0][0]), true);
  assert.deepEqual(result, suggested);
  assert.notEqual(result[0], suggested[0]);
  assert.equal(Object.isFrozen(result), true);
  assert.equal(Object.isFrozen(result[0]), true);

  suggested[0].providerId = 'changed';
  assert.equal(result[0].providerId, 'bench-b');
});

test('supports synchronous plain data for summarise', async () => {
  const choice = Object.assign(Object.create(null), pair());
  const result = await selectWorkers((request) => {
    assert.deepEqual(request, { task: 'summarise' });
    return Object.freeze([Object.freeze(choice)]);
  }, 'summarise');
  assert.deepEqual(result, [pair()]);
  assert.equal(Object.getPrototypeOf(result[0]), Object.prototype);
});

test('rejects missing selectors and all tasks outside the two exact verbs', async () => {
  let calls = 0;
  const select = () => { calls++; return [pair()]; };
  for (const task of [undefined, null, 'Draft', 'summarize', 'draft\n', 'draft bench-a', { task: 'draft' }]) {
    await assert.rejects(selectWorkers(select, task), { code: 'invalid-request' });
  }
  await assert.rejects(selectWorkers(null, 'draft'), { code: 'invalid-request' });
  assert.equal(calls, 0);
});

test('rejects an entire empty, sparse, nonplain or ambiguous batch', async () => {
  class Choice {
    providerId = 'bench-a';
    modelId = 'text';
  }
  class Batch extends Array {}
  const extraSlot = Object.assign([pair()], { priority: 1 });
  const hiddenField = Object.defineProperty(pair(), 'authority', { value: 'allow' });
  const symbolField = { ...pair(), [Symbol('permit')]: true };
  const inherited = Object.assign(Object.create({ modelId: 'text' }), { providerId: 'bench-a' });
  const hiddenId = Object.defineProperty({ providerId: 'bench-a' }, 'modelId', { value: 'text' });
  const invalid = [
    undefined, null, '[]', { choices: [pair()] }, [], [pair(), , pair('bench-b')],
    extraSlot, new Batch(pair()), [new Choice()], [pair(), null],
    [{ ...pair(), allowed: true }], [hiddenField], [symbolField], [inherited], [hiddenId],
  ];
  for (const response of invalid) {
    await assert.rejects(selectWorkers(() => response, 'draft'), invalidResponse);
  }
});

test('bounds batch and ID lengths and refuses unsafe identifiers', async () => {
  const edge = Array.from({ length: 8 }, (_, index) => pair('bench-' + index, 'm'.repeat(128)));
  assert.deepEqual(await selectWorkers(() => edge, 'summarise'), edge);
  await assert.rejects(selectWorkers(() => [...edge, pair('last')], 'draft'), invalidResponse);

  for (const id of ['', 'm'.repeat(129), ' bench', 'bench\n', 'bench\r', 'bench\t', 'bench\u0000a', 'bench two', {}, 42]) {
    await assert.rejects(selectWorkers(() => [pair(id, 'valid')], 'draft'), invalidResponse);
    await assert.rejects(selectWorkers(() => [pair('valid', id)], 'draft'), invalidResponse);
  }
});

test('rejects a repeated pair without dropping just the duplicate', async () => {
  const response = [pair(), pair('bench-b'), pair()];
  await assert.rejects(selectWorkers(() => response, 'draft'), invalidResponse);
});

test('refuses accessors and proxies without evaluating them', async () => {
  let touched = 0;
  const touchedBySelector = () => { touched++; throw new Error('unsafe response was evaluated'); };
  const getterRow = { providerId: 'bench-a', get modelId() { return touchedBySelector(); } };
  const getterSlot = Object.defineProperty([pair()], 0, { get: touchedBySelector });
  const getterThen = Object.defineProperty([pair()], 'then', { get: touchedBySelector });
  const promiseThen = Object.defineProperty(Promise.resolve([pair()]), 'then', { get: touchedBySelector });
  const promiseConstructor = Object.defineProperty(Promise.resolve([pair()]), 'constructor', { get: touchedBySelector });
  const promiseAuthority = Object.defineProperty(Promise.resolve([pair()]), 'authority', { get: touchedBySelector });
  const traps = {
    get: touchedBySelector, ownKeys: touchedBySelector, getPrototypeOf: touchedBySelector,
    getOwnPropertyDescriptor: touchedBySelector,
  };
  const revoked = Proxy.revocable([pair()], traps);
  revoked.revoke();
  const invalid = [
    [getterRow], getterSlot, getterThen, promiseThen, promiseConstructor, promiseAuthority,
    new Proxy([pair()], traps), [new Proxy(pair(), traps)], revoked.proxy,
    { then: touchedBySelector },
  ];
  for (const response of invalid) {
    await assert.rejects(selectWorkers(() => response, 'draft'), invalidResponse);
  }
  await assert.rejects(selectWorkers(async () => [pair(), getterRow], 'draft'), invalidResponse);
  assert.equal(touched, 0);
});

test('refuses selectors that throw or reject without forwarding their errors', async () => {
  const failure = new Error('synthetic private detail');
  const expected = { code: 'unavailable', message: 'Worker selection refused' };
  await assert.rejects(selectWorkers(() => { throw failure; }, 'draft'), expected);
  await assert.rejects(selectWorkers(async () => { throw failure; }, 'summarise'), expected);
});

test('rejects a hung selector and ignores its late resolution', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  let finish;
  let calls = 0;
  const late = new Promise((resolve) => { finish = resolve; });
  const result = selectWorkers(() => { calls++; return late; }, 'draft');
  const refused = assert.rejects(result, { code: 'timeout' });
  t.mock.timers.tick(1_000);
  await refused;

  finish([pair()]);
  await Promise.resolve();
  await assert.rejects(result, { code: 'timeout' });
  assert.equal(calls, 1);
});

test('consumes a late rejection after the timeout', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  let rejectLate;
  const late = new Promise((_, reject) => { rejectLate = reject; });
  const result = selectWorkers(() => late, 'summarise');
  const refused = assert.rejects(result, { code: 'timeout' });
  t.mock.timers.tick(1_000);
  await refused;

  rejectLate(new Error('synthetic late failure'));
  await Promise.resolve();
});
