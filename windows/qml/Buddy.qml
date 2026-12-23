import QtQuick
import QtQuick.Window

// Character.qml, its strings and hats: the same as in Claudito for KDE Plasma
// (github.com/coricogit/claudito-plasma), kept in qml/buddy.
import "buddy"
import "buddy/strings.js" as S
import "buddy/hats.js" as Hats

// Claudito on the Windows desktop: a frameless, transparent window with the
// buddy of the session that matters most, the other sessions beside it, its
// subagents as little Clauditos and a speech bubble (or the classic caption).
// Drag it anywhere, click to poke it (or to go to the session that needs
// you), right-click for the menu.
Window {
  id: win

  readonly property int p: backend.pixelSize
  readonly property int pc: Math.max(1, p - 1)                // other sessions
  readonly property int pm: Math.max(1, Math.round(p * 0.6))  // subagents
  readonly property bool bubbleStyle: backend.captionStyle !== "classic"

  // ---------- What is shown ----------
  property var view: ({})
  property var others: []
  property int moreOthers: 0
  property var limit: ({})
  property real now: Date.now() / 1000

  property string mode: "sleep"
  property string hat: "nightcap"
  readonly property string tool: view.tool || ""
  readonly property string detail: view.detail || ""
  readonly property string project: view.project || ""
  readonly property var agents: view.agents || []
  readonly property var stats: view.stats || ({})
  // {done, total} of its to-do list, or {}.
  readonly property var tasks: view.tasks || ({})
  // The permission request that can be answered from here {id, tool, text}, or {}.
  // A new one can't be clicked at once: the click may have been for the last one.
  property var ask: ({})
  property string answeredId: ""
  readonly property bool asking: mode === "waiting" && !!ask.id
  readonly property bool askReady: asking && !askSettle.running
  Timer { id: askSettle; interval: 700 }
  function reply(allow) {
    if (!askReady) return
    answeredId = ask.id
    backend.reply(ask.id, allow)
    ask = {}
  }
  // As it comes, or nothing: what you approve is never cut (answers.py checks it too).
  function cleanAsk(a) {
    if (!a || typeof a !== "object" || typeof a.text !== "string" || a.text === "" || a.text.length > 500
        || !/^[0-9a-f]{32}$/.test(String(a.id)) || a.id === answeredId) return {}
    return { id: a.id, tool: String(a.tool || "").slice(0, 40), text: a.text }
  }
  // "Task 4 of 7": the one it is on, while it works or waits.
  readonly property int taskTotal: tasks.total > 1
    && ["sleep", "idle", "done", "wake"].indexOf(mode) < 0 ? Math.min(60, tasks.total) : 0
  readonly property int taskNow: Math.min(taskTotal, (tasks.done || 0) + 1)

  // Set by claudito.pyw while it drops Claudito or Claudito sits on a window.
  property bool falling: false
  property bool sitting: false

  readonly property real limitPct: typeof limit.pct === "number" ? limit.pct : -1
  readonly property bool limitReached: limitPct >= 100 && (limit.resetsAt || 0) > now
  // At the limit Claude Code can't work: Claudito naps until the reset.
  readonly property string shownMode: limitReached && ["idle", "sleep", "done"].indexOf(mode) >= 0 ? "sleep" : mode
  readonly property bool summary: mode === "done" && Object.keys(stats).length > 0

  function labelFor(m, t, d) {
    switch (m) {
    case "wake": return S.t("wake")
    case "thinking": return S.t("thinking")
    case "build": return d ? S.t("build").arg(d) : S.t("buildPlain")
    case "terminal": return d ? S.t("terminal").arg(d) : S.t("terminalPlain")
    case "search": return d ? S.t("search").arg(d) : S.t("searchPlain")
    case "explore": return d ? S.t("explore").arg(d) : S.t("explorePlain")
    case "lead": return d ? S.t("lead").arg(d) : S.t("leadPlain")
    case "plan": return S.t("plan")
    case "create": return d ? S.t("create").arg(d) : S.t("createPlain")
    case "work": return t ? S.t("work").arg(t) : S.t("workPlain")
    case "compact": return S.t("compact")
    case "waiting": return waitingLabel(t, d)
    case "oops": return S.t("oops")
    case "done": return S.t("done")
    case "idle": return S.t("idle")
    default: return S.t("sleep")
    }
  }

  // While it waits for a permission: what it wants to do ("Wants to run"),
  // from the mode of what it goes back to; the plain "Waiting for you!" otherwise.
  function waitingLabel(t, d) {
    if (!d || !t) return S.t("waiting")
    var r = view.resume || ""
    var kinds = { build: "askBuild", terminal: "askTerminal", search: "askSearch", explore: "askExplore",
                  lead: "askLead", create: "askCreate" }
    return kinds[r] ? S.t(kinds[r]) : S.t("askTool").arg(t)
  }
  // The command, file or search it asks for, shown under the label while it waits.
  readonly property string waitingDetail: mode === "waiting" && tool !== "" ? (asking ? ask.text : detail) : ""

  function shortTime(sec) {
    sec = Math.max(0, Math.round(sec))
    var h = Math.floor(sec / 3600), m = Math.floor(sec % 3600 / 60)
    if (h > 0) return h + " h " + m + " min"
    if (m > 0) return m + " min"
    return sec + " s"
  }

  readonly property string label: {
    if (limitReached && shownMode === "sleep") return S.t("limitReached")
    if (summary && view.turn) return S.t("doneIn").arg(shortTime(view.ts - view.turn))
    return labelFor(mode, tool, detail)
  }
  // The lines under the label: the summary of the task, or the project.
  readonly property var subLines: {
    if (limitReached && shownMode === "sleep")
      return [S.t("backAt").arg(new Date(limit.resetsAt * 1000).toLocaleTimeString(Qt.locale(), "HH:mm"))]
    if (summary) {
      var out = []
      if (stats.files > 0 || stats.add > 0 || stats.del > 0)
        out.push(stats.files === 1 ? S.t("summaryFile").arg(stats.add || 0).arg(stats.del || 0)
                 : S.t("summaryLines").arg(stats.add || 0).arg(stats.del || 0).arg(stats.files || 0))
      if (stats.cmds > 0 || stats.errs > 0) out.push(S.t("summaryCmds").arg(stats.cmds || 0).arg(stats.errs || 0))
      return out
    }
    // While it shows what it asks for there's no room for more (the toast says the project).
    if (!project || mode === "sleep" || waitingDetail !== "") return []
    var line = agents.length > 1 ? project + " · " + S.t("agents").arg(agents.length) : project
    return taskTotal > 0 ? [line, S.t("tasks").arg(taskNow).arg(taskTotal)] : [line]
  }

  // Tell the tray icon what Claudito is doing.
  Binding { target: backend; property: "activity"; value: win.label }
  Binding { target: backend; property: "mode"; value: win.shownMode }

  Connections {
    target: backend
    function onViewChanged() { win.readView() }
    function onCrowdChanged() { win.readCrowd() }
    function onLimitChanged() { win.readLimit() }
  }
  Component.onCompleted: { readView(); readCrowd(); readLimit(); lastTopArea = topArea }

  function readView() {
    var v = JSON.parse(backend.viewText)
    var before = view
    view = v
    var nextAsk = cleanAsk(v.ask)
    if (nextAsk.id && nextAsk.id !== ask.id) askSettle.restart()
    if (nextAsk.id !== ask.id) ask = nextAsk
    if (v.mode === mode && v.session === before.session) return
    var was = mode
    mode = v.mode
    if (mode === "waiting") {
      // Keep the hat of what it was doing; coming from rest, the one of what it will do.
      if (["idle", "sleep", "done", "wake", ""].indexOf(was) >= 0 || v.session !== before.session)
        hat = Hats.hatFor(v.resume || "thinking")
    } else if (mode !== "oops") hat = Hats.hatFor(mode)
  }
  function readCrowd() {
    var c = JSON.parse(backend.crowdText)
    others = c.others || []
    moreOthers = c.more || 0
  }
  function readLimit() { limit = JSON.parse(backend.limitText) }

  Timer { interval: 15000; running: win.limitPct >= 100; repeat: true; onTriggered: win.now = Date.now() / 1000 }

  // ---------- Caption: shown always, or only when something happens ----------
  property bool recent: true
  onLabelChanged: { recent = true; quietTimer.restart() }
  Timer { id: quietTimer; interval: 6000; running: true; onTriggered: win.recent = false }
  readonly property bool captionShown: !backend.captionAuto || recent || mouse.containsMouse
    || ["waiting", "done", "oops"].indexOf(mode) >= 0 || limitReached

  // ---------- Layout ----------
  // A permission to answer makes the bubble (or the caption) taller.
  readonly property int topArea: bubbleStyle ? Math.max(72, bubble.visible ? bubble.height + 10 : 0) : 0
  readonly property int bottomArea: bubbleStyle ? (others.length ? 18 : 4)
                                                : Math.max(46, caption.visible ? caption.height + 6 : 0)
  readonly property int slotW: Math.max(60 * p, 240)
  readonly property int otherW: 44 * pc
  readonly property int miniW: 32 * pm
  // At its left, from the edge: the other sessions, then its subagents
  // following it. Everything grows to the left, away from the screen corner.
  readonly property int othersW: others.length * otherW + (moreOthers ? 24 : 0)
  readonly property int minisW: agents.length ? Math.min(agents.length, 3) * miniW + (agents.length > 3 ? 24 : 0) : 0
  readonly property int leftW: othersW + minisW
  readonly property int rightW: 0
  // For claudito.pyw: where the main Claudito stands, in window coordinates.
  readonly property int mainCenterX: leftW + slotW / 2
  readonly property int feetY: topArea + 45 * p
  readonly property int seatY: topArea + 42 * p

  readonly property int winW: leftW + slotW + rightW
  readonly property int winH: topArea + 50 * p + bottomArea
  width: winW
  height: winH
  minimumWidth: winW; maximumWidth: winW
  minimumHeight: winH; maximumHeight: winH
  visible: false   // claudito.pyw restores it
  title: "Claudito"
  color: "transparent"
  flags: Qt.FramelessWindowHint | Qt.Tool | Qt.NoDropShadowWindowHint
         | (backend.onTop ? Qt.WindowStaysOnTopHint : 0)

  // The main Claudito stays where you left it while others come and go at its left.
  property int lastLeftW: 0
  onLeftWChanged: { x -= leftW - lastLeftW; lastLeftW = leftW }
  // ...and its feet stay put while the bubble grows over it.
  property int lastTopArea: 0
  onTopAreaChanged: { y -= topArea - lastTopArea; lastTopArea = topArea }

  // ---------- The other sessions ----------
  Repeater {
    model: win.others
    Item {
      required property var modelData
      required property int index
      x: index * win.otherW - 8 * win.pc
      y: win.topArea + 50 * win.p - 50 * win.pc
      width: 60 * win.pc
      height: 50 * win.pc + 16
      Character {
        width: 60 * win.pc
        height: 50 * win.pc
        visible: win.visible
        mode: modelData.mode
        hat: modelData.mode === "waiting" ? Hats.hatFor(modelData.resume || "thinking")
             : modelData.mode === "oops" ? "" : Hats.hatFor(modelData.mode)
        seasonHat: backend.seasonHat
        seasonOutfit: backend.seasonOutfit
        colors: backend.skinColors
      }
      Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 50 * win.pc - 2
        width: Math.min(parent.width, tag.implicitWidth + 10)
        height: tag.implicitHeight + 2
        radius: 3
        color: modelData.mode === "waiting" ? "#E67700" : Qt.rgba(0, 0, 0, 0.55)
        Text {
          id: tag
          anchors.centerIn: parent
          width: parent.width - 10
          text: modelData.project || "?"
          color: "white"
          font.pixelSize: 10
          font.bold: modelData.mode === "waiting"
          horizontalAlignment: Text.AlignHCenter
          elide: Text.ElideRight
        }
      }
      MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: backend.focusSession(modelData.session)
      }
    }
  }
  Text {
    visible: win.moreOthers > 0
    x: win.others.length * win.otherW
    y: win.topArea + 50 * win.p - 20
    text: "+" + win.moreOthers
    color: "white"
    style: Text.Outline
    styleColor: Qt.rgba(0, 0, 0, 0.6)
    font.bold: true
    font.pixelSize: 13
  }

  // ---------- The buddy ----------
  Character {
    id: buddy
    x: win.leftW + (win.slotW - width) / 2
    y: win.topArea
    width: 60 * win.p
    height: 50 * win.p
    visible: win.visible   // don't animate while hidden
    mode: win.shownMode
    // Asleep it wears the nightcap, unless it's dressed for the season or a
    // special date: then that hat, which is what you leave it with most of the time.
    hat: win.shownMode === "sleep" ? (backend.seasonHat ? "" : "nightcap") : win.hat
    seasonHat: backend.seasonHat
    seasonOutfit: backend.seasonOutfit
    colors: backend.skinColors
    limitPercent: win.limitPct >= 0 && (win.limitPct >= 80 || mouse.containsMouse) ? win.limitPct : -1
    falling: win.falling
    sitting: win.sitting

    SequentialAnimation {
      id: poke
      NumberAnimation { target: buddy; property: "scale"; to: 1.12; duration: 120; easing.type: Easing.OutQuad }
      NumberAnimation { target: buddy; property: "scale"; to: 1; duration: 380; easing.type: Easing.OutElastic }
    }
  }

  // ---------- Its subagents ----------
  Repeater {
    model: win.agents.slice(0, 3)
    Character {
      required property var modelData
      required property int index
      // The first one right behind the captain, the others further back.
      x: buddy.x + 12 * win.p - (index + 1) * win.miniW - 16 * win.pm
      y: win.topArea + 50 * win.p - 50 * win.pm
      width: 60 * win.pm
      height: 50 * win.pm
      visible: win.visible
      mode: modelData.mode
      hat: modelData.mode === "oops" ? "" : Hats.hatFor(modelData.mode)
      colors: backend.skinColors
      opacity: 0
      Component.onCompleted: arrive.start()
      NumberAnimation on opacity { id: arrive; running: false; from: 0; to: 1; duration: 400 }
    }
  }
  Text {
    visible: win.agents.length > 3
    x: win.othersW + 2
    y: win.topArea + 50 * win.p - 20
    text: "+" + (win.agents.length - 3)
    color: "white"
    style: Text.Outline
    styleColor: Qt.rgba(0, 0, 0, 0.6)
    font.bold: true
    font.pixelSize: 13
  }

  // Allow once / Deny, for the permission request shown. The terminal asks
  // too, and whichever is answered first counts.
  component AnswerButtons: Row {
    id: buttons
    property bool dark: false
    spacing: 6
    topPadding: 4
    Repeater {
      model: [{ allow: true, key: "answerAllow" }, { allow: false, key: "answerDeny" }]
      Rectangle {
        required property var modelData
        width: (buttons.width - buttons.spacing) / 2
        height: 22
        radius: buttons.dark ? 4 : 0
        opacity: win.askReady ? 1 : 0.5
        color: modelData.allow ? (hover.containsMouse ? "#3E8E4F" : "#2F7A40")
                               : (hover.containsMouse ? (buttons.dark ? "#5A5A5A" : "#D8D2CA") : (buttons.dark ? "#444" : "#E9E4DC"))
        border.color: buttons.dark ? "transparent" : "#1A1A1A"
        border.width: buttons.dark ? 0 : 2
        Text {
          anchors.centerIn: parent
          text: S.t(modelData.key)
          color: modelData.allow || buttons.dark ? "white" : "#1A1A1A"
          font.bold: true
          font.pixelSize: 11
        }
        MouseArea {
          id: hover
          anchors.fill: parent
          hoverEnabled: true
          cursorShape: Qt.PointingHandCursor
          onClicked: win.reply(modelData.allow)
        }
      }
    }
  }

  // ---------- Speech bubble (or wooden sign with the summary) ----------
  Item {
    id: bubble
    visible: win.bubbleStyle && win.captionShown && win.label !== ""
    readonly property int b: 3
    readonly property color fill: win.summary ? "#4A3424" : "#FFFDF8"
    readonly property color ink: win.summary ? "#24170E" : "#1A1A1A"
    readonly property color text: win.summary ? "#FFE8C2" : "#1A1A1A"
    readonly property bool tail: !win.summary
    z: 2   // over the window's mouse area, for the answer buttons
    width: win.asking ? win.slotW - 8
                      : Math.min(win.slotW - 8, Math.max(bubbleLabel.implicitWidth, bubbleSub.implicitWidth,
                                                         win.waitingDetail !== "" ? askMetrics.advanceWidth + 14 : 0) + 22)
    height: bubbleCol.implicitHeight + 12
    x: win.mainCenterX - width / 2
    y: win.topArea - height - 7

    Rectangle { x: bubble.b; width: parent.width - 2 * bubble.b; height: parent.height; color: bubble.ink }
    Rectangle { y: bubble.b; width: parent.width; height: parent.height - 2 * bubble.b; color: bubble.ink }
    Rectangle { x: bubble.b; y: bubble.b; width: parent.width - 2 * bubble.b; height: parent.height - 2 * bubble.b; color: bubble.fill }
    // Stepped tail pointing down at the head.
    Item {
      visible: bubble.tail
      x: bubble.width / 2 - 6
      y: bubble.height - bubble.b
      Rectangle { x: 3; width: 6; height: bubble.b; color: bubble.fill }
      Rectangle { y: bubble.b; width: 3; height: 3; color: bubble.ink }
      Rectangle { x: 3; y: bubble.b; width: 6; height: 3; color: bubble.fill }
      Rectangle { x: 9; y: bubble.b; width: 3; height: 3; color: bubble.ink }
      Rectangle { x: 3; y: bubble.b + 3; width: 6; height: 3; color: bubble.ink }
    }
    // A frame of lighter wood on the sign.
    Rectangle {
      visible: win.summary
      x: bubble.b + 2; y: bubble.b + 2
      width: parent.width - 2 * bubble.b - 4; height: parent.height - 2 * bubble.b - 4
      color: "transparent"
      border.color: "#7A5233"
      border.width: 1
    }
    Column {
      id: bubbleCol
      anchors.centerIn: parent
      width: parent.width - 20
      spacing: 3
      Text {
        id: bubbleLabel
        width: parent.width
        text: win.label
        color: bubble.text
        font.bold: true
        font.pixelSize: 12
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideMiddle
      }
      // While it waits for a permission: the command or file it asks for.
      TextMetrics { id: askMetrics; font: bubbleAsk.font; text: win.waitingDetail }
      Rectangle {
        id: bubbleAskBox
        visible: win.waitingDetail !== "" && !win.summary
        width: parent.width
        height: visible ? bubbleAsk.implicitHeight + 8 : 0
        color: "#1E1B19"
        Text {
          id: bubbleAsk
          anchors.centerIn: parent
          width: parent.width - 12
          textFormat: Text.PlainText
          text: win.waitingDetail
          color: "#F2D58E"
          font.family: "Consolas"
          font.pixelSize: 11
          // What you'd approve is shown whole, never cut.
          horizontalAlignment: win.asking ? Text.AlignLeft : Text.AlignHCenter
          wrapMode: win.asking ? Text.WrapAnywhere : Text.NoWrap
          elide: win.asking ? Text.ElideNone : Text.ElideMiddle
        }
      }
      AnswerButtons { visible: win.asking && !win.summary; width: parent.width; dark: false }
      Text {
        id: bubbleSub
        visible: text !== ""
        width: parent.width
        text: win.subLines.join("\n")
        color: win.summary ? "#FFE8C2" : "#6E655D"
        font.pixelSize: 11
        lineHeight: 1.1
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideMiddle
      }
    }
  }

  // ---------- Classic caption, under the buddy ----------
  Rectangle {
    id: caption
    visible: !win.bubbleStyle && win.captionShown
    x: win.mainCenterX - width / 2
    y: win.topArea + 50 * win.p + 2
    z: 2
    width: win.asking ? win.slotW
                      : Math.min(win.slotW, Math.max(captionText.implicitWidth, projectText.visible ? projectText.implicitWidth : 0) + 24)
    height: captionCol.implicitHeight + 8
    radius: win.asking ? 8 : Math.min(height / 2, 14)
    color: Qt.rgba(0, 0, 0, 0.55)

    Column {
      id: captionCol
      anchors.centerIn: parent
      width: parent.width - 24

      Text {
        id: captionText
        width: parent.width
        text: win.label
        color: "white"
        font.bold: true
        font.pixelSize: 13
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideMiddle
      }
      Text {
        id: projectText
        visible: text !== ""
        width: parent.width
        text: win.subLines.join(" · ")
        color: "white"
        opacity: 0.75
        font.pixelSize: 11
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideMiddle
      }
      Text {
        visible: win.asking
        width: parent.width
        topPadding: 4
        textFormat: Text.PlainText
        text: win.asking ? win.ask.text : ""
        color: "#F2D58E"
        font.family: "Consolas"
        font.pixelSize: 11
        wrapMode: Text.WrapAnywhere
      }
      AnswerButtons { visible: win.asking; width: parent.width; dark: true }
    }
  }

  // Drag to move (Windows moves the window itself), click to poke or to go
  // to the session waiting for you, right-click for the tray menu.
  MouseArea {
    id: mouse
    x: win.leftW
    width: win.slotW + win.rightW
    height: parent.height
    hoverEnabled: true
    acceptedButtons: Qt.LeftButton | Qt.RightButton
    cursorShape: Qt.PointingHandCursor
    property point pressPos
    property bool moved: false

    onPressed: function(mouse) {
      pressPos = Qt.point(mouse.x, mouse.y)
      moved = false
    }
    onPositionChanged: function(mouse) {
      if (moved || !(mouse.buttons & Qt.LeftButton)) return
      if (Math.abs(mouse.x - pressPos.x) + Math.abs(mouse.y - pressPos.y) > 4) {
        moved = true
        backend.dragStarted()
        win.startSystemMove()
      }
    }
    onClicked: function(mouse) {
      if (mouse.button === Qt.RightButton) { backend.showMenu(); return }
      if (moved) return
      poke.restart()
      if (win.mode === "waiting" || win.mode === "done") backend.focusSession(win.view.session || "")
    }
  }
}
