import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.kirigami as Kirigami

import "../code/skins.js" as Skins

// Claudito on the desktop. claudito-watch (a user service) works out what
// Claude Code is doing and writes it to $XDG_RUNTIME_DIR/claudito/view.json;
// ClauditoState reads it.
//
// The Claudito of the session that matters most stands in the middle, with a
// speech bubble over its head (or the classic caption under it). Its
// subagents follow it as little Clauditos on its right and the other awake
// sessions stand on its left. Clicking one of those, or the main one while it
// waits for you or has just finished, brings that session's window to the
// front. A battery over its head shows the plan limit closest to running out.
PlasmoidItem {
  id: root

  Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground | PlasmaCore.Types.ConfigurableBackground
  preferredRepresentation: Plasmoid.formFactor === PlasmaCore.Types.Planar ? fullRepresentation : compactRepresentation
  Plasmoid.icon: "face-smile"

  toolTipMainText: "Claudito"
  toolTipSubText: claude.label + (claude.subLines.length ? "\n" + claude.subLines.join("\n") : "")

  ClauditoState { id: claude }

  readonly property var cfg: Plasmoid.configuration
  readonly property string season: cfg.season === "none" ? "" : cfg.season === "auto" ? claude.season : cfg.season
  readonly property string seasonHat: cfg.wearHat ? season : ""
  readonly property string seasonOutfit: cfg.wearOutfit ? season : ""
  readonly property var skinColors: Skins.colors(cfg.skin, Skins.hexOf(Kirigami.Theme.highlightColor))
  readonly property bool bubbleStyle: cfg.caption !== "classic"

  // ---------- Settings for claudito-watch and the usage widget ----------
  P5Support.DataSource {
    id: runner
    engine: "executable"
    connectedSources: []
    onNewData: function(source, data) { disconnectSource(source) }
  }
  function shq(s) { return "'" + String(s).replace(/'/g, "'\\''") + "'" }
  function run(cmd) { runner.connectSource(cmd + " #" + Date.now()) }

  function saveSettings() {
    var s = { size: cfg.size, skin: cfg.skin, caption: cfg.caption, captionAuto: cfg.captionAuto,
              season: cfg.season, wearHat: cfg.wearHat, wearOutfit: cfg.wearOutfit,
              notifyWaiting: cfg.notifyWaiting, notifyDone: cfg.notifyDone,
              sounds: cfg.sounds, respectQuiet: cfg.respectQuiet }
    run('d="$HOME/.local/state/claudito"; mkdir -p -m 700 "$d" && t="$(mktemp "$d/.plasma.XXXXXX")" && printf "%s\\n" '
        + shq(JSON.stringify(s)) + ' > "$t" && mv -f "$t" "$d/plasma.json"')
  }
  Timer { id: saveLater; interval: 300; onTriggered: root.saveSettings() }
  Connections {
    target: Plasmoid.configuration
    function onValueChanged() { saveLater.restart() }
  }
  Component.onCompleted: saveLater.restart()

  // ---------- Going to a session's window ----------
  function focusSession(pids) {
    if (!pids || !pids.length) return
    run('"$HOME/.local/bin/claudito-focus" ' + pids.map(function(p) { return String(Math.floor(p)) }).join(" "))
  }

  // ---------- Caption: always, or only for a few seconds when something happens ----------
  property bool recent: true
  Connections {
    target: claude
    function onLabelChanged() { root.recent = true; quietCaption.restart() }
  }
  Timer { id: quietCaption; interval: 6000; running: true; onTriggered: root.recent = false }

  // ---------- On the desktop ----------
  fullRepresentation: Item {
    id: stage

    // One pixel of the main Claudito, of the other sessions and of subagents.
    readonly property real scaleFactor: root.cfg.size === "small" ? 0.7 : root.cfg.size === "large" ? 1.4 : 1
    readonly property real p: 3 * scaleFactor
    readonly property real pc: p * 0.75
    readonly property real pm: p * 0.6
    readonly property int buddyWidth: Math.round(60 * p)
    readonly property int buddyHeight: Math.round(50 * p)

    Layout.minimumWidth: Kirigami.Units.gridUnit * 5
    Layout.minimumHeight: Kirigami.Units.gridUnit * 5
    Layout.preferredWidth: scene.implicitWidth
    Layout.preferredHeight: scene.implicitHeight

    // Do not disturb asks for quiet: hide.
    readonly property bool covered: claude.quiet
    readonly property bool captionShown: !root.cfg.captionAuto || root.recent || buddyMouse.containsMouse
      || ["waiting", "done", "oops"].indexOf(claude.mode) >= 0 || claude.limitReached

    // The scene at its natural size, scaled down to fit the widget.
    Item {
      id: scene
      readonly property var others: claude.others
      readonly property var agents: claude.agents
      readonly property int slotW: Math.max(stage.buddyWidth, Math.round(200 * Math.min(1, stage.scaleFactor)))
      readonly property int otherW: Math.round(44 * stage.pc)
      readonly property int miniW: Math.round(32 * stage.pm)
      readonly property int othersW: others.length * otherW + (claude.moreOthers ? 24 : 0)
      readonly property int minisW: agents.length ? Math.min(agents.length, 3) * miniW + (agents.length > 3 ? 24 : 0) : 0
      // Room on both sides, so the main Claudito stays in the middle.
      readonly property int sideW: Math.max(othersW, minisW)
      readonly property int mainX: sideW
      readonly property int mainCenterX: mainX + slotW / 2
      readonly property int topArea: root.bubbleStyle ? bubble.height + 10 : 0
      readonly property int baseY: topArea + stage.buddyHeight
      readonly property int bottomArea: root.bubbleStyle ? (others.length ? 18 : 4) : caption.height + 6

      implicitWidth: 2 * sideW + slotW
      implicitHeight: topArea + stage.buddyHeight + bottomArea
      width: implicitWidth
      height: implicitHeight
      anchors.horizontalCenter: parent.horizontalCenter
      anchors.bottom: parent.bottom
      transformOrigin: Item.Bottom
      scale: Math.min(1, stage.width / Math.max(1, implicitWidth), stage.height / Math.max(1, implicitHeight))
      opacity: stage.covered ? 0 : 1
      visible: opacity > 0
      Behavior on opacity { NumberAnimation { duration: 200 } }

      // ---------- The other sessions, on the left ----------
      Item {
        id: othersRow
        x: scene.sideW - scene.othersW
        y: scene.baseY - Math.round(50 * stage.pc)
        width: scene.othersW
        height: Math.round(50 * stage.pc) + 16

        Repeater {
          model: scene.others
          Item {
            required property var modelData
            required property int index
            // The one closest to the main Claudito first.
            readonly property int slot: scene.others.length - 1 - index
            x: (claude.moreOthers ? 24 : 0) + slot * scene.otherW - Math.round(8 * stage.pc)
            width: Math.round(60 * stage.pc)
            height: parent.height

            Character {
              width: Math.round(60 * stage.pc)
              height: Math.round(50 * stage.pc)
              mode: modelData.mode
              hat: claude.hatOf(modelData.mode, modelData.resume)
              seasonHat: root.seasonHat
              seasonOutfit: root.seasonOutfit
              colors: root.skinColors
            }
            Rectangle {
              anchors.horizontalCenter: parent.horizontalCenter
              y: Math.round(50 * stage.pc) - 2
              width: Math.min(parent.width, tag.implicitWidth + 10)
              height: tag.implicitHeight + 2
              radius: 3
              color: modelData.mode === "waiting" ? Kirigami.Theme.negativeTextColor : Qt.rgba(0, 0, 0, 0.55)
              Text {
                id: tag
                anchors.centerIn: parent
                width: parent.width - 10
                textFormat: Text.PlainText
                text: modelData.project || "?"
                color: "white"
                font.pixelSize: Kirigami.Theme.smallFont.pixelSize
                font.bold: modelData.mode === "waiting"
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
              }
            }
            MouseArea {
              id: otherMouse
              anchors.fill: parent
              hoverEnabled: true
              cursorShape: Qt.PointingHandCursor
              onClicked: root.focusSession(modelData.pids)
            }
          }
        }
        Text {
          visible: claude.moreOthers > 0
          x: 0
          y: parent.height - 16 - height
          textFormat: Text.PlainText
          text: "+" + claude.moreOthers
          color: "white"
          style: Text.Outline
          styleColor: Qt.rgba(0, 0, 0, 0.7)
          font.bold: true
        }
      }

      // ---------- The buddy ----------
      Character {
        id: buddy
        x: scene.mainX + (scene.slotW - width) / 2
        y: scene.topArea
        width: stage.buddyWidth
        height: stage.buddyHeight
        mode: claude.shownMode
        hat: claude.shownMode === "sleep" ? "nightcap" : claude.hat
        seasonHat: root.seasonHat
        seasonOutfit: root.seasonOutfit
        colors: root.skinColors
        limitPercent: claude.limitPct >= 0 && (claude.limitPct >= 80 || buddyMouse.containsMouse) ? claude.limitPct : -1

        MouseArea {
          id: buddyMouse
          anchors.fill: parent
          hoverEnabled: true
          cursorShape: Qt.PointingHandCursor
          onClicked: {
            pokeAnim.restart()
            if (claude.mode === "waiting" || claude.mode === "done") root.focusSession(claude.pids)
          }
        }

        SequentialAnimation {
          id: pokeAnim
          NumberAnimation { target: buddy; property: "scale"; to: 1.1; duration: 120; easing.type: Easing.OutCubic }
          NumberAnimation { target: buddy; property: "scale"; to: 1; duration: 220; easing.type: Easing.OutCubic }
        }
      }

      // ---------- Its subagents, on the right ----------
      Repeater {
        model: scene.agents.slice(0, 3)
        Character {
          required property var modelData
          required property int index
          // The first one right behind the captain, the others further out.
          x: buddy.x + buddy.width - Math.round(12 * stage.p) + index * scene.miniW
          y: scene.baseY - height
          width: Math.round(60 * stage.pm)
          height: Math.round(50 * stage.pm)
          mode: modelData.mode
          hat: claude.hatOf(modelData.mode, "")
          colors: root.skinColors
          opacity: 0
          Component.onCompleted: opacity = 1
          Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
        }
      }
      Text {
        visible: scene.agents.length > 3
        x: scene.mainX + scene.slotW + scene.minisW - 22
        y: scene.baseY - 20
        textFormat: Text.PlainText
        text: "+" + (scene.agents.length - 3)
        color: "white"
        style: Text.Outline
        styleColor: Qt.rgba(0, 0, 0, 0.7)
        font.bold: true
      }

      // ---------- Speech bubble (or wooden sign with the summary) ----------
      Item {
        id: bubble
        visible: root.bubbleStyle && stage.captionShown && claude.label !== ""
        readonly property int b: 3
        readonly property bool sign: claude.summary
        readonly property color fill: sign ? "#4A3424" : "#FFFDF8"
        readonly property color ink: sign ? "#24170E" : "#1A1A1A"
        readonly property color textColor: sign ? "#FFE8C2" : "#1A1A1A"
        width: Math.min(scene.slotW - 8, Math.max(bubbleLabel.implicitWidth, bubbleSub.visible ? bubbleSub.implicitWidth : 0) + 22)
        height: bubbleCol.implicitHeight + 12
        x: scene.mainCenterX - width / 2
        y: 0

        Rectangle { x: bubble.b; width: parent.width - 2 * bubble.b; height: parent.height; color: bubble.ink }
        Rectangle { y: bubble.b; width: parent.width; height: parent.height - 2 * bubble.b; color: bubble.ink }
        Rectangle { x: bubble.b; y: bubble.b; width: parent.width - 2 * bubble.b; height: parent.height - 2 * bubble.b; color: bubble.fill }
        // Stepped tail pointing down at the head.
        Item {
          visible: !bubble.sign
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
          visible: bubble.sign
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
          Text {
            id: bubbleLabel
            width: parent.width
            textFormat: Text.PlainText
            text: claude.label
            color: bubble.textColor
            font.bold: true
            font.pixelSize: Kirigami.Theme.defaultFont.pixelSize
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideMiddle
          }
          Text {
            id: bubbleSub
            visible: text !== ""
            width: parent.width
            textFormat: Text.PlainText
            text: claude.subLines.join("\n")
            color: bubble.sign ? "#FFE8C2" : "#6E655D"
            font.pixelSize: Kirigami.Theme.smallFont.pixelSize
            lineHeight: 1.1
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideMiddle
          }
        }
      }

      // ---------- Classic caption, under the buddy ----------
      Rectangle {
        id: caption
        visible: !root.bubbleStyle && stage.captionShown
        x: scene.mainCenterX - width / 2
        y: scene.baseY + 6
        width: Math.min(scene.slotW, Math.max(captionText.implicitWidth, projectText.visible ? projectText.implicitWidth : 0) + 20)
        height: captionCol.implicitHeight + 8
        radius: height / 2
        color: Qt.rgba(0, 0, 0, 0.45)

        Column {
          id: captionCol
          anchors.centerIn: parent
          width: parent.width - 16
          Text {
            id: captionText
            width: parent.width
            textFormat: Text.PlainText
            text: claude.label
            color: "white"
            font.bold: true
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideMiddle
          }
          Text {
            id: projectText
            visible: text !== ""
            width: parent.width
            textFormat: Text.PlainText
            text: claude.subLines.join(" · ")
            color: "white"
            opacity: 0.7
            font.pixelSize: Kirigami.Theme.smallFont.pixelSize
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideMiddle
          }
        }
      }
    }
  }

  // ---------- In a panel ----------
  compactRepresentation: Character {
    mode: claude.shownMode
    hat: claude.shownMode === "sleep" ? "nightcap" : claude.hat
    seasonHat: root.seasonHat
    seasonOutfit: root.seasonOutfit
    colors: root.skinColors
    MouseArea {
      anchors.fill: parent
      onClicked: {
        if (claude.mode === "waiting" || claude.mode === "done") root.focusSession(claude.pids)
        else root.expanded = !root.expanded
      }
    }
  }
}
