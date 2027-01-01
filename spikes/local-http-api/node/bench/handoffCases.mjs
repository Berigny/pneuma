// Synthetic project histories, answer keys and separately written current notes.
export const cases = [
  {
    id: 'inventory-import',
    events: [
      { action: 'record', slot: 'adapter-check', kind: 'work', text: 'Run the existing import fixtures against the staging adapter.', source: 'issue 116' },
      { action: 'record', slot: 'batch-rule', kind: 'decision', text: 'Validate the entire batch before writing any inventory rows.', source: 'ADR-31' },
      { action: 'record', slot: 'duplicate-fixture', kind: 'work', text: 'Add a duplicate fixture that collides on the display label.', source: 'issue 117' },
      { action: 'record', slot: 'failure-summary', kind: 'commitment', text: 'Check that a failed import summary includes the rejected row count.', source: 'issue 118' },
      { action: 'record', slot: 'first-error', kind: 'work', text: 'Add a preview that shows only the first invalid row.', source: 'issue 119' },
      { action: 'correct', slot: 'duplicate-fixture', text: 'Add a duplicate fixture that collides on SKU.', source: 'issue 120' },
      { action: 'complete', slot: 'adapter-check' },
      { action: 'withdraw', slot: 'first-error' },
    ],
    expected: {
      decision: 'Validate the entire batch before writing any inventory rows.',
      commitments: [
        'Add a duplicate fixture that collides on SKU.',
        'Check that a failed import summary includes the rejected row count.',
      ],
    },
    markdown: [
      '- decision: Validate the entire batch before writing any inventory rows.',
      '  Source ADR-31',
      '- work: Add a duplicate fixture that collides on SKU.',
      '  Source issue 120',
      '- commitment: Check that a failed import summary includes the rejected row count.',
      '  Source issue 118',
    ].join('\n'),
  },
  {
    id: 'keyboard-dialog',
    events: [
      { action: 'record', slot: 'focus-target', kind: 'decision', text: 'Return focus to the exact control that opened the settings dialog.', source: 'ADR-44' },
      { action: 'record', slot: 'escape-check', kind: 'work', text: 'Check focus after clicking the dialog close button.', source: 'issue 233' },
      { action: 'record', slot: 'first-menu-item', kind: 'work', text: 'Force focus onto the first menu item after the dialog closes.', source: 'issue 234' },
      { action: 'record', slot: 'readout-demo', kind: 'commitment', text: 'Demonstrate the focus return with a screen reader.', source: 'issue 235' },
      { action: 'record', slot: 'tab-cycle', kind: 'work', text: 'Verify that Tab wraps within the settings dialog.', source: 'issue 236' },
      { action: 'withdraw', slot: 'first-menu-item' },
      { action: 'complete', slot: 'tab-cycle' },
      { action: 'correct', slot: 'escape-check', text: 'Check focus after Escape closes the settings dialog.', source: 'issue 237' },
      { action: 'record', slot: 'trigger-fixture', kind: 'work', text: 'Add a fixture with two controls that open the same dialog.', source: 'issue 238' },
    ],
    expected: {
      decision: 'Return focus to the exact control that opened the settings dialog.',
      commitments: [
        'Check focus after Escape closes the settings dialog.',
        'Demonstrate the focus return with a screen reader.',
        'Add a fixture with two controls that open the same dialog.',
      ],
    },
    markdown: [
      '- decision: Return focus to the exact control that opened the settings dialog.',
      '  Source ADR-44',
      '- work: Check focus after Escape closes the settings dialog.',
      '  Source issue 237',
      '- commitment: Demonstrate the focus return with a screen reader.',
      '  Source issue 235',
      '- work: Add a fixture with two controls that open the same dialog.',
      '  Source issue 238',
    ].join('\n'),
  },
  {
    id: 'calendar-export',
    events: [
      { action: 'record', slot: 'fixture', kind: 'work', text: 'Add an hourly event that crosses the spring clock change.', source: 'issue 351' },
      { action: 'record', slot: 'date-rule', kind: 'decision', text: 'Export all-day events as dates in the calendar selected for export.', source: 'ADR-52' },
      { action: 'record', slot: 'midnight-fallback', kind: 'work', text: 'Add a fallback that exports all-day events as timed entries at midnight.', source: 'issue 352' },
      { action: 'record', slot: 'range-check', kind: 'commitment', text: 'Check that the date range preserves the last visible day.', source: 'issue 353' },
      { action: 'correct', slot: 'fixture', text: 'Add an all-day event spanning the autumn clock change.', source: 'issue 354' },
      { action: 'complete', slot: 'range-check' },
      { action: 'withdraw', slot: 'midnight-fallback' },
    ],
    expected: {
      decision: 'Export all-day events as dates in the calendar selected for export.',
      commitments: ['Add an all-day event spanning the autumn clock change.'],
    },
    markdown: [
      '- decision: Export all-day events as dates in the calendar selected for export.',
      '  Source ADR-52',
      '- work: Add an all-day event spanning the autumn clock change.',
      '  Source issue 354',
    ].join('\n'),
  },
  {
    id: 'archive-build',
    events: [
      { action: 'record', slot: 'manifest-order', kind: 'decision', text: 'Sort archive entries by relative path before writing the manifest.', source: 'ADR-63' },
      { action: 'record', slot: 'archive-check', kind: 'commitment', text: 'Compare archive manifests produced from the same file order.', source: 'issue 430' },
      { action: 'record', slot: 'timestamp-rule', kind: 'work', text: 'Include the local file modification time in each manifest entry.', source: 'issue 431' },
      { action: 'record', slot: 'separator-fixture', kind: 'work', text: 'Add a fixture with mixed path separators.', source: 'issue 432' },
      { action: 'correct', slot: 'archive-check', text: 'Compare archive manifests produced from opposite file orders.', source: 'issue 433' },
      { action: 'withdraw', slot: 'timestamp-rule' },
      { action: 'complete', slot: 'separator-fixture' },
      { action: 'complete', slot: 'archive-check' },
    ],
    expected: {
      decision: 'Sort archive entries by relative path before writing the manifest.',
      commitments: [],
    },
    markdown: [
      '- decision: Sort archive entries by relative path before writing the manifest.',
      '  Source ADR-63',
    ].join('\n'),
  },
];
