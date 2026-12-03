#!/usr/bin/env python3
"""Builds strings.js for the Plasma widgets from i18n/*.json.

    make_strings.py <i18n folder> <out file>

A value is a string, or {"one": ..., "other": ...} for words that change
with a number (S.tn(key, n)).
"""
import json
import os
import sys

src, out = sys.argv[1:]
strings = {}
for name in sorted(os.listdir(src)):
    if name.endswith(".json"):
        with open(os.path.join(src, name), encoding="utf-8") as f:
            strings[os.path.splitext(name)[0]] = json.load(f)

with open(out, "w", encoding="utf-8") as h:
    h.write(".pragma library\n\n// Generated from i18n/*.json by install.sh: edit those instead.\n")
    h.write("var STRINGS = " + json.dumps(strings, ensure_ascii=False, indent=2) + "\n\n")
    h.write("""function table() {
  var lang = Qt.locale().name.split("_")[0]
  return STRINGS[lang] || STRINGS.en
}

function t(key) {
  var v = table()[key]
  if (v === undefined) v = STRINGS.en[key]
  if (v && typeof v === "object") v = v.other
  return v === undefined ? key : v
}

function tn(key, n) {
  var v = table()[key]
  if (v === undefined) v = STRINGS.en[key]
  if (v && typeof v === "object") v = Math.abs(n) === 1 ? v.one : v.other
  return v === undefined ? key : v
}
""")
