import QtQuick
import QtQuick.Window
import QtQuick.Layouts
import QtQuick.Controls

// MiniClaudito and the strings come from the Plasma usage widget.
import "../../plasma/org.corico.claudito.usage/contents/ui"
import "../../plasma/org.corico.claudito.usage/contents/code/strings.js" as S

// Claude usage panel, opened from the tray icon: account, plan limits, token
// history and the projects and models you use most. Same layout as the Plasma
// panel (plasma/org.corico.claudito.usage/contents/ui/main.qml), without KDE
// parts and without the live session. Plan limits come from Claude Code's
// status line, which the terminal runs but the Code tab of the Claude desktop
// app does not, so they only show after a terminal session has reported them.
Window {
  id: root

  width: 380
  height: 600
  visible: false
  title: S.t("title")
  color: "transparent"
  flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint

  // Close like a flyout when you click elsewhere.
  onActiveChanged: if (!active && visible) hide()
  onVisibleChanged: if (visible) { now = Date.now() / 1000; scroll.contentItem.contentY = 0 }

  SystemPalette { id: pal; colorGroup: SystemPalette.Active }

  readonly property color fg: pal.windowText
  readonly property color bg: pal.window
  readonly property color accent: backend.skinColors.front || "#EE7E55"
  readonly property color good: "#2F9E44"
  readonly property color warn: "#E67700"
  readonly property color bad: "#E03131"
  readonly property real small: 11
  readonly property int pad: 14
  readonly property bool es: Qt.locale().name.indexOf("es") === 0

  readonly property string noLimitsText: es
    ? "Los límites del plan y cuándo se reinician llegan desde Claude Code en una terminal (comando claude). Abre una sesión ahí y aparecerán; la pestaña Code de la app de escritorio no los comparte."
    : "Plan limits and reset times come from Claude Code in a terminal (the claude command). Start a session there and they'll show up; the Code tab of the Claude desktop app doesn't share them."

  property var usage: null
  property real now: Date.now() / 1000
  property bool showEmail: false
  property int period: 0   // 0 today, 1 week, 2 month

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

  readonly property var account: usage ? usage.account || {} : {}
  readonly property var live: usage ? usage.live : null
  readonly property var limits: live ? live.limits || {} : {}
  readonly property var five: limits.five_hour || null
  readonly property var week: limits.seven_day || null
  readonly property real fivePct: five && typeof five.percent === "number" ? five.percent : -1
  readonly property real weekPct: week && typeof week.percent === "number" ? week.percent : -1
  readonly property bool liveActive: !!(live && live.updated && now - live.updated < 120)
  // The face follows what Claudito is doing (the buddy window sets backend.mode).
  readonly property string mood: {
    switch (backend.mode) {
    case "sleep": return "sleep"
    case "waiting": case "oops": return "worried"
    case "idle": case "done": case "wake": return "happy"
    default: return "focus"
    }
  }

  // ---------- Formatting (same as the Plasma widget) ----------

  function fmtTokens(n) {
    n = n || 0
    var loc = Qt.locale()
    if (n >= 1e9) return Number(n / 1e9).toLocaleString(loc, "f", 1) + " B"
    if (n >= 1e6) return Number(n / 1e6).toLocaleString(loc, "f", 1) + " M"
    if (n >= 1e3) return Number(n / 1e3).toLocaleString(loc, "f", 1) + " k"
    return Number(n).toLocaleString(loc, "f", 0)
  }

  function pctText(v) { return v < 0 ? "?" : Math.round(v) + " %" }

  function fmtDuration(sec) {
    sec = Math.max(0, Math.round(sec))
    var d = Math.floor(sec / 86400), h = Math.floor(sec % 86400 / 3600), m = Math.floor(sec % 3600 / 60)
    if (d > 0) return d + " d " + h + " h"
    if (h > 0) return h + " h " + m + " min"
    if (m > 0) return m + " min"
    return sec + " s"
  }

  function resetText(lim) {
    if (!lim || !lim.resetsAt) return lim && lim.percent === 0 ? S.t("reset") : ""
    var left = lim.resetsAt - now
    if (left <= 0) return S.t("reset")
    var d = new Date(lim.resetsAt * 1000)
    var when = d.toLocaleString(Qt.locale(), left < 86400 ? "HH:mm" : "ddd d, HH:mm")
    return S.t("resetsIn").arg(fmtDuration(left)) + " (" + when + ")"
  }

  readonly property var act: usage && usage.activity ? usage.activity : null

  // " · 37/100" on an achievement not reached yet.
  function progress(a) {
    if (a.id === "nightOwl") return ""
    if (a.id === "marathon") return " · " + fmtDuration(a.value)
    if (a.id === "million") return " · " + fmtTokens(a.value)
    return " · " + Math.floor(a.value) + "/" + a.goal
  }

  function levelColor(v) { return v >= 80 ? bad : v >= 50 ? warn : good }
  function clock(ts) { return new Date(ts * 1000).toLocaleTimeString(Qt.locale(), "HH:mm") }

  // What Omarchy's panel says under each limit: when the 5-hour pace reaches
  // 100 %, and how the week goes against an even pace to its reset.
  readonly property var forecast: five && five.forecast ? five.forecast : null
  readonly property string forecastText: forecast
    ? (forecast.beforeReset ? S.t("forecastBefore") : S.t("forecastAfter")).arg(clock(forecast.at)) : ""
  readonly property var pace: week && week.pace ? week.pace : null
  readonly property string paceText: {
    if (!pace) return ""
    var a = Math.round(pace.ahead)
    var how = Math.abs(a) < 3 ? S.t("paceEven") : a > 0 ? S.t("paceOver").arg(a) : S.t("paceUnder").arg(-a)
    return S.t("pacePerDay").arg(Math.round(pace.perDay)) + " · " + how
  }

  // Today's stretches of work, as claudito.pyw tracks them (insights.summary).
  readonly property var today: usage && usage.today ? usage.today : ({ spans: [], totals: {}, seconds: 0 })
  readonly property var modeColors: ({ build: "#F08C00", terminal: "#5C7CFA", search: "#20C997", explore: "#15AABF",
                                       lead: "#BE4BDB", plan: "#7950F2", create: "#E64980", work: "#868E96",
                                       thinking: "#ADB5BD" })
  function modeColor(m) { return modeColors[m] || "#868E96" }

  function maskEmail(e) {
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

      // ---------- Header ----------
      RowLayout {
        Layout.fillWidth: true
        Layout.margins: root.pad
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
          spacing: 0
          Txt {
            text: S.t("plan").arg(String(root.account.subscriptionType || root.account.planTier || "").replace(/^./, function(c) { return c.toUpperCase() }))
            font.pixelSize: 16
            font.bold: true
            Layout.fillWidth: true
            elide: Text.ElideRight
          }
          Txt {
            text: root.showEmail ? (root.account.email || "") : root.maskEmail(root.account.email)
            font.pixelSize: root.small
            opacity: 0.75
            Layout.fillWidth: true
            elide: Text.ElideMiddle
            MouseArea {
              id: emailMouse
              anchors.fill: parent
              hoverEnabled: true
              cursorShape: Qt.PointingHandCursor
              onClicked: root.showEmail = !root.showEmail
            }
            ToolTip.visible: emailMouse.containsMouse
            ToolTip.text: S.t("showEmail")
          }
          Txt {
            visible: !!root.account.loginExpiresAt
            text: S.t("loginUntil").arg(new Date(root.account.loginExpiresAt).toLocaleDateString(Qt.locale(), "d MMM yyyy"))
            font.pixelSize: root.small
            opacity: 0.6
            Layout.fillWidth: true
            elide: Text.ElideRight
          }
        }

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

      Sep {}

      // ---------- Body ----------
      ScrollView {
        id: scroll
        Layout.fillWidth: true
        Layout.fillHeight: true
        ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
        contentWidth: availableWidth

        ColumnLayout {
          width: scroll.availableWidth
          spacing: 10

          // ---------- Limits ----------
          Section { title: S.t("limits") }

          Txt {
            visible: !root.five && !root.week
            text: root.noLimitsText
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad
          }

          LimitRow {
            visible: !!root.five; label: S.t("fiveHour"); value: root.fivePct; lim: root.five
            extra: root.forecastText
            extraColor: root.forecast && root.forecast.beforeReset ? root.warn : root.fg
          }
          LimitRow {
            visible: !!root.week; label: S.t("week"); value: root.weekPct; lim: root.week
            mark: root.pace ? root.pace.expected : -1
            extra: root.paceText
            extraColor: root.pace && root.pace.ahead >= 10 ? root.warn : root.fg
          }

          Txt {
            visible: (!!root.five || !!root.week) && !!root.live && !root.liveActive
            text: S.t("staleLimits").arg(root.live ? root.fmtDuration(root.now - root.live.updated) : "")
            font.pixelSize: root.small
            opacity: 0.6
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad
          }

          // ---------- Today with Claude ----------
          Section { title: S.t("todayWork") }

          Txt {
            visible: root.today.spans.length === 0
            text: S.t("todayNone")
            opacity: 0.7
            Layout.leftMargin: root.pad
          }
          Txt {
            visible: root.today.spans.length > 0
            text: S.t("todayTotal").arg(root.fmtDuration(root.today.seconds))
            font.bold: true
            Layout.leftMargin: root.pad
          }
          Item {
            id: timeline
            visible: root.today.spans.length > 0
            readonly property real start: root.today.spans.length ? Math.min.apply(null, root.today.spans.map(function(s) { return s.start })) : 0
            readonly property real end: Math.max(root.now, start + 600)
            Layout.fillWidth: true
            Layout.preferredHeight: 30
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad
            Rectangle {
              width: parent.width; height: 14; radius: 3
              color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.10)
            }
            Repeater {
              model: root.today.spans
              Rectangle {
                required property var modelData
                x: timeline.width * (modelData.start - timeline.start) / (timeline.end - timeline.start)
                width: Math.max(2, timeline.width * (modelData.end - modelData.start) / (timeline.end - timeline.start))
                height: 14
                color: root.modeColor(modelData.mode)
                MouseArea { id: spanMouse; anchors.fill: parent; hoverEnabled: true }
                ToolTip.visible: spanMouse.containsMouse
                ToolTip.text: S.t("todaySpan").arg(root.clock(modelData.start)).arg(root.clock(modelData.end))
                                .arg(S.t("m_" + modelData.mode) + (modelData.project ? " · " + modelData.project : ""))
              }
            }
            Txt { y: 16; text: root.clock(timeline.start); font.pixelSize: root.small; opacity: 0.6 }
            Txt { y: 16; anchors.right: parent.right; text: root.clock(timeline.end); font.pixelSize: root.small; opacity: 0.6 }
          }
          Flow {
            visible: root.today.spans.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad
            spacing: 10
            Repeater {
              model: Object.keys(root.today.totals).sort(function(a, b) { return root.today.totals[b] - root.today.totals[a] })
              Row {
                required property var modelData
                spacing: 4
                Rectangle { width: 8; height: 8; radius: 2; color: root.modeColor(modelData); anchors.verticalCenter: parent.verticalCenter }
                Txt { text: S.t("m_" + modelData) + " " + root.fmtDuration(root.today.totals[modelData]); font.pixelSize: root.small; opacity: 0.8 }
              }
            }
          }

          // ---------- Usage ----------
          Section { title: S.t("usage") }

          TabBar {
            id: tabs
            Layout.fillWidth: true
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad
            currentIndex: root.period
            onCurrentIndexChanged: root.period = currentIndex
            TabButton { text: S.t("today") }
            TabButton { text: S.t("days7") }
            TabButton { text: S.t("days30") }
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
            Stat { label: S.t("messages"); value: stats.pdata ? Number(stats.pdata.msgs).toLocaleString(Qt.locale(), "f", 0) : "–" }
            Stat { label: S.t("sessions"); value: stats.pdata ? String(stats.pdata.sessions) : "–" }
          }

          // Daily chart
          Txt {
            text: S.t("perDay")
            font.pixelSize: root.small
            opacity: 0.7
            Layout.leftMargin: root.pad
            Layout.topMargin: 4
          }
          Item {
            id: chart
            // Always 14 slots; the days before the first one any transcript kept
            // have no bar: there's no data for them, which isn't the same as no use.
            readonly property string since: root.usage && root.usage.dataSince ? root.usage.dataSince : ""
            readonly property var days: root.usage && root.usage.daily ? root.usage.daily.slice(-14) : []
            readonly property real maxOut: Math.max.apply(null, [1].concat(days.map(function(d) { return d.out })))
            Layout.fillWidth: true
            Layout.preferredHeight: 72
            Layout.leftMargin: root.pad
            Layout.rightMargin: root.pad

            Row {
              anchors.fill: parent
              spacing: 2
              Repeater {
                model: chart.days
                Item {
                  required property var modelData
                  required property int index
                  width: (chart.width - 2 * (chart.days.length - 1)) / Math.max(1, chart.days.length)
                  height: chart.height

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
            text: S.t("projects")
            font.pixelSize: root.small
            opacity: 0.7
            Layout.leftMargin: root.pad
            Layout.topMargin: 4
          }
          ShareList { rows: root.usage && root.usage.projects ? root.usage.projects : [] }

          Txt {
            text: S.t("models")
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
  component Txt: Text {
    color: root.fg
    font.pixelSize: 13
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

  component LimitRow: ColumnLayout {
    id: limitRow
    property string label
    property real value: -1
    property var lim
    property real mark: -1          // where an even pace would be, 0..100
    property string extra: ""
    property color extraColor: root.fg
    Layout.fillWidth: true
    Layout.leftMargin: root.pad
    Layout.rightMargin: root.pad
    spacing: 3
    RowLayout {
      Layout.fillWidth: true
      Txt { text: limitRow.label; Layout.fillWidth: true }
      Txt { text: root.pctText(limitRow.value); font.bold: true; color: root.levelColor(limitRow.value) }
    }
    Bar {
      id: limitBar
      value: limitRow.value; tint: root.levelColor(limitRow.value)
      Rectangle {
        visible: limitRow.mark >= 0
        x: limitBar.width * Math.min(100, limitRow.mark) / 100 - 1
        y: -3; width: 2; height: limitBar.height + 6
        color: root.fg
        opacity: 0.7
        MouseArea { id: markMouse; anchors.fill: parent; anchors.margins: -4; hoverEnabled: true }
        ToolTip.visible: markMouse.containsMouse
        ToolTip.text: S.t("paceMark")
      }
    }
    Txt { text: root.resetText(limitRow.lim); font.pixelSize: root.small; opacity: 0.6 }
    Txt {
      visible: limitRow.extra !== ""
      text: limitRow.extra
      color: limitRow.extraColor
      font.pixelSize: root.small
      opacity: 0.85
      wrapMode: Text.Wrap
      Layout.fillWidth: true
    }
  }

  component Stat: ColumnLayout {
    id: stat
    property string label
    property string value
    spacing: 0
    Layout.fillWidth: true
    Txt { text: stat.value; font.bold: true; font.pixelSize: 16 }
    Txt { text: stat.label; font.pixelSize: root.small; opacity: 0.65 }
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
