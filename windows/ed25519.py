"""Ed25519 signatures (RFC 8032) in plain Python, to check Claudito's updates.

The Python that the installer carries has no cryptography library, and this
is all it needs: updater.py checks that a new installer was signed with one
of the keys in update_keys.py, and installer/sign.py signs it.

It follows the reference code of RFC 8032, section 6, and rejects what that
code rejects: points that aren't on the curve, coordinates of p or more and
an S of L or more (a second form of the same signature). It is not
constant-time, which matters only for signing: do that on your own computer.
"""
import hashlib

P = 2 ** 255 - 19
L = 2 ** 252 + 27742317777372353535851937790883648493   # the order of the base point
D = -121665 * pow(121666, P - 2, P) % P
SQRT_M1 = pow(2, (P - 1) // 4, P)


def _h(data):
    return int.from_bytes(hashlib.sha512(data).digest(), "little")


def _add(a, b):
    # Extended coordinates (X, Y, Z, T), x = X/Z, y = Y/Z, x*y = T/Z.
    A = (a[1] - a[0]) * (b[1] - b[0]) % P
    B = (a[1] + a[0]) * (b[1] + b[0]) % P
    C = 2 * a[3] * b[3] * D % P
    Dd = 2 * a[2] * b[2] % P
    E, F, G, H = B - A, Dd - C, Dd + C, B + A
    return (E * F % P, G * H % P, F * G % P, E * H % P)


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


def _x(y, sign):
    if y >= P:
        return None
    x2 = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    if x2 == 0:
        return None if sign else 0
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P:
        x = x * SQRT_M1 % P
    if (x * x - x2) % P:
        return None
    return P - x if (x & 1) != sign else x


def _decode(data):
    if len(data) != 32:
        return None
    y = int.from_bytes(data, "little")
    sign, y = y >> 255, y & ((1 << 255) - 1)
    x = _x(y, sign)
    return None if x is None else (x, y, 1, x * y % P)


def _encode(point):
    zi = pow(point[2], P - 2, P)
    x, y = point[0] * zi % P, point[1] * zi % P
    return (y | ((x & 1) << 255)).to_bytes(32, "little")


_GY = 4 * pow(5, P - 2, P) % P
_GX = _x(_GY, 0)
BASE = (_GX, _GY, 1, _GX * _GY % P)


def _expand(secret):
    if len(secret) != 32:
        raise ValueError("an Ed25519 private key has 32 bytes")
    h = hashlib.sha512(secret).digest()
    a = int.from_bytes(h[:32], "little")
    a &= (1 << 254) - 8
    a |= 1 << 254
    return a, h[32:]


def public_key(secret):
    """The 32-byte public key of a 32-byte private key."""
    return _encode(_mul(_expand(secret)[0], BASE))


def sign(secret, message):
    """The 64-byte signature of message (bytes)."""
    a, prefix = _expand(secret)
    public = _encode(_mul(a, BASE))
    r = _h(prefix + message) % L
    R = _encode(_mul(r, BASE))
    s = (r + _h(R + public + message) % L * a) % L
    return R + s.to_bytes(32, "little")


def verify(public, message, signature):
    """True only if signature is that of message by public's private key."""
    if not isinstance(public, bytes) or not isinstance(signature, bytes) or len(signature) != 64:
        return False
    A = _decode(public)
    R = _decode(signature[:32])
    s = int.from_bytes(signature[32:], "little")
    if A is None or R is None or s >= L:
        return False
    k = _h(signature[:32] + public + message) % L
    return _equal(_mul(s, BASE), _add(R, _mul(k, A)))
