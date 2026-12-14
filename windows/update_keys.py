"""The public keys that Claudito's updates must be signed with (Ed25519, hex).

The private keys never come near the repository or GitHub: they stay with
whoever publishes Claudito (installer/sign.py keygen writes this file). An
update signed with any of these is accepted; "backup" is kept apart, for
the day "main" is lost or stolen. With no keys, no update is accepted.
"""
KEYS = {
    "main": "5eff9eb99970e274860647ffb4d7ba74940d4b4adc425195dc16d08871103f26",
    "backup": "b46ff1ed99c408ad2202ae0c197bd9234f5d6a20a61260cee0c37467efdab472",
}
