#!/usr/bin/env python3
"""The canary of CI's no-network job (docs/contracts/ci.md, section 2).

    python3 tools/canary.py                      a TCP connect to 1.1.1.1:443
                                                 and a lookup of example.com
    python3 tools/canary.py --connect HOST:PORT --lookup NAME

It passes, exit 0, only when both fail with a network error: the connect
with "network is unreachable" or "network is down", which the kernel gives
when no route leaves the machine, and the lookup with "temporary failure in
name resolution", which the resolver gives when no name server answers. A
connect or a lookup that succeeds fails the canary, exit 1, and so does any
other error, since it would not show that the network is missing. Standard
library only; it reads nothing and writes only its report.
"""

import errno
import socket
import sys

USAGE = "usage: python3 tools/canary.py [--connect HOST:PORT] [--lookup NAME]"

# A public address and a public name, which answer wherever there is a
# network (reading 5).
CONNECT = ("1.1.1.1", 443)
LOOKUP = "example.com"
TIMEOUT = 10

# The errors that show nothing leaves the machine (reading 6).
CONNECT_ERRORS = {
    errno.ENETUNREACH: "network is unreachable",
    errno.ENETDOWN: "network is down",
}
LOOKUP_ERRORS = {
    socket.EAI_AGAIN: "temporary failure in name resolution",
}


def try_connect(address, connect=socket.create_connection):
    """(passed, what happened) for one TCP connect to `address`."""
    try:
        sock = connect(address, timeout=TIMEOUT)
    except OSError as err:
        if err.errno in CONNECT_ERRORS:
            return True, f"failed: {CONNECT_ERRORS[err.errno]}"
        return False, f"failed, but not with a network error: {describe(err)}"
    sock.close()
    return False, "connected"


def try_lookup(name, lookup=socket.getaddrinfo):
    """(passed, what happened) for one lookup of `name`."""
    try:
        found = lookup(name, None)
    except socket.gaierror as err:
        if err.errno in LOOKUP_ERRORS:
            return True, f"failed: {LOOKUP_ERRORS[err.errno]}"
        return False, f"failed, but not with a network error: {describe(err)}"
    except OSError as err:
        return False, f"failed, but not with a network error: {describe(err)}"
    return False, f"found {len(found)} address(es)"


def describe(err):
    """An error's class, code and text, for the report."""
    if isinstance(err, socket.gaierror):
        code = f"resolver error {err.errno}"
    elif err.errno is None:
        code = "no error number"
    else:
        code = errno.errorcode.get(err.errno, f"error {err.errno}")
    return f"{type(err).__name__}, {code}: {err.strerror or err}"


def parse_address(text):
    """("host", port) from "host:port"."""
    host, sep, port = text.rpartition(":")
    if not sep or not host or not port.isdigit() or not 0 < int(port) < 65536:
        raise ValueError(f"not HOST:PORT: {text}")
    return host, int(port)


def main(argv, out=None):
    out = out or sys.stdout
    address, name = CONNECT, LOOKUP
    args = list(argv)
    while args:
        flag = args.pop(0)
        if flag not in ("--connect", "--lookup") or not args:
            print(USAGE, file=sys.stderr)
            return 2
        value = args.pop(0)
        if flag == "--lookup":
            name = value
            continue
        try:
            address = parse_address(value)
        except ValueError as err:
            print(f"canary: {err}", file=sys.stderr)
            return 2
    connect_passed, connect_said = try_connect(address)
    lookup_passed, lookup_said = try_lookup(name)
    print(f"canary: TCP connect to {address[0]}:{address[1]} {connect_said}", file=out)
    print(f"canary: lookup of {name} {lookup_said}", file=out)
    if connect_passed and lookup_passed:
        print("canary: passed: nothing leaves this namespace", file=out)
        return 0
    print("canary: FAILED: this does not show that the network is cut off", file=out)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
