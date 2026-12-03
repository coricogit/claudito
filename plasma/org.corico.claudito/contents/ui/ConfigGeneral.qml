import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kcmutils as KCM
import org.kde.kirigami as Kirigami

import "../code/strings.js" as S
import "../code/skins.js" as Skins
import "../code/mini.js" as Mini

// Claudito's settings: look, seasonal clothes, notifications and sounds.
// main.qml copies them to ~/.local/state/claudito/plasma.json for
// claudito-watch (notifications, sounds) and the usage widget.
KCM.SimpleKCM {
  id: page

  property string cfg_size
  property string cfg_sizeDefault
  property string cfg_skin
  property string cfg_skinDefault
  property string cfg_caption
  property string cfg_captionDefault
  property bool cfg_captionAuto
  property bool cfg_captionAutoDefault
  property string cfg_season
  property string cfg_seasonDefault
  property bool cfg_wearHat
  property bool cfg_wearHatDefault
  property bool cfg_wearOutfit
  property bool cfg_wearOutfitDefault
  property bool cfg_notifyWaiting
  property bool cfg_notifyWaitingDefault
  property bool cfg_notifyDone
  property bool cfg_notifyDoneDefault
  property bool cfg_sounds
  property bool cfg_soundsDefault
  property bool cfg_respectQuiet
  property bool cfg_respectQuietDefault

  readonly property var sizes: ["small", "medium", "large"]
  readonly property var skins: ["coral", "kanagawa", "mint", "midnight", "accent"]
  readonly property var captions: ["bubble", "classic"]
  readonly property var seasons: ["auto", "spring", "summer", "autumn", "winter", "none"]

  component Hint: QQC2.Label {
    font: Kirigami.Theme.smallFont
    opacity: 0.7
    wrapMode: Text.Wrap
    Layout.maximumWidth: Kirigami.Units.gridUnit * 22
  }

  Kirigami.FormLayout {
    // ---------- Look ----------
    Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: S.t("look") }

    QQC2.ComboBox {
      Kirigami.FormData.label: S.t("buddy.size") + ":"
      model: page.sizes.map(function(k) { return S.t("size." + k) })
      currentIndex: Math.max(0, page.sizes.indexOf(cfg_size))
      onActivated: cfg_size = page.sizes[currentIndex]
    }

    RowLayout {
      Kirigami.FormData.label: S.t("skin") + ":"
      QQC2.ComboBox {
        model: page.skins.map(function(k) { return S.t("skin." + k) })
        currentIndex: Math.max(0, page.skins.indexOf(cfg_skin))
        onActivated: cfg_skin = page.skins[currentIndex]
      }
      MiniClaudito {
        readonly property var c: Skins.colors(cfg_skin, Skins.hexOf(Kirigami.Theme.highlightColor))
        colors: c
        mood: "happy"
        clothes: Mini.clothes(cfg_wearHat && cfg_season !== "none" ? (cfg_season === "auto" ? "" : cfg_season) : "",
                              cfg_wearOutfit && cfg_season !== "none" ? (cfg_season === "auto" ? "" : cfg_season) : "")
        headRoom: cfg_wearHat && ["auto", "none"].indexOf(cfg_season) < 0 ? 3 : 0
        Layout.preferredWidth: 32
        Layout.preferredHeight: gh * 2
      }
    }

    QQC2.ComboBox {
      Kirigami.FormData.label: S.t("caption") + ":"
      model: page.captions.map(function(k) { return S.t("caption." + k) })
      currentIndex: Math.max(0, page.captions.indexOf(cfg_caption))
      onActivated: cfg_caption = page.captions[currentIndex]
    }
    QQC2.CheckBox {
      text: S.t("captionAuto")
      checked: cfg_captionAuto
      onToggled: cfg_captionAuto = checked
    }
    Hint { text: S.t("captionAutoHint") }
    Hint { text: S.t("buddy.click") }

    // ---------- Seasonal clothes ----------
    Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: S.t("season") }

    QQC2.ComboBox {
      Kirigami.FormData.label: S.t("season") + ":"
      model: page.seasons.map(function(k) { return S.t("season." + k) })
      currentIndex: Math.max(0, page.seasons.indexOf(cfg_season))
      onActivated: cfg_season = page.seasons[currentIndex]
    }
    QQC2.CheckBox {
      text: S.t("season.hat")
      checked: cfg_wearHat
      enabled: cfg_season !== "none"
      onToggled: cfg_wearHat = checked
    }
    Hint { text: S.t("season.hatHint") }
    QQC2.CheckBox {
      text: S.t("season.outfit")
      checked: cfg_wearOutfit
      enabled: cfg_season !== "none"
      onToggled: cfg_wearOutfit = checked
    }
    Hint { text: S.t("season.outfitHint") }

    // ---------- Notifications ----------
    Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: S.t("notify") }

    QQC2.CheckBox {
      text: S.t("notify.onWaiting")
      checked: cfg_notifyWaiting
      onToggled: cfg_notifyWaiting = checked
    }
    Hint { text: S.t("notify.onWaitingHint") }
    QQC2.CheckBox {
      text: S.t("notify.onDone")
      checked: cfg_notifyDone
      onToggled: cfg_notifyDone = checked
    }
    Hint { text: S.t("notify.onDoneHint") + " " + S.t("notify.goHint") }
    QQC2.CheckBox {
      text: S.t("sounds")
      checked: cfg_sounds
      onToggled: cfg_sounds = checked
    }
    Hint { text: S.t("soundsHint") }
    QQC2.CheckBox {
      text: S.t("respectQuiet")
      checked: cfg_respectQuiet
      onToggled: cfg_respectQuiet = checked
    }
    Hint { text: S.t("respectQuietHint") }
  }
}
