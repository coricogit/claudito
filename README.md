# Claudito — Claude Code desktop buddy for Windows 11

A little character on your Windows desktop that shows what
[Claude Code](https://claude.com/claude-code) is doing, with a different hat
or helmet for each kind of work.

*[Leer en español](README.es.md)* · Using KDE Plasma? See [claudito-plasma](https://github.com/coricogit/claudito-plasma). On Omarchy: [omarchy-claudito](https://github.com/coricogit/omarchy-claudito).

| Claude Code is… | Hat | Animation |
|---|---|---|
| Thinking about your message | Propeller beanie | Propeller spins, looks up, "…" |
| Editing or writing files | Construction hard hat | Hammers away |
| Running terminal commands | Miner's helmet | Types fast, lamp beam |
| Reading or searching code | Detective deerstalker | Magnifier sweep |
| Searching the web | Pith helmet | Walks in place |
| Running subagents | Captain's cap | Points ahead |
| Planning / tracking tasks | Wizard hat | Sparkles |
| Making artifacts, skills, MCP calls | Beret | Paints |
| Waiting for your permission or answer | (keeps its hat) | Waves, "!" bubble |
| A tool failed | — | Sweat drop |
| Compacting the conversation | — | Squashes a box of papers |
| Finished | Party hat | Jumps with stars |
| Nothing going on for 10 min | Nightcap | Zzz |

Claudito lives in a transparent, frameless window that stays above your other
windows. Above it, a speech bubble says what it's doing and in which project.

## Install

Download **Claudito-Setup** from the
[latest release](https://github.com/coricogit/claudito/releases/latest) and run
it. It doesn't need Python or administrator rights, connects Claudito to Claude
Code and can be removed from *Settings > Apps*. It isn't signed, so Windows may
show a blue "Windows protected your PC" notice: *More info > Run anyway*.

From version 1.1.0 on it updates itself: it looks for a new version on GitHub
every few hours, checks the download and installs it when Claude Code is at
rest. Turn it off with *Update automatically* in the tray menu. Version 1.0.0
doesn't do this yet: run the new installer once.

Updates are signed. Claudito only installs an installer signed with one of the
keys in `windows/update_keys.py`, which is done away from GitHub with
`installer/sign.py`. So even someone who got into the GitHub account couldn't
slip an installer of their own into the installed copies.

You need Claude Code running on this computer: the `claude` command in a
terminal, or a **Local** session in the Code tab of the Claude desktop app.
Cloud sessions don't run your local hooks, so Claudito can't see them.

### If you already had Claudito from the source code

Just run the installer: it closes the old copy, moves the hooks and *Start with
Windows* to the new one and keeps your settings. Then:

- close the Claude Code sessions that were open (or run `/hooks` in them)
  before deleting the old folder: they may still be using its hook
- delete the old folder, and nothing else. Don't run its
  `install.py --uninstall`: it would disconnect the new copy too. If you
  already did, run the installer again

### From the source code

Needs [Python 3.9+](https://www.python.org/downloads/windows/) (tick **Add
python.exe to PATH**).

```powershell
git clone https://github.com/coricogit/claudito.git $HOME\src\claudito
py $HOME\src\claudito\windows\install.py
```

Or double-click `windows\instalar.bat`, which does the same and keeps the
output in `windows\install.log`.

The installer:

- installs PySide6 for that Python if it's missing
- adds `windows\claudito_hook.py` as an async Claude Code hook and
  `windows\claudito_statusline.py` as the status line to
  `%USERPROFILE%\.claude\settings.json` (your other settings and hooks are
  kept, an existing status line is left alone, and a backup goes to
  `settings.json.claudito-backup`)
- makes Claudito start when you log in (`--no-autostart` to skip)
- starts it (`--no-start` to skip)

New Claude Code sessions pick the hooks up on their own. In a terminal session
that is already open, run `/hooks` once; in the desktop app, start a new
session.

Update with `git pull` and run `install.py` again (the hook paths are stored
in `settings.json`, so keep the folder where it is or reinstall after moving
it). Remove everything with `py windows\install.py --uninstall`.

## Using it

**The buddy** starts in the bottom-right corner of your main screen.

- drag it anywhere: it remembers where you left it, even across reboots
- click it to make it hop; if Claude is waiting for you or has just finished,
  it also brings that session's terminal or app to the front (so does clicking
  a notification)
- right-click it for the menu
- **Win+Alt+C** shows or hides it from anywhere (it can be turned off in the
  menu)

Above it, a **speech bubble** says what it's doing and in which project
(*Caption* switches back to the classic caption underneath, or shows it only
when something changes or you hover it). When a task ends the bubble turns
into a **wooden sign** with a summary: how long it took, lines added and
removed, files changed, commands and errors.

When it starts **subagents**, little Clauditos follow it, each wearing the hat
of what it does, and leave when they finish.

A **battery** over its head shows the plan limit closest to running out: when
you hover it, and always from 80 %, when it also sweats while working. At
100 % it naps and says when it will be back.

**Gravity** (in the menu, off at first): let go of it and it falls, with a
bounce, onto the taskbar or onto the top edge of the window below it, sits
there with its legs hanging and moves with the window. Close, minimize or
maximize that window and it falls again.

*Colour* changes its body: coral, Kanagawa, mint, midnight or the Windows
accent colour. The tray icon and the usage panel follow it.

**The tray icon** is a mini Claudito whose face follows what Claude is doing:
asleep, focused while it works, happy when it's done, worried when something
fails. An orange **!** appears when Claude Code is waiting for you. Hover it to
see what Claude is doing, how many tokens it has written today and how much of
your plan's 5-hour and weekly limits is used, and, when the 5-hour window would
run out before it resets, at what time. From 80 % it looks worried.

- **click**: the usage panel
- **middle-click**: show or hide the buddy
- **right-click**: show the buddy, usage, size (small / medium / large),
  colour, caption, clothes, always on top, notifications and sounds, hide behind
  full-screen apps, hide in games (also windowed ones), keep quiet with Do not disturb, gravity, the Win+Alt+C
  shortcut, start with Windows, quit

**Seasons**: Claudito dresses for the season where you live (from the country
in Windows settings, so it is right in both hemispheres). The hat shows when
it has no work hat on (asleep too, instead of the nightcap); the outfit,
always. The tray icon and the face in the usage panel wear both. *Clothes* in
the menu picks another one, takes either piece off, or skips special dates.

| Season | Hat | Outfit |
|---|---|---|
| Spring | Flower crown | Gardening overalls |
| Summer | Straw hat | Hawaiian shirt |
| Autumn | Acorn cap with a leaf | Knitted sweater |
| Winter | Bobble hat | Scarf |

**Special dates** win over the season while they last.

| Date | When | Hat | Outfit |
|---|---|---|---|
| Valentine's Day | 13-14 February | Heart headband | Pink sweater with hearts |
| Mexican Independence Day (Mexico) | 13-16 September | Sombrero | Tricolour with the eagle |
| Halloween | 24-31 October | Witch hat | Pumpkin |
| Day of the Dead (Mexico, Central America) | 1-2 November | Marigold crown | Catrín suit |
| Christmas | 1 December to 6 January | Santa hat | Christmas sweater |

**Several sessions**: every session that is awake gets its own Claudito, a
little smaller and with its project underneath; the one that needs you is in
front, then the ones working, then the idle ones. Past three, the rest show as
"+2". Click one to go to its window.

**Notifications**: Windows tells you when Claude has been waiting for you for
more than 5 seconds and when a task of a minute or more ends. The notification
goes away by itself after 5 seconds. Permissions in the Claude desktop app are
left to the app's own notifications.

**Before the limit** (under *Notifications*): once per 5-hour window, when at
the current pace you'd reach it before it resets, or at 90 %; and once a week
if the week runs 10 points over an even pace (past 25 %).

**While Claude waits for a permission**, the bubble says what it wants to do
("Wants to run") and shows the command or file it asks for.

**Answer permissions** (in the menu, off at first): **Allow once** and
**Deny** buttons in the bubble, with the whole command. The terminal asks as
always, and whichever you answer first counts. Commands too long to show
whole, commands with hidden characters and file edits are only answered in
the terminal, and there is no "always allow". It adds one more Claude Code
hook, `windows\claudito_answer.py` on `PermissionRequest`, which waits up to
10 minutes for the button; if you answer in the terminal, or Claudito isn't
running, it ends without deciding anything. It works in sessions started
after you turn it on.

**Task progress**: when Claude Code keeps a to-do list, the bubble says which
task it is on ("Task 4 of 7").

**Sounds** (under *Notifications*, off at first): an 8-bit beep when Claude
starts waiting for you and another when a task of 10 seconds or more ends.

**Do not disturb**: while Windows' Do not disturb is on or during a
presentation, Claudito hides and neither notifies nor beeps; only the tray icon
stays. *Keep quiet with Do not disturb* turns this off.

**Full screen**: the buddy hides while a game, video or presentation covers
its screen.

If the icon isn't visible, it's under the **^** arrow in the taskbar. Drag it
onto the taskbar, or turn it on in *Settings > Personalization > Taskbar >
Other system tray icons*.

`windows\reiniciar.bat` closes Claudito and opens it again.

## Usage panel

Click the tray icon. On top, the buddy, your plan and what Claude is doing;
then two tabs (keys **1** and **2**; **Esc** closes it).

**Now**:

- a card for each plan limit, 5-hour window and week, side by side: a ring
  with the percent, when it resets and one line on how it's going. For the
  5-hour window, when you'd reach 100 % at the pace of the last half hour; for
  the week, how many points over or under an even pace to the reset you are,
  with a tick on the ring where that pace would be (hover the line for the
  percent a day left). The card turns red when it needs a look
- the current Claude Code session: name, model and project, context used, time
  with lines added and removed, and the API-equivalent cost
- your account (email hidden until you click it)

**Activity** (with both limits in one ring at the top):

- **today with Claude**: how long it has been at work, as a timeline coloured
  by what it did (editing, terminal, reading, web…), counting sessions that run
  side by side once. It is rebuilt from the session histories, so it also covers
  the time before Claudito was opened
- tokens written/read, replies and sessions for today, 7 and 30 days
- a 14-day chart (from the first day there is data for; until there are 14,
  its title says how many it has) and the projects and models you use most
- a calendar of your activity over the last 20 weeks, your streak of days in a
  row and a few achievements (a week in a row, 1 M tokens, 100 sessions, night
  owl, 3-hour marathon), counted over all your transcripts

And on both, a button to open your usage page on claude.ai. It closes when you click elsewhere. Everything comes from files Claude Code
keeps on your computer (`~/.claude.json` and the session histories in
`~/.claude\projects`); none of it is sent anywhere. The session and plan limits come from
Claude Code's status line, which the terminal runs and the Code tab of the
Claude desktop app doesn't. With no status line for over 5 minutes (you only
use the app), Claudito asks Anthropic for the limits, as `/usage` does, with
the sign-in Claude Code keeps in `~/.claude\.credentials.json`: at most once
every 5 minutes, that request only, and it never refreshes the token itself.
Turn it off with *Plan limits from Anthropic* in the tray menu.

With the desktop app, sessions working in a *worktree* are named after their
repository, and conversations outside a project after the conversation.

## How it works

Claude Code's hook, status line and usage data are Python scripts written for
Linux, the same as in [Claudito for KDE Plasma](https://github.com/coricogit/claudito-plasma);
Windows runs them through `windows\compat.py`. The pixel art comes from the
Plasma widgets too, kept in `windows\qml\buddy` and `windows\qml\usage`:

| Piece | Windows file | Code it runs |
|---|---|---|
| Hook | `windows\claudito_hook.py` | `claudito-hook` |
| Status line | `windows\claudito_statusline.py` | `claudito-statusline` |
| Usage data | in-process, in a thread | `claudito-usage` |
| Buddy window | `windows\qml\Buddy.qml` | `qml\buddy\Character.qml`, `hats.js`, `sprites.js`, `strings.js` |
| Usage panel | `windows\qml\UsagePanel.qml` | `qml\usage\MiniClaudito.qml`, `strings.js` |
| What to show, notifications | `windows\activity.py` | — |
| Plan limits on the tray icon | `windows\limits.py` | `claudito-usage` |
| Seasons | `windows\seasons.py` | `Character.qml`, `sprites.js` |
| Full-screen and game detection | `windows\fullscreen.py` | — |
| Limit forecast, week's pace, today's timeline | `windows\insights.py` (same as Omarchy's) | — |
| Updates (installed copy only) | `windows\updater.py` | — |
| Gravity | `windows\gravity.py` | — |
| Going to a session's window, Do not disturb | `windows\focus.py` | — |
| Sounds | `windows\chimes.py` | — |
| Win+Alt+C shortcut | `windows\hotkey.py` | — |
| Body colours | `windows\skins.py` | `Character.qml`, `MiniClaudito.qml` |
| App and tray | `windows\claudito.pyw` | — |

`windows\compat.py` points the scripts' `$XDG_RUNTIME_DIR` and
`$XDG_CACHE_HOME` at `%LOCALAPPDATA%`, so everything lives in
`%LOCALAPPDATA%\claudito` (`state.json`, `statusline.json` and caches). It
also stands in for `fcntl` with `msvcrt` file locks, retries `os.replace`
while the app is reading the file, finds `claude.exe`/`claude.cmd` for
`claude auth status` without flashing a console, and understands `C:\` paths
when naming projects.

Qt Quick draws with its software renderer on Windows: it keeps the transparent
window reliable on every graphics card, and a 60 × 50 pixel sprite costs
nothing. Set `CLAUDITO_GRAPHICS=d3d11` or `opengl` to try hardware rendering.

To run it by hand: double-click `windows\claudito.pyw`, or
`pyw windows\claudito.pyw`. Run it with `py` instead to see QML errors in the
console. Only one copy runs at a time.

No hook fires when you answer a permission prompt, press Esc or close the
terminal, so `activity.py` also looks at the status Claude Code keeps in
`~/.claude\sessions`. That folder is internal to Claude Code: if it changes,
Claudito goes back to relying on the hooks alone.

If the hook fails it says so in `%LOCALAPPDATA%\claudito\hook.log`; the app,
in `claudito.log` next to it.

Tests: `py -m unittest discover -s windows/tests`. To try a copy without
touching yours: `CLAUDITO_PROFILE=test` gives it settings of its own, and
another `LOCALAPPDATA` a data folder of its own.

The caption shows file names, search patterns, web domains and the
descriptions of terminal commands, never file contents.

## License

[MIT](LICENSE). The installer also carries Python and Qt, under their own
licenses: [THIRD-PARTY.txt](installer/licenses/THIRD-PARTY.txt). Build it with
`py installer\build.py`.

Claudito is an unofficial project, not made or endorsed by Anthropic.
