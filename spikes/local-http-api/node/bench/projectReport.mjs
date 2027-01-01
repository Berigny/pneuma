// Independent synthetic histories. No provider calls or person-level data.
import { compareProjects } from './projectComparison.mjs';
import { projectBrief } from '../src/projectResume.js';

const report = await compareProjects(items => projectBrief(items, {
  commit: '9'.repeat(40), staleIds: [], maxBytes: 8192,
}));
process.stdout.write(JSON.stringify(report, null, 2) + '\n');
