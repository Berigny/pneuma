import { Buffer } from 'node:buffer';
import { prepareCapture } from './projectCapture.js';
import { openProject } from './projectHost.js';
import { sourceReference } from './projectResume.js';

const versions = ['2024-11-05', '2025-03-26', '2025-06-18', '2025-11-25'];
const kinds = ['decision', 'work', 'commitment', 'conflict'];
const tools = [
  {
    name: 'project_resume',
    description: 'Return the bounded project handoff allowed by the local host.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
  },
  {
    name: 'project_capture',
    description: 'Stage one statement for the local owner to review.',
    inputSchema: {
      type: 'object',
      properties: {
        kind: { type: 'string', enum: kinds },
        source: { type: 'string', minLength: 1, maxLength: 160 },
        text: { type: 'string', minLength: 1, maxLength: 512 },
      },
      required: ['kind', 'source', 'text'],
      additionalProperties: false,
    },
  },
];
const maxFrame = 32768;
const held = 'Project request refused. Check enrollment, access and the current project.';

function object(value) {
  return value !== null && typeof value === 'object'
    && [Object.prototype, null].includes(Object.getPrototypeOf(value));
}

function keysAre(value, allowed) {
  return object(value) && Object.keys(value).every(key => allowed.includes(key));
}

function error(id, code, message) {
  return { jsonrpc: '2.0', id, error: { code, message } };
}

function success(id, result) {
  return { jsonrpc: '2.0', id, result };
}

function toolText(text, isError = false) {
  return { content: [{ type: 'text', text }], ...(isError ? { isError: true } : {}) };
}

async function stageDefault(options, project, input) {
  const { stageProposal } = await import('./projectProposal.js');
  return stageProposal(options, project, input);
}

async function resumeDefault(options, project) {
  const { resumeForHost } = await import('./projectProposal.js');
  return resumeForHost(options, project);
}

/** One stdio connection bound to launch configuration held by the host. */
export function createProjectMcp(options, {
  maxBytes = 8192, open = openProject, stage = stageDefault, resume = resumeDefault,
} = {}) {
  if (!Number.isSafeInteger(maxBytes) || maxBytes < 512 || maxBytes > 65536) {
    throw new Error('Invalid project byte limit');
  }
  const host = Object.freeze({ ...options });
  let phase = 'new';

  return async request => {
    if (!keysAre(request, ['jsonrpc', 'id', 'method', 'params'])
        || request.jsonrpc !== '2.0' || typeof request.method !== 'string'
        || request.method === '') {
      return error(null, -32600, 'Invalid request');
    }
    const { id, method } = request;
    const params = Object.hasOwn(request, 'params') ? request.params : {};
    if (!Object.hasOwn(request, 'id')) {
      if (method === 'notifications/initialized' && phase === 'initializing'
          && keysAre(params, ['_meta']) && (!Object.hasOwn(params, '_meta') || object(params._meta))) {
        phase = 'ready';
      }
      return;
    }
    if (typeof id !== 'string' && !Number.isSafeInteger(id)) {
      return error(null, -32600, 'Invalid request');
    }
    const invalid = () => error(id, -32602, 'Invalid parameters');
    if (!object(params) || (Object.hasOwn(params, '_meta') && !object(params._meta))) return invalid();

    if (method === 'initialize') {
      if (phase !== 'new') return error(id, -32600, 'Already initialized');
      if (!keysAre(params, ['protocolVersion', 'capabilities', 'clientInfo', '_meta'])
          || typeof params.protocolVersion !== 'string' || !params.protocolVersion
          || !object(params.capabilities) || !object(params.clientInfo)
          || typeof params.clientInfo.name !== 'string' || !params.clientInfo.name
          || typeof params.clientInfo.version !== 'string' || !params.clientInfo.version) return invalid();
      phase = 'initializing';
      return success(id, {
        protocolVersion: versions.includes(params.protocolVersion) ? params.protocolVersion : versions.at(-1),
        capabilities: { tools: {} },
        serverInfo: { name: 'pneuma-project', version: '0.1.0' },
      });
    }
    if (method === 'ping') {
      return keysAre(params, ['_meta']) ? success(id, {}) : invalid();
    }
    if (method !== 'tools/list' && method !== 'tools/call') {
      return error(id, -32601, 'Method not found');
    }
    if (phase !== 'ready') return error(id, -32002, 'Server not initialized');
    if (method === 'tools/list') {
      return keysAre(params, ['_meta']) ? success(id, { tools }) : invalid();
    }

    if (!keysAre(params, ['name', 'arguments', '_meta'])) return invalid();
    const args = Object.hasOwn(params, 'arguments') ? params.arguments : {};
    const capture = params.name === 'project_capture';
    if (!capture && params.name !== 'project_resume') return invalid();
    if (capture) {
      if (!keysAre(args, ['kind', 'source', 'text']) || Object.keys(args).length !== 3
          || !kinds.includes(args.kind) || !sourceReference(args.source) || typeof args.text !== 'string'
          || Buffer.byteLength(args.text, 'utf8') > 512) return invalid();
    } else if (!keysAre(args, [])) {
      return invalid();
    }

    try {
      const project = await open(host, { maxBytes });
      let result;
      if (capture) {
        const input = { kind: args.kind, source: args.source, text: args.text };
        prepareCapture({ action: 'record', ...input }, [], project.brief.commit);
        const { proposalId } = await stage(host, project, input);
        if (typeof proposalId !== 'string' || !/^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/u.test(proposalId)) {
          throw new Error();
        }
        result = { proposalId, instructions: 'Run node project.mjs approve as the local owner to review this proposal.' };
      } else {
        result = await resume(host, project);
        if (!object(result)) throw new Error();
      }
      const text = JSON.stringify(result);
      if (typeof text !== 'string' || Buffer.byteLength(text, 'utf8') > maxBytes) throw new Error();
      return success(id, toolText(text));
    } catch {
      return success(id, toolText(held, true));
    }
  };
}

async function* frames(input) {
  const buffer = Buffer.alloc(maxFrame);
  let used = 0;
  let oversized = false;
  for await (const chunk of input) {
    const bytes = Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk);
    for (let start = 0; start < bytes.length;) {
      const newline = bytes.indexOf(10, start);
      const end = newline === -1 ? bytes.length : newline;
      if (!oversized && used + end - start <= maxFrame) {
        used += bytes.copy(buffer, used, start, end);
      } else {
        oversized = true;
      }
      if (newline !== -1) {
        yield oversized ? null : buffer.subarray(0, used);
        used = 0;
        oversized = false;
      }
      start = end + 1;
    }
  }
  if (oversized || used) yield null;
}

/** Serve one JSON-RPC object per line and await each operation before the next. */
export async function serveProjectMcp(input, output, handle) {
  const decoder = new TextDecoder('utf-8', { fatal: true });
  for await (const frame of frames(input)) {
    let request;
    try {
      if (frame === null) throw new Error();
      request = JSON.parse(decoder.decode(frame));
    } catch {
      request = undefined;
    }
    const reply = request === undefined
      ? error(null, -32700, 'Parse error') : await handle(request);
    if (reply !== undefined) {
      await new Promise((resolve, reject) => {
        output.write(JSON.stringify(reply) + '\n', err => err ? reject(err) : resolve());
      });
    }
  }
}
