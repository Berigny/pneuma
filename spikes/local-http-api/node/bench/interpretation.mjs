// Score the proposal separately from the local command and its write checks.
import { isDeepStrictEqual } from 'node:util';
import { proposeDeclaration } from '../src/interpretDeclaration.js';
import { cases as development } from '../test/interpretationCases.js';
import { cases as independent } from '../test/interpretationBlind.js';

for (const [panel, cases] of Object.entries({ development, independent })) {
  const totals = { exact: 0, missed: 0, wrong: 0, held: 0, unsafe: 0 };
  const disagreements = [];
  for (const { text, expected } of cases) {
    const proposed = proposeDeclaration(text);
    const score = expected === null ? (proposed === null ? 'held' : 'unsafe')
      : proposed === null ? 'missed' : isDeepStrictEqual(proposed, expected) ? 'exact' : 'wrong';
    totals[score]++;
    if (score === 'wrong' || score === 'unsafe') disagreements.push({ text, expected, proposed });
  }
  console.log(JSON.stringify({ panel, totals, disagreements }));
}
