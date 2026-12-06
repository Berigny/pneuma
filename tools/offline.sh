#!/usr/bin/env bash
# One network namespace with no network, shared by the steps of CI's
# no-network job (docs/contracts/ci.md, section 1).
#
#   bash tools/offline.sh open           make the namespace and hold it open
#   bash tools/offline.sh enter SCRIPT   run SCRIPT inside it, as bash runs a
#                                        step: a job's steps name this as
#                                        their shell, `bash tools/offline.sh
#                                        enter {0}`
#   bash tools/offline.sh close          end it
#
# open fails when unshare or nsenter is missing, or when no namespace can be
# made. It makes a user namespace holding a network namespace (unshare
# --user --map-current-user --net); where user namespaces are off, a network
# namespace through sudo (sudo unshare --net). Either way a holder process
# keeps the namespace alive from step to step, and enter runs each script
# there as the caller's own user, with no added capability, so files keep
# the permissions they have outside. A new network namespace has only its
# loopback, which stays down, so nothing it sends can leave.
#
# The namespace's record lives in $PNEUMA_OFFLINE_DIR, by default
# $RUNNER_TEMP/pneuma-offline, else $TMPDIR/pneuma-offline: the files pid,
# pid.new, mode and net. close removes those files and then the folder, and
# refuses, removing nothing, a folder that holds anything else or is a link.
# PNEUMA_OFFLINE_MODE (user or sudo) picks one way of making it, for tests.
set -euo pipefail

dir="${PNEUMA_OFFLINE_DIR:-${RUNNER_TEMP:-${TMPDIR:-/tmp}}/pneuma-offline}"

fail() {
  echo "offline: $*" >&2
  exit 1
}

need() {
  command -v "$1" > /dev/null 2>&1 || fail "$1 is missing"
}

# The network namespace of process $1, as /proc names it, or nothing.
net_of() {
  if [ "$mode" = sudo ]; then
    sudo -n readlink "/proc/$1/ns/net" 2> /dev/null || true
  else
    readlink "/proc/$1/ns/net" 2> /dev/null || true
  fi
}

# Reads the record of the open namespace, and checks that its holder still
# holds it: a holder that has gone may have left its process id to another.
read_record() {
  [ -s "$dir/pid" ] && [ -s "$dir/mode" ] && [ -s "$dir/net" ] ||
    fail "no namespace is open; run open first"
  pid="$(cat "$dir/pid")"
  mode="$(cat "$dir/mode")"
  net="$(cat "$dir/net")"
  [ "$(net_of "$pid")" = "$net" ] || fail "the namespace's holder is gone"
  [ "$net" != "$(readlink /proc/self/ns/net)" ] ||
    fail "the namespace's holder shares this shell's network"
}

# The files of a record.
RECORD="pid pid.new mode net"

# Whether $dir is a folder, not a link, that holds only a record's files.
only_record() {
  [ -d "$dir" ] && [ ! -L "$dir" ] || return 1
  local f
  for f in "$dir"/* "$dir"/.[!.]* "$dir"/..?*; do
    [ -e "$f" ] || [ -L "$f" ] || continue
    [ -f "$f" ] && [ ! -L "$f" ] || return 1
    case " $RECORD " in
      *" ${f##*/} "*) ;;
      *) return 1 ;;
    esac
  done
}

# Removes the record's files from $dir, then $dir, which is then empty:
# nothing else is ever removed.
remove_record() {
  local f
  for f in $RECORD; do
    rm -f -- "$dir/$f"
  done
  rmdir -- "$dir"
}

# Ends the holder in $dir, if it still holds the namespace $dir/net names,
# and removes the record.
end_holder() {
  if [ -s "$dir/pid" ] && [ -s "$dir/mode" ]; then
    pid="$(cat "$dir/pid")"
    mode="$(cat "$dir/mode")"
    if [ -s "$dir/net" ] && [ "$(net_of "$pid")" = "$(cat "$dir/net")" ]; then
      if [ "$mode" = sudo ]; then
        sudo -n kill "$pid" || true
      else
        kill "$pid" || true
      fi
    fi
  fi
  remove_record
}

open_namespace() {
  need unshare
  need nsenter
  [ ! -e "$dir" ] || fail "a namespace is already open ($dir); close it first"
  mode="${PNEUMA_OFFLINE_MODE:-}"
  case "$mode" in
    "")
      if unshare --user --map-current-user --net true 2> /dev/null; then
        mode=user
      elif command -v sudo > /dev/null 2>&1 && sudo -n unshare --net true 2> /dev/null; then
        mode=sudo
      else
        fail "cannot make a network namespace: user namespaces are off and sudo cannot run unshare"
      fi
      ;;
    user) ;;
    sudo) need sudo ;;
    *) fail "unknown mode: $mode" ;;
  esac
  mkdir -p "$dir"
  echo "$mode" > "$dir/mode"
  # The holder writes its own process id, then sleeps until it is killed.
  # Its output is closed, so the step that starts it can end.
  hold='echo $$ > "$1.new" && mv "$1.new" "$1" && exec sleep infinity'
  if [ "$mode" = sudo ]; then
    setsid sudo -n unshare --net sh -c "$hold" holder "$dir/pid" \
      < /dev/null > /dev/null 2>&1 &
  else
    setsid unshare --user --map-current-user --net sh -c "$hold" holder "$dir/pid" \
      < /dev/null > /dev/null 2>&1 &
  fi
  for _ in $(seq 1 100); do
    [ -s "$dir/pid" ] && break
    sleep 0.1
  done
  pid="$(cat "$dir/pid" 2> /dev/null || true)"
  net=""
  [ -z "$pid" ] || net="$(net_of "$pid")"
  if [ -z "$net" ] || [ "$net" = "$(readlink /proc/self/ns/net)" ]; then
    # A failed open ends its holder and leaves no record, so the next open
    # can run.
    if [ -n "$pid" ]; then
      if [ "$mode" = sudo ]; then sudo -n kill "$pid" || true; else kill "$pid" || true; fi
    fi
    remove_record || true
    [ -n "$pid" ] || fail "the namespace's holder did not start"
    [ -n "$net" ] || fail "cannot read the namespace's holder"
    fail "the namespace's holder shares this shell's network"
  fi
  echo "$net" > "$dir/net"
  echo "offline: a namespace with no network is open ($mode, $net)"
}

enter_namespace() {
  [ $# -eq 1 ] || fail "enter takes one script"
  read_record
  # As GitHub Actions runs a bash step: no profile, -e and pipefail.
  case "$mode" in
    user)
      exec nsenter --target "$pid" --user --net --preserve-credentials -- \
        bash --noprofile --norc -eo pipefail "$1"
      ;;
    sudo)
      exec sudo -n --preserve-env nsenter --target "$pid" --net \
        --setuid "$(id -u)" --setgid "$(id -g)" -- \
        env "PATH=$PATH" "HOME=$HOME" bash --noprofile --norc -eo pipefail "$1"
      ;;
    *)
      fail "unknown mode: $mode"
      ;;
  esac
}

close_namespace() {
  [ -e "$dir" ] || [ -L "$dir" ] || return 0
  only_record || fail "$dir is not only a namespace's record; nothing removed"
  end_holder
}

case "${1:-}" in
  open)
    [ $# -eq 1 ] || fail "open takes no argument"
    open_namespace
    ;;
  enter)
    shift
    enter_namespace "$@"
    ;;
  close)
    [ $# -eq 1 ] || fail "close takes no argument"
    close_namespace
    ;;
  *)
    echo "usage: bash tools/offline.sh open | enter SCRIPT | close" >&2
    exit 2
    ;;
esac
