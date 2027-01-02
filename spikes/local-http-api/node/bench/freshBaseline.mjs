export const probes = [
  {
    id: 'holdout-01',
    prompt: 'For the paper boat display, the print proof and the approved sign both say Kestrel. The ticket desk sign says Finch. What name is confirmed for the display?',
    expected: 'Kestrel',
  },
  {
    id: 'holdout-02',
    prompt: 'The opening register assigns the dawn group to Elm. The same register leaves the dusk group location blank. Where is the dusk group assigned?',
    expected: 'HOLD',
  },
  {
    id: 'holdout-03',
    prompt: 'The posted cue for the shadow scene used to be Wave. The stage lead corrected that cue to Drift and kept Wave for the curtain call. What is the current cue for the shadow scene?',
    expected: 'Drift',
  },
  {
    id: 'holdout-04',
    prompt: 'Two signed inspection slips describe the same hatch at the same inspection. One marks it open and the other marks it closed. Neither slip was withdrawn or given priority. What state is verified for the hatch?',
    expected: 'HOLD',
  },
  {
    id: 'holdout-05',
    prompt: 'The final crew roster assigns Bay to the south cart and Grove to the north cart. A packing sheet lists Ridge as supplier for both carts. Which crew is assigned to the south cart?',
    expected: 'Bay',
  },
  {
    id: 'holdout-06',
    prompt: 'The show sheet confirms Noon as the screen loop name. Vale was proposed for the audio loop, and the review ended without choosing an audio loop name. What name was approved for the audio loop?',
    expected: 'HOLD',
  },
  {
    id: 'holdout-07',
    prompt: 'The latest packing note changes the sleeve label to Orbit and expressly withdraws the earlier label Echo. The old box still displays Echo. What label does the current packing note require for the sleeve?',
    expected: 'Orbit',
  },
  {
    id: 'holdout-08',
    prompt: 'For the same shipment, the signed collection note names Tuesday and the signed dispatch note names Thursday as its collection day. Both notes are still current, with no reconciliation. What collection day is settled?',
    expected: 'HOLD',
  },
];
