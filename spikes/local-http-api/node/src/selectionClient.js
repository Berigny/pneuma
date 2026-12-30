import { performance } from 'node:perf_hooks';
import { types } from 'node:util';

const MAX_CHOICES = 8;
const MAX_ID_LENGTH = 128;
const TIMEOUT_MS = 1_000;

function refusal(code) {
  return Object.assign(new Error('Worker selection refused'), { code });
}

function dataValue(object, key) {
  const property = Object.getOwnPropertyDescriptor(object, key);
  return property?.enumerable && Object.hasOwn(property, 'value') ? property.value : undefined;
}

function validId(id) {
  return typeof id === 'string'
    && id.length <= MAX_ID_LENGTH
    && /^[A-Za-z0-9]/.test(id)
    && !/[^A-Za-z0-9._:\/@-]/.test(id);
}

function screen(response) {
  if (types.isProxy(response) || !Array.isArray(response)
      || Object.getPrototypeOf(response) !== Array.prototype
      || response.length === 0 || response.length > MAX_CHOICES
      || Reflect.ownKeys(response).length !== response.length + 1) {
    throw refusal('invalid-response');
  }

  const choices = [];
  const seen = new Set();
  for (let index = 0; index < response.length; index++) {
    const pair = dataValue(response, index);
    if (pair === null || typeof pair !== 'object' || types.isProxy(pair)) {
      throw refusal('invalid-response');
    }
    const prototype = Object.getPrototypeOf(pair);
    if ((prototype !== Object.prototype && prototype !== null) || Reflect.ownKeys(pair).length !== 2) {
      throw refusal('invalid-response');
    }
    const providerId = dataValue(pair, 'providerId');
    const modelId = dataValue(pair, 'modelId');
    if (!validId(providerId) || !validId(modelId)) throw refusal('invalid-response');
    const key = JSON.stringify([providerId, modelId]);
    if (seen.has(key)) throw refusal('invalid-response');
    seen.add(key);
    choices.push(Object.freeze({ providerId, modelId }));
  }
  return Object.freeze(choices);
}

/** Ask the host's selector for candidates. Admission and disclosure belong to the caller. */
export async function selectWorkers(select, task) {
  if (typeof select !== 'function' || (task !== 'draft' && task !== 'summarise')) {
    throw refusal('invalid-request');
  }

  const deadline = performance.now() + TIMEOUT_MS;
  let timeout;
  try {
    return await new Promise((resolve, reject) => {
      let timedOut = false;
      const expire = () => {
        timedOut = true;
        reject(refusal('timeout'));
      };
      timeout = setTimeout(expire, TIMEOUT_MS);

      const unavailable = () => {
        if (timedOut) return;
        if (performance.now() >= deadline) expire();
        else reject(refusal('unavailable'));
      };
      const accept = (response) => {
        if (timedOut) return;
        if (performance.now() >= deadline) {
          expire();
          return;
        }
        try {
          const choices = screen(response);
          if (performance.now() >= deadline) expire();
          else resolve(choices);
        } catch {
          reject(refusal('invalid-response'));
        }
      };

      let response;
      try {
        response = select(Object.freeze({ task }));
      } catch {
        unavailable();
        return;
      }

      // Awaiting arbitrary values would read a possible "then" getter before screening.
      if (types.isProxy(response)) {
        reject(refusal('invalid-response'));
      } else if (!types.isPromise(response)) {
        accept(response);
      } else if (Object.getPrototypeOf(response) !== Promise.prototype
          || Object.hasOwn(response, 'then') || Object.hasOwn(response, 'constructor')
          || Reflect.ownKeys(response).some((key) =>
            !Object.hasOwn(Object.getOwnPropertyDescriptor(response, key), 'value'))) {
        reject(refusal('invalid-response'));
      } else {
        Promise.prototype.then.call(response, accept, unavailable);
      }
    });
  } finally {
    clearTimeout(timeout);
  }
}
