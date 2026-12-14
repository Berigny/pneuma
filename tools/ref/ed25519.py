"""Ed25519 (RFC 8032, section 5.1) in Python, standard library only.

The anchor file's vectors (docs/contracts/vault.md, section 13) sign a
store's attestations as CER's SeedSigner does, so the reference needs the
signature scheme: key generation from a 32-byte seed, signing, which is
deterministic, and verification. This follows RFC 8032's own Python in
section 6, in extended coordinates. Verification also refuses what
ed25519-dalek's verify_strict refuses that the vectors can meet: an
encoding that does not decode, S not below the group order, and a key or R
of small order.

It is slow and not constant-time: it signs synthetic vectors, never a
secret.

    public_key(seed)            the 32-byte public key
    sign(seed, message)         the 64-byte signature
    verify(public, message, sig)
"""

import hashlib

P = 2 ** 255 - 19
L = 2 ** 252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
SQRT_MINUS_ONE = pow(2, (P - 1) // 4, P)


def _inv(x):
    return pow(x, P - 2, P)


def _add(a, b):
    """The sum of two points in extended coordinates (X, Y, Z, T)."""
    x1, y1, z1, t1 = a
    x2, y2, z2, t2 = b
    pa = (y1 - x1) * (y2 - x2) % P
    pb = (y1 + x1) * (y2 + x2) % P
    pc = 2 * t1 * t2 * D % P
    pd = 2 * z1 * z2 % P
    e, f, g, h = pb - pa, pd - pc, pd + pc, pb + pa
    return (e * f % P, g * h % P, f * g % P, e * h % P)


def _mul(s, point):
    out = (0, 1, 1, 0)
    while s > 0:
        if s & 1:
            out = _add(out, point)
        point = _add(point, point)
        s >>= 1
    return out


def _equal(a, b):
    return (a[0] * b[2] - b[0] * a[2]) % P == 0 and (a[1] * b[2] - b[1] * a[2]) % P == 0


def _recover_x(y, sign):
    if y >= P:
        return None
    x2 = (y * y - 1) * _inv(D * y * y + 1) % P
    if x2 == 0:
        return None if sign else 0
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P != 0:
        x = x * SQRT_MINUS_ONE % P
    if (x * x - x2) % P != 0:
        return None
    if (x & 1) != sign:
        x = P - x
    return x


_GY = 4 * _inv(5) % P
_GX = _recover_x(_GY, 0)
G = (_GX, _GY, 1, _GX * _GY % P)
IDENTITY = (0, 1, 1, 0)


def _compress(point):
    zinv = _inv(point[2])
    x, y = point[0] * zinv % P, point[1] * zinv % P
    return (y | ((x & 1) << 255)).to_bytes(32, "little")


def _decompress(data):
    if len(data) != 32:
        return None
    y = int.from_bytes(data, "little")
    sign = y >> 255
    y &= (1 << 255) - 1
    x = _recover_x(y, sign)
    if x is None:
        return None
    point = (x, y, 1, x * y % P)
    # Only the canonical encoding of a point is taken.
    return point if _compress(point) == data else None


def _hash_int(data):
    return int.from_bytes(hashlib.sha512(data).digest(), "little")


def _expand(seed):
    if len(seed) != 32:
        raise ValueError("an Ed25519 seed is 32 bytes")
    h = hashlib.sha512(seed).digest()
    a = int.from_bytes(h[:32], "little")
    a &= (1 << 254) - 8
    a |= 1 << 254
    return a, h[32:]


def public_key(seed):
    """The public key of a 32-byte seed."""
    a, _ = _expand(seed)
    return _compress(_mul(a, G))


def sign(seed, message):
    """The deterministic signature of message under the seed's key."""
    a, prefix = _expand(seed)
    public = _compress(_mul(a, G))
    r = _hash_int(prefix + message) % L
    big_r = _compress(_mul(r, G))
    h = _hash_int(big_r + public + message) % L
    s = (r + h * a) % L
    return big_r + s.to_bytes(32, "little")


def _small_order(point):
    return _equal(_mul(8, point), IDENTITY)


def verify(public, message, signature):
    """Whether signature signs message under the public key."""
    if len(public) != 32 or len(signature) != 64:
        return False
    a = _decompress(public)
    r = _decompress(signature[:32])
    if a is None or r is None or _small_order(a) or _small_order(r):
        return False
    s = int.from_bytes(signature[32:], "little")
    if s >= L:
        return False
    h = _hash_int(signature[:32] + public + message) % L
    return _equal(_mul(s, G), _add(r, _mul(h, a)))
