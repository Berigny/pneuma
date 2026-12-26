#!/bin/sh

# The Rust parent makes this process the group leader. Node and Chromium
# inherit the group. On unexpected worker exit, stop the group before reaping
# the leader, while the group still belongs to this attempt.
command -v node >/dev/null 2>&1 || exit 2
node "$@"
status=$?
case "$status" in
    0|2) exit "$status" ;;
    *) /bin/kill -KILL -- "-$$"; exit 1 ;;
esac
