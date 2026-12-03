# Claudito for KDE Plasma 6

*[Leer en español](README.es.md)*

The same as Windows 1.2 (and Omarchy 1.3), as two Plasma widgets:

- **Claudito** (on the desktop): the buddy, with a hat for each kind of work.
  - A **speech bubble** over its head says what it is doing and in which project; you can use the
    classic caption under it instead, or show it only when something changes.
  - When a task ends, a **wooden sign** sums it up: time, lines, files, commands and errors.
  - Its **subagents** follow it as little Clauditos on its right; the other awake **sessions**
    stand on its left with their project under them.
  - **Click** a Claudito (or the main one while it waits or has just finished) to go to that
    session's window.
  - A **battery** over its head shows the plan limit closest to running out: on hover, and always
    from 80 %, when it also sweats. At 100 % it naps until the reset.
  - **Seasons**: hat and outfit for the season where you live (from your time zone).
  - **Colours**: coral, Kanagawa, mint, midnight or the Plasma accent.
- **Claudito Usage** (in the panel): a tiny Claudito whose face follows Claude, with a **!** while
  it waits for you, and the 5-hour window's %. Open it for plan limits, the current session,
  tokens, projects, models and **Activity** (a 20-week calendar, your streak and achievements).

**Notifications**: Plasma tells you when Claude has waited for you for over 5 seconds and when a
task of a minute or more ends, with a button to go to its window. Optional 8-bit **sounds**.
With *Do not disturb* on, Claudito hides and stays quiet.

Everything is set with right-click on Claudito > *Configure Claudito…*.

## Install

You need Plasma 6, `python3`, `jq` and `notify-send` (libnotify).

```bash
git clone https://github.com/coricogit/claudito.git ~/src/claudito
cd ~/src/claudito
git checkout plasma-1.3
./install.sh
```

The installer:

- connects Claude Code with `claudito-setup`: `claudito-hook` hooks and the `claudito-statusline`
  status line in `~/.claude/settings.json` (your other settings are kept, with a backup)
- installs and starts `claudito-watch.service`, a user service that follows Claude Code, sends the
  notifications and plays the sounds
- installs both widgets; add them with right-click > *Add Widgets*

Don't move the folder after installing. To update: `git pull && ./install.sh`.
To remove everything: `./install.sh --uninstall`.

Gravity, the self-updater and the Win+Alt+C shortcut are Windows-only.
