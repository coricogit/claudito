import QtQuick
import QtQuick.Window
import QtQuick.Layouts
import QtQuick.Controls

// MiniClaudito and the strings come from the Plasma usage widget.
import "../../plasma/org.corico.claudito.usage/contents/ui"
import "../../plasma/org.corico.claudito.usage/contents/code/strings.js" as S

// Claude usage panel, opened from the tray icon. Laid out like Omarchy's
// panel: the buddy and what it's doing on top, then two tabs. Now opens on a
// card for each plan limit, the current Claude Code session and the account;
// Activity has today's timeline, tokens by period, projects, models and the
// streak. Plan limits and the session come from Claude Code's status line,
// which the terminal runs but the Code tab of the Claude desktop app does not,
// so they only show after a terminal session has reported them.
Window {
  id: root

  width: 400
  height: 640
  visible: false
  title: S.t("title")
  color: "transparent"
  flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint

  // Close like a flyout when you click elsewhere.
  onActiveChanged: if (!active && visible) hide()
  onVisibleChanged: if (visible) { now = Date.now() / 1000; showEmail = false; scroll.contentItem.contentY = 0 }

  SystemPalette { id: pal; colorGroup: SystemPalette.Active }

  readonly property color fg: pal.windowText
  readonly property color bg: pal.window
  readonly property color dim: Qt.rgba(fg.r, fg.g, fg.b, 0.6)
  readonly property color accent: backend.skinColors.front || "#EE7E55"
  readonly property color good: "#2F9E44"
  readonly property color warn: "#E67700"
  readonly property color bad: "#E03131"
  readonly property real small: 11
  readonly property int pad: 14
  readonly property bool es: Qt.locale().name.indexOf("es") === 0

  // What the Plasma strings don't have: Omarchy's newer texts.
  readonly property var words: es ? {
    tabNow: "Ahora", tabActivity: "Actividad",
    beforeShort: "100 % a las %1, antes del reinicio", afterShort: "100 % a las %1, tras el reinicio",
    evenShort: "al ritmo", overShort: "%1 pts sobre el ritmo", underShort: "%1 pts bajo el ritmo",
    context: "contexto de %1", cost: "equiv. API", timeHint: "%1 de ellos generando",
    hideEmail: "Ocultar email",
    dayTitle: "Hoy con Claude · %1", dayNone: "Hoy todavía nada con Claude",
    perDay: "Tokens escritos por día · 14 días", gathering: "Tokens escritos por día · recopilando, %1 de %2 días",
    projects: "Proyectos con más uso · 30 días", models: "Modelos · 30 días",
    noLimits: "Los límites del plan y cuándo se reinician llegan desde Claude Code en una terminal (comando claude). Abre una sesión ahí y aparecerán; la pestaña Code de la app de escritorio no los comparte.",
    limitsProblem: "Anthropic no da los límites desde hace %1: %2",
    problem_signin: "no acepta el inicio de sesión. Abre Claude Code para que lo renueve.",
    problem_server: "responde con un error. Claudito lo sigue intentando.",
    problem_answer: "su respuesta ha cambiado y Claudito no la entiende. Busca una versión nueva.",
    problem_offline: "no hay conexión. Claudito lo sigue intentando."
  } : {
    tabNow: "Now", tabActivity: "Activity",
    beforeShort: "100 % at %1, before the reset", afterShort: "100 % at %1, after the reset",
    evenShort: "on pace", overShort: "%1 pts over pace", underShort: "%1 pts under pace",
    context: "context of %1", cost: "API equivalent", timeHint: "%1 of it generating",
    hideEmail: "Hide email",
    dayTitle: "Today with Claude · %1", dayNone: "Nothing with Claude yet today",
    perDay: "Tokens written per day · 14 days", gathering: "Tokens written per day · gathering, %1 of %2 days",
    projects: "Top projects · 30 days", models: "Models · 30 days",
    noLimits: "Plan limits and reset times come from Claude Code in a terminal (the claude command). Start a session there and they'll show up; the Code tab of the Claude desktop app doesn't share them.",
    limitsProblem: "No limits from Anthropic for %1: %2",
    problem_signin: "it refuses the sign-in. Open Claude Code so it renews it.",
    problem_server: "it answers with an error. Claudito keeps trying.",
    problem_answer: "its answer changed and Claudito can't read it. Look for a new version.",
    problem_offline: "there's no connection. Claudito keeps trying."
  }

  property var usage: null
  property real now: Date.now() / 1000
  property bool showEmail: false
  property int period: 0              // 0 today, 1 week, 2 month
  property string activeTab: "now"    // "now" | "activity"

  Connections {
    target: backend
    function onUsageChanged() { root.parseUsage() }
  }
  Component.onCompleted: parseUsage()

  function parseUsage() {
    if (!backend.usageText) return
    try { usage = JSON.parse(backend.usageText) } catch (e) {}
  }

  Timer {
    interval: 1000; running: root.visible; repeat: true
    onTriggered: root.now = Date.now() / 1000
  }

  // 1 and 2 switch tabs, Esc closes.
  Shortcut { sequence: "1"; onActivated: root.activeTab = "now" }
  Shortcut { sequence: "2"; onActivated: root.activeTab = "activity" }
  Shortcut { sequence: "Esc"; onActivated: root.hide() }

  readonly property var account: usage ? usage.account || {} : {}
  readonly property var live: usage ? usage.live : null
  readonly property var limits: live ? live.limits || {} : {}
  readonly property var five: limits.five_hour || null
  readonly property var week: limits.seven_day || null
  readonly property real fivePct: limitPct(five)
  readonly property real weekPct: limitPct(week)
  readonly property bool liveActive: !!(live && live.updated && now - live.updated < 120)
  // When the limits shown were read: by the status line, or from Anthropic
  // every few minutes when only the desktop app is in use.
  readonly property real limitsAt: live ? (live.limitsUpdated || live.updated || 0) : 0
  // Asking Anthropic for the limits has failed several times in a row (planusage.py).
  readonly property var limitsProblem: usage && usage.limitsProblem && usage.limitsProblem.since
                                       ? usage.limitsProblem : null
  readonly property bool limitsFresh: !!limitsAt && now - limitsAt < (live && live.limitsFrom ? 900 : 120)

  // What Omarchy's panel says about each limit: when the 5-hour pace reaches
  // 100 % (only while it's climbing and ahead of now), and how the week goes
  // against an even pace to its reset.
  readonly property var forecast: five && five.forecast && typeof five.forecast.at === "number"
    && fivePct > 0 && five.forecast.at > now ? five.forecast : null
  readonly property bool runningOut: !!forecast && forecast.beforeReset === true
  readonly property var pace: week && week.pace && weekPct >= 0 ? week.pace : null
  readonly property bool weekAhead: !!pace && weekPct >= 25 && pace.ahead >= 10
  readonly property bool strained: fivePct >= 80 || weekPct >= 80 || runningOut || weekAhead

  // The face follows what Claudito is doing (the buddy window sets backend.mode),
  // and worries when little is left of the plan.
  readonly property string mood: {
    switch (backend.mode) {
    case "sleep": return "sleep"
    case "waiting": case "oops": return "worried"
    }
    if (strained) return "worried"
    switch (backend.mode) {
    case "idle": case "done": case "wake": return fivePct >= 50 ? "focus" : "happy"
    default: return "focus"
    }
  }

  // ---------- Formatting ----------

  // Percent of a plan limit, -1 if unknown. A window that has reset since
  // Claude Code last reported counts as empty.
  function limitPct(lim) {
    if (!lim || typeof lim.percent !== "number") return -1
    return typeof lim.resetsAt === "number" && lim.resetsAt <= now ? 0 : lim.percent
  }

  function fmtTokens(n) {
    n = n || 0
    var loc = Qt.locale()
    if (n >= 1e9) return Number(n / 1e9).toLocaleString(loc, "f", 1) + " B"
    if (n >= 1e6) return Number(n / 1e6).toLocaleString(loc, "f", 1) + " M"
    if (n >= 1e3) return Number(n / 1e3).toLocaleString(loc, "f", 1) + " k"
    return Number(n).toLocaleString(loc, "f", 0)
  }

  function fmtNumber(n, decimals) { return Number(n || 0).toLocaleString(Qt.locale(), "f", decimals || 0) }

  function pctText(v) { return v < 0 ? "?" : Math.round(v) + " %" }

  function fmtDuration(sec) {
    sec = Math.max(0, Math.round(sec))
    var d = Math.floor(sec / 86400), h = Math.floor(sec % 86400 / 3600), m = Math.floor(sec % 3600 / 60)
    if (d > 0) return d + " d " + h + " h"
    if (h > 0) return h + " h " + m + " min"
    if (m > 0) return m + " min"
    return sec + " s"
  }

  function clock(ts) {
    return new Date(ts * 1000).toLocaleString(Qt.locale(), ts - now < 86400 ? "HH:mm" : "ddd HH:mm")
  }

  function resetText(lim) {
    if (!lim || !lim.resetsAt) return lim && lim.percent === 0 ? S.t("reset") : ""
    var left = lim.resetsAt - now
    if (left <= 0) return S.t("reset")
    if (left < 86400) return S.t("resetsIn").arg(fmtDuration(left))
    return S.t("resetsAt").arg(new Date(lim.resetsAt * 1000).toLocaleString(Qt.locale(), "ddd d, HH:mm"))
  }

  // The full lines are the cards' tooltips; the cards show the short ones.
  function forecastText(f) { return f ? (f.beforeReset ? S.t("forecastBefore") : S.t("forecastAfter")).arg(clock(f.at)) : "" }
  function forecastShort(f) { return f ? words[f.beforeReset ? "beforeShort" : "afterShort"].arg(clock(f.at)) : "" }
  function paceText(p) {
    if (!p) return ""
    var a = Math.round(p.ahead)
    var how = Math.abs(p.ahead) < 2 ? S.t("paceEven") : a > 0 ? S.t("paceOver").arg(a) : S.t("paceUnder").arg(-a)
    return S.t("pacePerDay").arg(Math.round(p.perDay)) + " · " + how
  }
  function paceShort(p) {
    if (!p) return ""
    if (Math.abs(p.ahead) < 2) return words.evenShort
    return words[p.ahead > 0 ? "overShort" : "underShort"].arg(Math.abs(Math.round(p.ahead)))
  }

  readonly property var act: usage && usage.activity ? usage.activity : null

  // " · 37/100" on an achievement not reached yet.
  function progress(a) {
    if (a.id === "nightOwl") return ""
    if (a.id === "marathon") return " · " + fmtDuration(a.value)
    if (a.id === "million") return " · " + fmtTokens(a.value)
    return " · " + Math.floor(a.value) + "/" + a.goal
  }

  function planName() {
    var p = String(account.subscriptionType || account.planTier || "").slice(0, 30)
    return p ? S.t("plan").arg(p.charAt(0).toUpperCase() + p.slice(1)) : "Claudito"
  }

  // Today's stretches of work (insights.summary), from the transcripts or as
  // Claudito watched them.
  readonly property var today: usage && usage.today && Array.isArray(usage.today.spans) ? usage.today : ({ spans: [], totals: {}, seconds: 0 })
  readonly property var modeColors: ({ build: "#F08C00", terminal: "#5C7CFA", search: "#20C997", explore: "#15AABF",
                                       lead: "#BE4BDB", plan: "#7950F2", create: "#E64980", work: "#868E96",
                                       thinking: "#ADB5BD" })
  function modeColor(m) { return modeColors[m] || "#868E96" }

  function maskEmail(e) {
    e = String(e || "")
    if (!e) return ""
    var at = e.indexOf("@")
    if (at < 0) return "•••"
    return e.slice(0, Math.min(2, at)) + "•••" + e.slice(at)
  }

  // ---------- Frame ----------
  Rectangle {
    anchors.fill: parent
    radius: 10
    color: root.bg
    border.color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.18)
    clip: true

    ColumnLayout {
      anchors.fill: parent
      anchors.margins: 1
      spacing: 0

      // ---------- Hero: the buddy, the plan and what it's doing ----------
      RowLayout {
        Layout.fillWidth: true
        Layout.margins: root.pad
        Layout.bottomMargin: 8
        spacing: 12

        MiniClaudito {
          Layout.preferredWidth: 48
          Layout.preferredHeight: gh * 3
          mood: root.mood
          clothes: JSON.parse(backend.miniClothes)
          colors: backend.skinColors
          headRoom: backend.seasonHat ? 3 : 0
        }

        ColumnLayout {
          Layout.fillWidth: true
          spacing: 1
          Txt {
            text: root.planName()
            font.pixelSize: 16
            font.bold: true
            Layout.fillWidth: true
            elide: Text.ElideRight
          }
          Txt {
            text: backend.activity || "Claudito"
            font.pixelSize: 12
            opacity: 0.8
            Layout.fillWidth: true
            elide: Text.ElideRight
          }
        }

        // Both limits in one ring (5 hours outside, the week inside), only
        // where the quota cards aren't.
        Item {
          visible: root.activeTab !== "now" && (root.fivePct >= 0 || root.weekPct >= 0)
          Layout.preferredWidth: 58
          Layout.preferredHeight: 58
          DualRing {
            anchors.fill: parent
            fivePct: root.fivePct
            weekPct: root.weekPct
            outerColor: root.fivePct >= 80 || root.runningOut ? root.bad : root.accent
            innerColor: root.weekPct >= 80 || root.weekAhead ? root.warn : Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.72)
            trackColor: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.14)
          }
          Txt {
            anchors.centerIn: parent
            text: root.pctText(root.fivePct >= 0 ? root.fivePct : root.weekPct)
            font.pixelSize: 10
            font.bold: true
            color: root.strained ? root.bad : root.fg
          }
        }

        ColumnLayout {
          Layout.alignment: Qt.AlignTop
          spacing: 0
          RowLayout {
            spacing: 0
            ToolButton {
              text: "⟳"
              font.pixelSize: 16
              onClicked: backend.refreshUsage()
              ToolTip.visible: hovered
              ToolTip.text: S.t("refresh")
            }
            ToolButton {
              text: "✕"
              onClicked: root.hide()
            }
          }
        }
      }

      // ---------- Tabs ----------
      TabBar {
        id: tabs
        Layout.fillWidth: true
        Layout.leftMargin: root.pad
        Layout.rightMargin: root.pad
        currentIndex: root.activeTab === "now" ? 0 : 1
        onCurrentIndexChanged: root.activeTab = currentIndex === 0 ? "now" : "activity"
        TabButton { text: root.words.tabNow }
        TabButton { text: root.words.tabActivity }
      }

      // ---------- Body ----------
      ScrollView {
        id: scroll
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.topMargin: 6
        ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
        contentWidth: availableWidth

        ColumnLayout {
          width: scroll.availableWidth
          spacing: 10

          // ==================== NOW: limits, session, account ====================
          ColumnLayout {
            visible: root.activeTab === "now"
            Layout.fillWidth: true
            spacing: 10

            Txt {
              visible: !root.five && !root.week
              text: root.words.noLimits
              opacity: 0.7
              wrapMode: Text.Wrap
              Layout.fillWidth: true
              Layout.topMargin: 4
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
            }

            RowLayout {
              visible: !!root.five || !!root.week
              Layout.fillWidth: true
              Layout.topMargin: 4
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 10
              uniformCellSizes: true

              QuotaCard {
                visible: !!root.five
                label: S.t("fiveHour"); value: root.fivePct; lim: root.five
                forecast: root.forecast
              }
              QuotaCard {
                visible: !!root.week
                label: S.t("week"); value: root.weekPct; lim: root.week
                pace: root.pace
              }
            }

            Txt {
              visible: (!!root.five || !!root.week) && !!root.limitsAt && !root.limitsFresh
              text: S.t("staleLimits").arg(root.fmtDuration(root.now - root.limitsAt))
              font.pixelSize: root.small
              opacity: 0.6
              wrapMode: Text.Wrap
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
            }

            Txt {
              visible: !!root.limitsProblem
              text: root.limitsProblem
                    ? root.words.limitsProblem.arg(root.fmtDuration(root.now - root.limitsProblem.since))
                        .arg(root.words["problem_" + root.limitsProblem.kind] || root.words.problem_offline)
                    : ""
              font.pixelSize: root.small
              color: root.warn
              wrapMode: Text.Wrap
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
            }

            // ---------- Current session ----------
            Section { title: S.t("session") }

            Txt {
              visible: !(root.live && root.live.updated)
              text: S.t("noSession")
              opacity: 0.7
              wrapMode: Text.Wrap
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
            }

            ColumnLayout {
              id: session
              visible: !!(root.live && root.live.updated)
              readonly property var live: root.live || ({})
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 6

              RowLayout {
                Layout.fillWidth: true
                spacing: 6
                Rectangle {
                  width: 7; height: 7; radius: 3.5
                  color: root.liveActive ? root.accent : Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.3)
                }
                Txt {
                  text: String(session.live.sessionName || session.live.project || "").slice(0, 80)
                  font.bold: true
                  elide: Text.ElideRight
                  Layout.fillWidth: true
                }
              }
              Txt {
                text: [session.live.model, session.live.project, session.live.version ? "v" + session.live.version : ""]
                  .filter(function(x) { return x }).map(function(x) { return String(x).slice(0, 40) }).join(" · ")
                font.pixelSize: root.small
                opacity: 0.65
                elide: Text.ElideRight
                Layout.fillWidth: true
              }

              Bar {
                readonly property real ctx: typeof session.live.contextPercent === "number" ? session.live.contextPercent : 0
                value: ctx
                tint: ctx >= 80 ? root.bad : root.accent
                Layout.preferredHeight: 4
              }

              // Context, time and cost as three numbers; the details in their tooltips.
              RowLayout {
                Layout.fillWidth: true
                spacing: 8
                uniformCellSizes: true
                Stat {
                  value: typeof session.live.contextPercent === "number" ? Math.round(session.live.contextPercent) + " %" : "?"
                  label: root.words.context.arg(session.live.contextSize ? root.fmtTokens(session.live.contextSize) : "?")
                }
                Stat {
                  value: session.live.durationMs ? root.fmtDuration(session.live.durationMs / 1000) : "?"
                  label: "+" + root.fmtNumber(session.live.linesAdded) + " / −" + root.fmtNumber(session.live.linesRemoved)
                  hint: session.live.durationMs ? root.words.timeHint.arg(root.fmtDuration((session.live.apiDurationMs || 0) / 1000)) : ""
                }
                Stat {
                  value: typeof session.live.costUsd === "number" ? "$" + root.fmtNumber(session.live.costUsd, 2) : "?"
                  label: root.words.cost
                  hint: S.t("costHint")
                }
              }
            }

            // ---------- The account, at the foot ----------
            ColumnLayout {
              visible: !!root.account.email || !!root.account.loginExpiresAt
              Layout.fillWidth: true
              Layout.topMargin: 8
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 2
              Txt {
                visible: !!root.account.email
                text: root.showEmail ? String(root.account.email || "") : root.maskEmail(root.account.email)
                font.pixelSize: root.small
                opacity: 0.65
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideMiddle
                Layout.fillWidth: true
                MouseArea {
                  id: emailMouse
                  anchors.fill: parent
                  hoverEnabled: true
                  cursorShape: Qt.PointingHandCursor
                  onClicked: root.showEmail = !root.showEmail
                }
                ToolTip.visible: emailMouse.containsMouse
                ToolTip.text: root.showEmail ? root.words.hideEmail : S.t("showEmail")
              }
              Txt {
                visible: !!root.account.loginExpiresAt
                text: root.account.loginExpiresAt
                  ? S.t("loginUntil").arg(new Date(root.account.loginExpiresAt).toLocaleDateString(Qt.locale(), "d MMM yyyy")) : ""
                font.pixelSize: root.small
                opacity: 0.65
                horizontalAlignment: Text.AlignHCenter
                Layout.fillWidth: true
              }
            }
          }

          // ==================== ACTIVITY: usage, calendar, achievements ====================
          ColumnLayout {
            visible: root.activeTab === "activity"
            Layout.fillWidth: true
            spacing: 10

            Section { title: S.t("usage") }

            // Today's timeline: a stretch per hat, from the hour it started to now.
            Txt {
              text: root.today.seconds > 0 ? root.words.dayTitle.arg(root.fmtDuration(root.today.seconds)) : root.words.dayNone
              font.bold: root.today.seconds > 0
              opacity: root.today.seconds > 0 ? 1 : 0.7
              Layout.leftMargin: root.pad
            }
            Item {
              id: timeline
              visible: root.today.spans.length > 0
              readonly property var spans: root.today.spans
              readonly property real from: spans.length ? Math.floor(Math.min.apply(null, spans.map(function(s) { return s.start })) / 3600) * 3600 : 0
              readonly property real to: spans.length
                ? Math.max(root.now, Math.max.apply(null, spans.map(function(s) { return s.end })), from + 3600) : 1
              Layout.fillWidth: true
              Layout.preferredHeight: 32
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              Rectangle {
                width: parent.width; height: 16; radius: 3
                color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.10)
              }
              Repeater {
                model: timeline.spans
                Rectangle {
                  required property var modelData
                  x: timeline.width * (modelData.start - timeline.from) / (timeline.to - timeline.from)
                  width: Math.max(2, timeline.width * (modelData.end - modelData.start) / (timeline.to - timeline.from))
                  height: 16
                  color: root.modeColor(modelData.mode)
                  MouseArea { id: spanMouse; anchors.fill: parent; hoverEnabled: true }
                  ToolTip.visible: spanMouse.containsMouse
                  ToolTip.text: S.t("m_" + modelData.mode) + (modelData.project ? " · " + modelData.project : "")
                    + "\n" + root.clock(modelData.start) + "–" + root.clock(modelData.end)
                    + " (" + root.fmtDuration(modelData.end - modelData.start) + ")"
                }
              }
              Txt { y: 18; text: root.clock(timeline.from); font.pixelSize: root.small; opacity: 0.6 }
              Txt { y: 18; anchors.right: parent.right; text: root.clock(timeline.to); font.pixelSize: root.small; opacity: 0.6 }
            }
            Flow {
              visible: root.today.spans.length > 0
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 10
              Repeater {
                model: Object.keys(root.today.totals || {}).sort(function(a, b) { return root.today.totals[b] - root.today.totals[a] })
                Row {
                  required property var modelData
                  spacing: 4
                  Rectangle { width: 8; height: 8; radius: 2; color: root.modeColor(modelData); anchors.verticalCenter: parent.verticalCenter }
                  Txt { text: S.t("m_" + modelData) + " " + root.fmtDuration(root.today.totals[modelData]); font.pixelSize: root.small; opacity: 0.8 }
                }
              }
            }

            // Today / 7 days / 30 days
            RowLayout {
              Layout.fillWidth: true
              Layout.topMargin: 4
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 6
              uniformCellSizes: true
              Repeater {
                model: [S.t("today"), S.t("days7"), S.t("days30")]
                Button {
                  required property string modelData
                  required property int index
                  text: modelData
                  checkable: true
                  checked: root.period === index
                  onClicked: root.period = index
                  Layout.fillWidth: true
                }
              }
            }

            GridLayout {
              id: stats
              readonly property var pdata: root.usage && root.usage.periods ? root.usage.periods[["today", "week", "month"][root.period]] : null
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              columns: 3
              rowSpacing: 6
              columnSpacing: 12

              Stat { label: S.t("output"); value: stats.pdata ? root.fmtTokens(stats.pdata.out) : "–" }
              Stat { label: S.t("input"); value: stats.pdata ? root.fmtTokens(stats.pdata.in + stats.pdata.cacheW) : "–" }
              Stat { label: S.t("cacheRead"); value: stats.pdata ? root.fmtTokens(stats.pdata.cacheR) : "–" }
              Stat { label: S.t("messages"); value: stats.pdata ? root.fmtNumber(stats.pdata.msgs) : "–" }
              Stat { label: S.t("sessions"); value: stats.pdata ? root.fmtNumber(stats.pdata.sessions) : "–" }
            }

            // Daily chart. Always 14 slots; the days before the first one any
            // transcript kept have no bar: there's no data for them, which isn't
            // the same as no use. Until there are 14, the title says so.
            Item {
              id: chart
              readonly property string since: root.usage && root.usage.dataSince ? root.usage.dataSince : ""
              readonly property var days: root.usage && root.usage.daily ? root.usage.daily.slice(-14) : []
              readonly property int known: since ? days.filter(function(d) { return d.day >= since }).length : days.length
              readonly property real maxOut: Math.max.apply(null, [1].concat(days.map(function(d) { return d.out })))
              Layout.fillWidth: true
              Layout.preferredHeight: chartTitle.implicitHeight + 6 + 72
              Layout.topMargin: 4
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad

              Txt {
                id: chartTitle
                text: !chart.since || chart.known >= 14 ? root.words.perDay
                  : root.words.gathering.arg(chart.known).arg(14)
                font.pixelSize: root.small
                opacity: 0.7
              }

              Row {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 72
                spacing: 2
                Repeater {
                  model: chart.days
                  Item {
                    required property var modelData
                    required property int index
                    width: (chart.width - 2 * (chart.days.length - 1)) / Math.max(1, chart.days.length)
                    height: 72

                    Rectangle {
                      visible: !chart.since || modelData.day >= chart.since
                      anchors.bottom: parent.bottom
                      width: parent.width
                      height: Math.max(2, (parent.height - 12) * modelData.out / chart.maxOut)
                      radius: 2
                      color: index === chart.days.length - 1 ? root.accent : Qt.alpha(root.accent, 0.55)
                      opacity: modelData.out > 0 ? 1 : 0.25
                    }
                    MouseArea { id: barMouse; anchors.fill: parent; hoverEnabled: true }
                    ToolTip.visible: barMouse.containsMouse
                    ToolTip.text: new Date(modelData.day + "T12:00:00").toLocaleDateString(Qt.locale(), "ddd d MMM")
                      + "\n" + S.t("output") + ": " + root.fmtTokens(modelData.out)
                      + "\n" + S.t("messages") + ": " + modelData.msgs
                  }
                }
              }
            }

            Txt {
              text: root.words.projects
              font.pixelSize: root.small
              opacity: 0.7
              Layout.leftMargin: root.pad
              Layout.topMargin: 4
            }
            ShareList { rows: root.usage && root.usage.projects ? root.usage.projects : [] }

            Txt {
              text: root.words.models
              font.pixelSize: root.small
              opacity: 0.7
              Layout.leftMargin: root.pad
              Layout.topMargin: 4
            }
            ShareList { rows: root.usage && root.usage.models ? root.usage.models : [] }

            // ---------- Activity: calendar, streak, achievements ----------
            Section { title: S.t("activity"); visible: !!root.act }

            RowLayout {
              visible: !!root.act
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              Txt {
                text: root.act && root.act.streak > 0 ? S.t("streak").arg(root.act.streak) : S.t("streakNone")
                font.bold: root.act && root.act.streak > 0
                Layout.fillWidth: true
                elide: Text.ElideRight
              }
              Txt {
                visible: !!root.act && root.act.best > 0
                text: root.act ? S.t("bestStreak").arg(root.act.best) : ""
                font.pixelSize: root.small
                opacity: 0.65
              }
            }

            Item {
              id: calendar
              visible: !!root.act
              readonly property var days: root.act ? root.act.calendar || [] : []
              // Rows are weekdays, Monday on top; the first column may start mid-week.
              readonly property int offset: days.length ? (new Date(days[0].day + "T12:00:00").getDay() + 6) % 7 : 0
              readonly property int columns: Math.ceil((offset + days.length) / 7)
              readonly property real maxOut: Math.max.apply(null, [1].concat(days.map(function(d) { return d.out })))
              readonly property int gap: 3
              readonly property int cell: Math.max(6, Math.floor((width - gap * (columns - 1)) / Math.max(1, columns)))
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              Layout.preferredHeight: 7 * cell + 6 * gap

              function level(out) {
                if (!out) return 0
                return Math.min(4, 1 + Math.floor(3 * Math.sqrt(out / maxOut)))
              }

              Repeater {
                model: calendar.days
                Rectangle {
                  required property var modelData
                  required property int index
                  readonly property int pos: index + calendar.offset
                  readonly property int lvl: calendar.level(modelData.out)
                  x: Math.floor(pos / 7) * (calendar.cell + calendar.gap)
                  y: pos % 7 * (calendar.cell + calendar.gap)
                  width: calendar.cell
                  height: calendar.cell
                  radius: 2
                  color: lvl === 0 ? Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.1) : Qt.alpha(root.accent, [0, 0.3, 0.55, 0.8, 1][lvl])
                  border.width: index === calendar.days.length - 1 ? 1 : 0
                  border.color: root.fg
                  MouseArea { id: dayMouse; anchors.fill: parent; hoverEnabled: true }
                  ToolTip.visible: dayMouse.containsMouse
                  ToolTip.text: S.t("dayTip").arg(new Date(modelData.day + "T12:00:00").toLocaleDateString(Qt.locale(), "ddd d MMM"))
                    .arg(root.fmtTokens(modelData.out))
                }
              }
            }

            Flow {
              visible: !!root.act
              Layout.fillWidth: true
              Layout.leftMargin: root.pad
              Layout.rightMargin: root.pad
              spacing: 6
              Repeater {
                model: root.act ? root.act.achievements || [] : []
                Rectangle {
                  id: badge
                  required property var modelData
                  readonly property bool got: modelData.got
                  width: badgeText.implicitWidth + 14
                  height: badgeText.implicitHeight + 8
                  radius: 4
                  color: got ? Qt.alpha(root.accent, 0.22) : "transparent"
                  border.width: got ? 0 : 1
                  border.color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.25)
                  Txt {
                    id: badgeText
                    anchors.centerIn: parent
                    text: S.t("ach_" + badge.modelData.id) + (badge.got ? "" : root.progress(badge.modelData))
                    font.pixelSize: root.small
                    font.bold: badge.got
                    opacity: badge.got ? 1 : 0.6
                  }
                  MouseArea { id: badgeMouse; anchors.fill: parent; hoverEnabled: true }
                  ToolTip.visible: badgeMouse.containsMouse && badge.modelData.id === "nightOwl"
                  ToolTip.text: S.t("ach_nightOwlTip")
                }
              }
            }
          }

          Button {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: 4
            Layout.bottomMargin: root.pad
            text: S.t("openUsage")
            onClicked: Qt.openUrlExternally("https://claude.ai/settings/usage")
          }
        }
      }
    }
  }

  // ---------- Small building blocks ----------
  // Plain text always: session names and projects come from outside.
  component Txt: Text {
    color: root.fg
    font.pixelSize: 13
    textFormat: Text.PlainText
  }

  component Sep: Rectangle {
    Layout.fillWidth: true
    Layout.preferredHeight: 1
    color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.12)
  }

  component Bar: Rectangle {
    property real value: 0   // 0..100
    property color tint: root.accent
    Layout.fillWidth: true
    Layout.preferredHeight: 6
    radius: 3
    color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.12)
    Rectangle {
      width: parent.width * Math.min(100, Math.max(0, parent.value)) / 100
      height: parent.height
      radius: 3
      color: parent.tint
    }
  }

  component Section: ColumnLayout {
    id: section
    property string title
    Layout.fillWidth: true
    Layout.topMargin: 6
    spacing: 4
    Txt {
      text: section.title
      font.bold: true
      opacity: 0.85
      Layout.leftMargin: root.pad
    }
    Sep {}
  }

  // One plan limit as a card: a ring with the percent, its name, when it
  // resets and one line on how it's going (the forecast for the 5-hour
  // window, the pace for the week with a tick where an even pace would be),
  // red when it needs a look.
  component QuotaCard: Rectangle {
    id: card
    property string label
    property real value: -1
    property var lim
    property var forecast: null
    property var pace: null
    readonly property bool ahead: !!pace && value >= 25 && pace.ahead >= 10
    readonly property bool alarm: value >= 80 || ahead || (!!forecast && forecast.beforeReset === true)
    readonly property color ringColor: alarm ? root.bad : root.accent

    // Share the row evenly, whatever the length of their texts.
    Layout.fillWidth: true
    Layout.fillHeight: true
    Layout.preferredWidth: 1
    implicitHeight: cardColumn.implicitHeight + 24
    radius: 8
    color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.04)
    border.width: 1
    border.color: alarm ? Qt.alpha(root.bad, 0.6) : Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.14)

    ColumnLayout {
      id: cardColumn
      anchors.left: parent.left
      anchors.right: parent.right
      anchors.top: parent.top
      anchors.margins: 12
      spacing: 4

      Item {
        Layout.fillWidth: true
        Layout.preferredHeight: 76

        Canvas {
          id: ring
          width: 76
          height: 76
          anchors.horizontalCenter: parent.horizontalCenter
          readonly property real fraction: Math.max(0, Math.min(1, card.value / 100))
          readonly property real tick: card.pace ? Math.max(0, Math.min(1, card.pace.expected / 100)) : -1
          readonly property color track: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.14)
          readonly property color tickColor: card.ahead ? root.bad : root.fg
          onFractionChanged: requestPaint()
          onTickChanged: requestPaint()
          onTrackChanged: requestPaint()
          onTickColorChanged: requestPaint()
          Connections { target: card; function onRingColorChanged() { ring.requestPaint() } }
          onPaint: {
            var ctx = getContext("2d")
            ctx.reset()
            var s = Math.min(width, height), lw = Math.max(5, s * 0.1), r = s / 2 - lw / 2 - 1
            var cx = width / 2, cy = height / 2, top = -Math.PI / 2
            ctx.lineWidth = lw
            ctx.strokeStyle = track
            ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.stroke()
            if (card.value >= 0 && fraction > 0) {
              ctx.strokeStyle = card.ringColor
              ctx.beginPath(); ctx.arc(cx, cy, r, top, top + Math.PI * 2 * Math.max(0.01, fraction)); ctx.stroke()
            }
            if (tick >= 0) {   // where an even pace would be by now
              var a = top + Math.PI * 2 * tick
              ctx.lineWidth = Math.max(2, s * 0.03)
              ctx.strokeStyle = tickColor
              ctx.beginPath()
              ctx.moveTo(cx + Math.cos(a) * (r - lw * 0.9), cy + Math.sin(a) * (r - lw * 0.9))
              ctx.lineTo(cx + Math.cos(a) * (r + lw * 0.9), cy + Math.sin(a) * (r + lw * 0.9))
              ctx.stroke()
            }
          }
          MouseArea { id: tickMouse; anchors.fill: parent; hoverEnabled: !!card.pace }
          ToolTip.visible: tickMouse.containsMouse && !!card.pace
          ToolTip.text: S.t("paceMark")
        }

        Txt {
          anchors.centerIn: ring
          text: root.pctText(card.value)
          font.pixelSize: 17
          font.bold: true
          color: card.alarm ? root.bad : root.fg
        }
      }

      Txt {
        text: card.label
        font.bold: true
        horizontalAlignment: Text.AlignHCenter
        Layout.fillWidth: true
      }
      Txt {
        text: root.resetText(card.lim)
        font.pixelSize: root.small
        opacity: 0.65
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        Layout.fillWidth: true
      }
      Txt {
        visible: text !== ""
        text: card.forecast ? root.forecastShort(card.forecast) : card.pace ? root.paceShort(card.pace) : ""
        color: card.alarm ? root.bad : root.fg
        opacity: card.alarm ? 1 : 0.65
        font.pixelSize: root.small
        font.bold: card.alarm
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        MouseArea { id: lineMouse; anchors.fill: parent; hoverEnabled: true }
        ToolTip.visible: lineMouse.containsMouse
        ToolTip.text: card.forecast ? root.forecastText(card.forecast) : root.paceText(card.pace)
      }
    }
  }

  // The 5-hour window (outside) and the week (inside) as two arcs.
  component DualRing: Canvas {
    id: dual
    property real fivePct: -1
    property real weekPct: -1
    property color outerColor: root.accent
    property color innerColor: root.fg
    property color trackColor: "#333333"
    onFivePctChanged: requestPaint()
    onWeekPctChanged: requestPaint()
    onOuterColorChanged: requestPaint()
    onInnerColorChanged: requestPaint()
    onTrackColorChanged: requestPaint()
    onVisibleChanged: if (visible) requestPaint()
    onPaint: {
      var ctx = getContext("2d")
      ctx.reset()
      var s = Math.min(width, height)
      if (s <= 8) return
      var cx = width / 2, cy = height / 2, start = Math.PI * 0.75, sweep = Math.PI * 1.5
      var oThick = Math.max(4, s * 0.085), iThick = Math.max(3, s * 0.065)
      var oR = s / 2 - oThick / 2 - 2, iR = oR - oThick - 3
      ctx.lineCap = "round"
      ctx.lineWidth = oThick
      ctx.strokeStyle = trackColor
      ctx.beginPath(); ctx.arc(cx, cy, oR, start, start + sweep); ctx.stroke()
      if (fivePct >= 0) {
        ctx.strokeStyle = outerColor
        ctx.beginPath(); ctx.arc(cx, cy, oR, start, start + sweep * Math.max(0.02, Math.min(1, fivePct / 100))); ctx.stroke()
      }
      if (iR > 4) {
        ctx.lineWidth = iThick
        ctx.strokeStyle = trackColor
        ctx.beginPath(); ctx.arc(cx, cy, iR, start, start + sweep); ctx.stroke()
        if (weekPct >= 0) {
          ctx.strokeStyle = innerColor
          ctx.beginPath(); ctx.arc(cx, cy, iR, start, start + sweep * Math.max(0.02, Math.min(1, weekPct / 100))); ctx.stroke()
        }
      }
    }
  }

  component Stat: ColumnLayout {
    id: stat
    property string label
    property string value
    property string hint: ""
    spacing: 0
    Layout.fillWidth: true
    Layout.preferredWidth: 1
    Txt { text: stat.value; font.bold: true; font.pixelSize: 16 }
    Txt { text: stat.label; font.pixelSize: root.small; opacity: 0.65; elide: Text.ElideRight; Layout.fillWidth: true }
    HoverHandler { id: statHover; enabled: stat.hint !== "" }
    ToolTip.visible: statHover.hovered && stat.hint !== ""
    ToolTip.text: stat.hint
  }

  component ShareList: ColumnLayout {
    id: share
    property var rows: []
    readonly property real total: (rows || []).reduce(function(a, r) { return a + r.out }, 0) || 1
    Layout.fillWidth: true
    Layout.leftMargin: root.pad
    Layout.rightMargin: root.pad
    spacing: 6

    Txt {
      visible: !share.rows || share.rows.length === 0
      text: S.t("noData")
      opacity: 0.6
    }
    Repeater {
      model: share.rows
      ColumnLayout {
        required property var modelData
        Layout.fillWidth: true
        spacing: 2
        RowLayout {
          Layout.fillWidth: true
          Txt {
            text: modelData.name.replace(/^claude-/, "")
            elide: Text.ElideRight
            Layout.fillWidth: true
          }
          Txt {
            text: root.fmtTokens(modelData.out)
            opacity: 0.75
            font.pixelSize: root.small
          }
        }
        Bar { value: 100 * modelData.out / share.total; Layout.preferredHeight: 4 }
      }
    }
  }
}
