#!/bin/sh
# E50-T03, by hand: what the browser starts as the native messaging host.
# The browser passes the extension's origin as an argument; it is not
# passed on. The vault and its keys go in a throwaway folder outside the
# repository. Build the host first (see the README), and fill in the path.
set -eu
host="/ABSOLUTE/PATH/TO/target/debug/pneuma-page-host"
dir="${TMPDIR:-/tmp}/pneuma-page-spike"
exec "$host" --vault "$dir/vault" --keys "$dir/keys"
