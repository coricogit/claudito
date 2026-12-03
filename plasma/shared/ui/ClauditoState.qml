import QtQuick
import org.kde.plasma.plasma5support as P5Support

import "../code/hats.js" as Hats
import "../code/strings.js" as S

// What Claude Code is doing right now. claudito-watch (a systemd user unit)
// picks the session to show and its mode and writes them to
// $XDG_RUNTIME_DIR/claudito/view.json, with the other awake sessions, its
// subagents, the summary of its last turn and the plan limit closest to
// running out; this reads that file and works out the hat and caption. It
// also reads the buddy's settings (~/.local/state/claudito/plasma.json), so the
// usage widget dresses its tiny Claudito the same way.
// Shared by the desktop buddy and the usage widget.
Item {
  id: root
  visible: false

  property string mode: "sleep"
  property string hat: "nightcap"
  property string tool: ""
  property string detail: ""
  property string project: ""
  property string session: ""
  // What it goes back to doing once you answer, while it waits.
  property string resume: ""
  property real ts: 0
  // When you sent the message being worked on.
  property real turn: 0
  // [{id, mode, detail, type}] of its subagents at work.
  property var agents: []
  // What the last turn did: {add, del, files, cmds, errs}, or {}.
  property var stats: ({})
  // The process of the session and its parents, to find its window.
  property var pids: []
  // The other awake sessions [{session, mode, tool, detail, project, resume, pids}]
  // and how many more there are.
  property var others: []
  property int moreOthers: 0
  // {pct, resetsAt} of the plan limit closest to running out, or {}.
  property var limit: ({})
  // The season where you live, "" until it is known.
  property string season: ""
  // Do not disturb is on (and the settings say to respect it).
  property bool quiet: false
  // claudito-watch is writing view.json.
  property bool watching: false
  property real now: Date.now() / 1000

  // The buddy's settings, as the desktop widget saved them.
  property var settings: ({})

  readonly property bool busy: toolModes.indexOf(mode) >= 0 || mode === "thinking" || mode === "compact"
  readonly property var toolModes: ["build", "terminal", "search", "explore", "lead", "plan", "create", "work"]

  readonly property real limitPct: typeof limit.pct === "number" ? limit.pct : -1
  readonly property bool limitReached: limitPct >= 100 && (limit.resetsAt || 0) > now
  // At the limit Claude Code can't work: Claudito naps until the reset.
  readonly property string shownMode: limitReached && ["idle", "sleep", "done"].indexOf(mode) >= 0 ? "sleep" : mode
  readonly property bool summary: mode === "done" && Object.keys(stats).length > 0

  // Hook text is untrusted: keep it short and on one line.
  function clean(value, limit) {
    var text = String(value || "").replace(/\s+/g, " ").trim()
    return text.length > limit ? text.slice(0, limit - 1) + "…" : text
  }

  function num(value) {
    var n = Number(value)
    return isFinite(n) && n > 0 ? n : 0
  }

  function fmtNum(n) { return Number(n).toLocaleString(Qt.locale(), "f", 0) }

  function cleanPids(list) {
    if (!Array.isArray(list)) return []
    return list.slice(0, 16).map(function(p) { return Math.floor(Number(p)) }).filter(function(p) { return p > 1 })
  }

  function labelFor(m, t, d) {
    switch (m) {
    case "wake": return S.t("mode.wake")
    case "thinking": return S.t("mode.thinking")
    case "build": return d ? S.t("mode.build").arg(d) : S.t("mode.buildPlain")
    case "terminal": return d ? S.t("mode.terminal").arg(d) : S.t("mode.terminalPlain")
    case "search": return d ? S.t("mode.search").arg(d) : S.t("mode.searchPlain")
    case "explore": return d ? S.t("mode.explore").arg(d) : S.t("mode.explorePlain")
    case "lead": return d ? S.t("mode.lead").arg(d) : S.t("mode.leadPlain")
    case "plan": return S.t("mode.plan")
    case "create": return d ? S.t("mode.create").arg(d) : S.t("mode.createPlain")
    case "work": return t ? S.t("mode.work").arg(t) : S.t("mode.workPlain")
    case "compact": return S.t("mode.compact")
    case "waiting": return S.t("mode.waiting")
    case "oops": return S.t("mode.oops")
    case "done": return S.t("mode.done")
    case "idle": return S.t("mode.idle")
    default: return S.t("mode.sleep")
    }
  }

  // The hat a session wears: while it waits, the one of what it goes back to.
  function hatOf(m, resumeMode) {
    if (m === "waiting") return Hats.hatFor(resumeMode || "thinking")
    if (m === "oops") return ""
    return Hats.hatFor(m)
  }

  function shortTime(sec) {
    sec = Math.max(0, Math.round(sec))
    var h = Math.floor(sec / 3600), m = Math.floor(sec % 3600 / 60)
    if (h > 0) return S.t("dur.hm").arg(h).arg(m)
    if (m > 0) return S.t("dur.m").arg(m)
    return S.t("dur.s").arg(sec)
  }

  readonly property string label: {
    if (limitReached && shownMode === "sleep") return S.t("limit.reached")
    if (summary && turn > 0 && ts > turn) return S.t("summary.doneIn").arg(shortTime(ts - turn))
    return labelFor(mode, tool, detail)
  }

  // The lines under the label: the summary of the task, or the project.
  readonly property var subLines: {
    if (limitReached && shownMode === "sleep")
      return [S.t("limit.backAt").arg(new Date(limit.resetsAt * 1000).toLocaleTimeString(Qt.locale(), "HH:mm"))]
    if (summary) {
      var out = []
      if (stats.files > 0 || stats.add > 0 || stats.del > 0)
        out.push(S.tn("summary.lines", stats.files || 0).arg(fmtNum(stats.add || 0)).arg(fmtNum(stats.del || 0)).arg(fmtNum(stats.files || 0)))
      if (stats.cmds > 0 || stats.errs > 0)
        out.push(S.tn("summary.cmds", stats.cmds || 0).arg(fmtNum(stats.cmds || 0))
                 + " · " + S.tn("summary.errs", stats.errs || 0).arg(fmtNum(stats.errs || 0)))
      return out
    }
    if (!project || mode === "sleep") return []
    return [agents.length > 1 ? project + " · " + S.tn("agents", agents.length).arg(agents.length) : project]
  }

  function readView(text) {
    var v
    try {
      v = JSON.parse(text)
    } catch (e) {
      return   // half-written: try again on the next read
    }
    if (!v || typeof v !== "object") return
    watching = true
    var before = session
    tool = clean(v.tool, 40)
    detail = clean(v.detail, 60)
    project = clean(v.project, 60)
    season = clean(v.season, 10)
    resume = clean(v.resume, 20)
    quiet = v.quiet === true
    ts = num(v.ts)
    turn = num(v.turn)
    pids = cleanPids(v.pids)
    var list = Array.isArray(v.agents) ? v.agents.slice(0, 12) : []
    agents = list.filter(function(a) { return a && typeof a === "object" }).map(function(a) {
      return { id: clean(a.id, 64), mode: clean(a.mode, 20) || "thinking", detail: clean(a.detail, 60), type: clean(a.type, 32) }
    })
    var st = v.stats && typeof v.stats === "object" ? v.stats : {}
    var nextStats = {}
    var keys = ["add", "del", "files", "cmds", "errs"]
    for (var i = 0; i < keys.length; i++) if (num(st[keys[i]]) > 0) nextStats[keys[i]] = Math.floor(num(st[keys[i]]))
    stats = nextStats
    var crowd = Array.isArray(v.others) ? v.others.slice(0, 3) : []
    others = crowd.filter(function(o) { return o && typeof o === "object" }).map(function(o) {
      return { session: clean(o.session, 64), mode: clean(o.mode, 20) || "idle", tool: clean(o.tool, 40),
               detail: clean(o.detail, 60), project: clean(o.project, 40), resume: clean(o.resume, 20),
               pids: cleanPids(o.pids) }
    })
    moreOthers = Math.min(99, Math.floor(num(v.more)))
    var lim = v.limit && typeof v.limit === "object" ? v.limit : {}
    limit = typeof lim.pct === "number" && isFinite(lim.pct)
      ? { pct: Math.max(0, Math.min(100, lim.pct)), resetsAt: num(lim.resetsAt) } : {}
    show(clean(v.mode, 20) || "sleep", clean(v.session, 64), before)
  }

  function show(next, nextSession, before) {
    var was = mode
    session = nextSession || ""
    if (next === mode && session === before) return
    mode = next
    if (mode === "waiting") {
      // Keep the hat of what it was doing; coming from rest, the one of what it will do.
      if (["idle", "sleep", "done", "wake", ""].indexOf(was) >= 0 || session !== before) hat = hatOf("waiting", resume)
    } else if (mode !== "oops") hat = Hats.hatFor(mode)
  }

  function readSettings(text) {
    var s = {}
    try { s = JSON.parse(text || "{}") || {} } catch (e) { return }
    if (typeof s === "object") settings = s
  }

  // Both files in one read: view.json, a separator line, plasma.json.
  P5Support.DataSource {
    id: reader
    engine: "executable"
    interval: 1000
    readonly property string cmd: "cat \"${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/claudito/view.json\" 2>/dev/null; "
      + "echo; echo @@claudito@@; cat \"$HOME/.local/state/claudito/plasma.json\" 2>/dev/null"
    connectedSources: [cmd]
    onNewData: function(source, data) {
      var parts = String(data.stdout || "").split("@@claudito@@")
      var view = (parts[0] || "").trim()
      root.now = Date.now() / 1000
      if (view) root.readView(view)
      else { root.watching = false; root.show("sleep", "", root.session) }
      root.readSettings((parts[1] || "").trim())
    }
  }
}
