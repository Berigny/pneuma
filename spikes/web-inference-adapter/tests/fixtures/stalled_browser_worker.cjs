'use strict';

const fs = require('node:fs');
const { main } = require('../../browser/driver.cjs');

main(pid => {
  fs.writeFileSync(process.env.PNEUMA_TEST_BROWSER_PID, String(pid));
  // Block the Node event loop, including the driver's own watchdog.
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0);
});
