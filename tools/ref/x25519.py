"""X25519 (RFC 7748, section 5) in Python, standard library only.

The recovery copy's vectors (docs/contracts/vault.md, section 16) agree a
key with the recovery public key as x25519-dalek does, so the reference
needs the function: the scalar clamped as section 5 says, the u-coordinate
read with its top bit masked, and the Montgomery ladder of section 5 in
projective coordinates.

It is slow and not constant-time: it seals synthetic vectors, never a
secret.

    x25519(k, u)        the 32-byte result of scalar k on u-coordinate u
    public_key(k)       x25519(k, 9): the public key of secret k
"""

P = 2 ** 255 - 19
A24 = 121665
BASE = (9).to_bytes(32, "little")


def _scalar(k):
    """Section 5's decodeScalar25519: clear the three low bits and the top
    bit, set the second-highest."""
    b = bytearray(k)
    assert len(b) == 32
    b[0] &= 248
    b[31] &= 127
    b[31] |= 64
    return int.from_bytes(b, "little")


def _u(u):
    """Section 5's decodeUCoordinate: the top bit masked, the rest taken
    modulo p."""
    b = bytearray(u)
    assert len(b) == 32
    b[31] &= 127
    return int.from_bytes(b, "little") % P


def x25519(k, u):
    """Section 5's ladder: k times the point with u-coordinate u."""
    k, x1 = _scalar(k), _u(u)
    x2, z2, x3, z3, swap = 1, 0, x1, 1, 0
    for t in reversed(range(255)):
        bit = (k >> t) & 1
        swap ^= bit
        if swap:
            x2, x3, z2, z3 = x3, x2, z3, z2
        swap = bit
        a, b = (x2 + z2) % P, (x2 - z2) % P
        aa, bb = a * a % P, b * b % P
        e = (aa - bb) % P
        c, d = (x3 + z3) % P, (x3 - z3) % P
        da, cb = d * a % P, c * b % P
        x3 = (da + cb) ** 2 % P
        z3 = x1 * (da - cb) ** 2 % P
        x2 = aa * bb % P
        z2 = e * (aa + A24 * e) % P
    if swap:
        x2, z2 = x3, z3
    return (x2 * pow(z2, P - 2, P) % P).to_bytes(32, "little")


def public_key(k):
    """The public key of secret k: k times the base point, u = 9."""
    return x25519(k, BASE)
