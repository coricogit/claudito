"""The public keys that Claudito's updates must be signed with (Ed25519, hex).

The private keys never come near the repository or GitHub: they stay with
whoever publishes Claudito (installer/sign.py keygen writes this file). An
update signed with any of these is accepted; "backup" is kept apart, for
the day "main" is lost or stolen. With no keys, no update is accepted.
"""
KEYS = {}
