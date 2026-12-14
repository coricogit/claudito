#!/usr/bin/env bash
# Claudito for KDE Plasma moved to its own repository:
#   https://github.com/coricogit/claudito-plasma
# This repository is now the Windows version. If you cloned it on Linux for
# Plasma, running this (as in `git pull && ./install.sh`) moves your copy
# there and runs the real installer, with the same arguments.
set -euo pipefail
cd "$(dirname "$0")"
NEW=https://github.com/coricogit/claudito-plasma.git
echo "Claudito for KDE Plasma moved to $NEW: switching this copy to it."
git remote set-url origin "$NEW"
git fetch origin
git checkout -B main origin/main
exec ./install.sh "$@"
