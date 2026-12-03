#!/bin/bash
# Installs Claudito for KDE Plasma 6: connects Claude Code (hooks and status
# line), the claudito-watch user service (it follows Claude Code, sends the
# notifications and plays the sounds) and the two widgets (the desktop buddy
# and the usage panel).
#
#   ./install.sh              install (or update)
#   ./install.sh --uninstall  remove all of it again

set -euo pipefail

DIR="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
ID=org.corico.claudito
USAGE_ID=org.corico.claudito.usage
BINDIR="$HOME/.local/bin"
UNIT=claudito-watch.service
UNIT_DIR="$HOME/.config/systemd/user"
LINKS=(claudito-usage claudito-focus claudito-setup)
# Links of older versions: Claude Code now runs the scripts in this folder.
OLD_LINKS=(claudito-hook claudito-statusline)

step() { printf '\n\e[1m==> %s\e[0m\n' "$*"; }
need() { command -v "$1" >/dev/null || { echo "Missing: $1" >&2; exit 1; }; }
need jq
need python3
need kpackagetool6

if [[ ${1:-} == "--uninstall" ]]; then
  step "Disconnecting Claude Code"
  "$DIR/claudito-setup" --remove || true
  step "Stopping claudito-watch"
  systemctl --user disable --now "$UNIT" 2>/dev/null || true
  rm -f "$UNIT_DIR/$UNIT"
  systemctl --user daemon-reload
  for f in "${LINKS[@]}" "${OLD_LINKS[@]}"; do [[ -L $BINDIR/$f ]] && rm -f "$BINDIR/$f"; done
  step "Removing the Plasma widgets"
  kpackagetool6 -t Plasma/Applet -r "$ID" || true
  kpackagetool6 -t Plasma/Applet -r "$USAGE_ID" || true
  rm -rf "${XDG_CACHE_HOME:-$HOME/.cache}/claudito"
  rm -rf "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/claudito"
  echo "Done. Your settings stay in ~/.local/state/claudito."
  exit 0
fi

step "Scripts"
mkdir -p "$BINDIR"
for f in claudito-hook claudito-statusline claudito-usage claudito-watch claudito-focus claudito-setup; do
  chmod +x "$DIR/$f"
done
for f in "${LINKS[@]}"; do
  ln -sfn "$DIR/$f" "$BINDIR/$f"
  echo "$BINDIR/$f -> $DIR/$f"
done

step "Claude Code hooks and status line"
"$DIR/claudito-setup"
for f in "${OLD_LINKS[@]}"; do [[ -L $BINDIR/$f ]] && rm -f "$BINDIR/$f"; done

step "claudito-watch (user service)"
mkdir -p "$UNIT_DIR"
sed "s|@DIR@|$DIR|g" "$DIR/plasma/$UNIT" > "$UNIT_DIR/$UNIT"
systemctl --user daemon-reload
systemctl --user enable "$UNIT" >/dev/null 2>&1 || true
systemctl --user restart "$UNIT"
systemctl --user -q is-active "$UNIT" && echo "Running." || echo "It did not start: journalctl --user -u $UNIT"

step "Plasma widgets"
# Each package gets the shared pieces and the strings built from i18n/.
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
for id in "$ID" "$USAGE_ID"; do
  pkg="$stage/$id"
  cp -r "$DIR/plasma/$id" "$pkg"
  mkdir -p "$pkg/contents/code" "$pkg/contents/ui"
  cp "$DIR"/plasma/shared/code/*.js "$pkg/contents/code/"
  cp "$DIR"/plasma/shared/ui/*.qml "$pkg/contents/ui/"
  # Pieces of one widget that the other uses too (both also serve the
  # Windows version from where they are, so they stay there).
  cp "$DIR/plasma/$ID/contents/code/hats.js" "$pkg/contents/code/"
  cp "$DIR/plasma/$USAGE_ID/contents/ui/MiniClaudito.qml" "$pkg/contents/ui/"
  python3 "$DIR/plasma/make_strings.py" "$DIR/i18n" "$pkg/contents/code/strings.js"
  if kpackagetool6 -t Plasma/Applet -s "$id" &>/dev/null; then
    kpackagetool6 -t Plasma/Applet -u "$pkg"
  else
    kpackagetool6 -t Plasma/Applet -i "$pkg"
  fi
done
echo "Add them with right-click > Add Widgets:"
echo "  \"Claudito\" on the desktop, \"Claudito Usage\" in the panel."
echo "If they were already added, reload Plasma: systemctl --user restart plasma-plasmashell"

cat <<EOT

Claude Code sessions started from now on will drive Claudito.
In a session that is already open, run /hooks once to reload the hooks.
EOT
