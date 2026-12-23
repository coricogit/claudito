"""Claudito for Windows: the desktop buddy in a transparent window and the
Claude usage panel behind a tray icon.

    pythonw claudito.pyw        (or double-click this file)

The buddy is the same Character.qml as the KDE Plasma widget, kept in
qml/buddy. Claude Code drives it through windows/claudito_hook.py, which
writes %LOCALAPPDATA%\\claudito\\state.json; this app polls that file and
windows/activity.py decides what to show.
"""
import json
import os
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import activity  # noqa: E402
import answers  # noqa: E402
import compat  # noqa: E402
import daylog  # noqa: E402
import focus  # noqa: E402
import fullscreen  # noqa: E402
import gravity  # noqa: E402
import skins  # noqa: E402

compat.setup_env()

from PySide6.QtCore import (QDateTime, QLocale, QLockFile, QObject, QPoint, QSettings,  # noqa: E402
                            Qt, QTimer, QUrl, Property, Signal, Slot)
import chimes  # noqa: E402
import hotkey  # noqa: E402
from PySide6.QtGui import QAction, QActionGroup, QColor, QCursor, QGuiApplication, QIcon, QPainter, QPixmap  # noqa: E402
from PySide6.QtQml import QQmlApplicationEngine  # noqa: E402
from PySide6.QtQuick import QQuickWindow, QSGRendererInterface  # noqa: E402
from PySide6.QtQuickControls2 import QQuickStyle  # noqa: E402
from PySide6.QtWidgets import QApplication, QMenu, QSystemTrayIcon  # noqa: E402

import insights  # noqa: E402
import install  # noqa: E402  (autostart helpers)
import limits  # noqa: E402
import planusage  # noqa: E402
import seasons  # noqa: E402
import tray_sprites  # noqa: E402
import updater  # noqa: E402

QML_DIR = os.path.join(HERE, "qml")
TOAST_MS = 5000   # how long a notification stays up
SIZES = {"small": 2, "medium": 3, "large": 4}   # pixels per Claudito pixel

TEXT = {
    "en": {
        "show": "Show Claudito",
        "usage": "Claude usage…",
        "size": "Size",
        "small": "Small", "medium": "Medium", "large": "Large",
        "onTop": "Always on top",
        "hideFull": "Hide behind full-screen apps",
        "hideGames": "Hide in games (also windowed)",
        "askLimits": "Plan limits from Anthropic (desktop app)",
        "notifyLimit": "Before reaching the limit",
        "toastLimit": "Close to Claude's 5-hour limit",
        "toastLimitPace": "At this pace you'll reach it at {at}, before it resets at {resets}.",
        "toastLimitPct": "{pct} % used. It resets at {resets}.",
        "toastWeek": "The week is going fast",
        "toastWeekText": "{pct} % used, {ahead} points over an even pace. To last until {resets}: about {per_day} % a day.",
        "notify": "Notifications",
        "notifyWaiting": "When Claude needs you",
        "notifyDone": "When a long task ends",
        "season": "Clothes",
        "auto": "Automatic ({season})", "none": "None",
        "spring": "Spring", "summer": "Summer", "autumn": "Autumn", "winter": "Winter",
        "wearHat": "Seasonal hat", "wearOutfit": "Seasonal outfit",
        "wearHolidays": "Dress up for special dates",
        "christmas": "Christmas", "halloween": "Halloween", "muertos": "Day of the Dead",
        "valentine": "Valentine's Day", "patrias": "Mexican Independence Day",
        "toastWaiting": "Claude needs you", "toastWaitingText": "It is waiting for your answer.",
        "toastDone": "Claude has finished", "toastDoneText": "It took {time}.",
        "autostart": "Start with Windows",
        "update": "Update automatically",
        "toastUpdated": "Claudito has been updated", "toastUpdatedText": "You now have version {version}.",
        "caption": "Caption",
        "bubble": "Speech bubble", "classic": "Classic caption",
        "captionAuto": "Only when something happens",
        "skin": "Colour",
        "coral": "Coral", "kanagawa": "Kanagawa", "mint": "Mint", "midnight": "Midnight",
        "accent": "Windows accent colour",
        "gravity": "Gravity (sits on windows)",
        "sounds": "Sounds",
        "hotkey": "Shortcut Win+Alt+C",
        "hotkeyTaken": "Another app is using Win+Alt+C.",
        "respectQuiet": "Keep quiet with Do not disturb",
        "quit": "Quit",
        "tipToday": "Today: {out} tokens written",
        "tipLimits": "Plan: {limits}",
        "tipForecast": "At this pace: 100 % at {at}",
        "already": "Claudito is already running (look in the tray).",
        "answer": "Answer permissions from Claudito",
    },
    "es": {
        "show": "Mostrar a Claudito",
        "usage": "Uso de Claude…",
        "size": "Tamaño",
        "small": "Pequeño", "medium": "Mediano", "large": "Grande",
        "onTop": "Siempre encima",
        "hideFull": "Ocultar con apps a pantalla completa",
        "hideGames": "Ocultar en juegos (también en ventana)",
        "askLimits": "Límites del plan desde Anthropic (app de escritorio)",
        "answer": "Responder permisos desde Claudito",
        "notifyLimit": "Antes de llegar al límite",
        "toastLimit": "Te acercas al límite de 5 horas de Claude",
        "toastLimitPace": "A este ritmo llegarás a las {at}, antes de que se reinicie a las {resets}.",
        "toastLimitPct": "{pct} % usado. Se reinicia a las {resets}.",
        "toastWeek": "La semana va rápida",
        "toastWeekText": "Llevas {pct} %, {ahead} puntos por encima de un ritmo parejo. Para llegar al {resets}: unos {per_day} % por día.",
        "notify": "Avisos",
        "notifyWaiting": "Cuando Claude te necesite",
        "notifyDone": "Al terminar una tarea larga",
        "season": "Ropa",
        "auto": "Automática ({season})", "none": "Ninguna",
        "spring": "Primavera", "summer": "Verano", "autumn": "Otoño", "winter": "Invierno",
        "wearHat": "Gorro de estación", "wearOutfit": "Traje de estación",
        "wearHolidays": "Disfrazarse en fechas especiales",
        "christmas": "Navidad", "halloween": "Halloween", "muertos": "Día de Muertos",
        "valentine": "San Valentín", "patrias": "Fiestas patrias",
        "toastWaiting": "Claude te necesita", "toastWaitingText": "Está esperando tu respuesta.",
        "toastDone": "Claude ha terminado", "toastDoneText": "Ha tardado {time}.",
        "autostart": "Iniciar con Windows",
        "update": "Actualizar automáticamente",
        "toastUpdated": "Claudito se ha actualizado", "toastUpdatedText": "Ya tienes la versión {version}.",
        "caption": "Rótulo",
        "bubble": "Bocadillo", "classic": "Rótulo clásico",
        "captionAuto": "Solo cuando algo cambia",
        "skin": "Color",
        "coral": "Coral", "kanagawa": "Kanagawa", "mint": "Menta", "midnight": "Medianoche",
        "accent": "Color de acento de Windows",
        "gravity": "Gravedad (se sienta en las ventanas)",
        "sounds": "Sonidos",
        "hotkey": "Atajo Win+Alt+C",
        "hotkeyTaken": "Otra aplicación está usando Win+Alt+C.",
        "respectQuiet": "Callarse con «No molestar»",
        "quit": "Salir",
        "tipToday": "Hoy: {out} tokens escritos",
        "tipLimits": "Plan: {limits}",
        "tipForecast": "A este ritmo: 100 % a las {at}",
        "already": "Claudito ya está abierto (búscalo en la bandeja).",
    },
}
LANG = "es" if QLocale.system().name().startswith("es") else "en"


def tr(key):
    return TEXT[LANG].get(key) or TEXT["en"][key]


def duration(seconds):
    m, s = divmod(int(seconds), 60)
    h, m = divmod(m, 60)
    return f"{h} h {m} min" if h else f"{m} min {s} s" if m else f"{s} s"


def reset_time(at):
    """"16:00", or "Tue 12:00" if it is not within a day."""
    fmt = "HH:mm" if at - time.time() < 86400 else "ddd HH:mm"
    return QLocale.system().toString(QDateTime.fromSecsSinceEpoch(int(at)), fmt)


def log_error(what):
    """pythonw has no console: append the traceback to claudito.log instead
    (kept under ~200 KB by starting over when it grows past that)."""
    import traceback
    text = time.strftime("%Y-%m-%d %H:%M:%S ") + "claudito: " + what + "\n" + traceback.format_exc()
    if sys.stderr:
        print(text, file=sys.stderr)
    try:
        path = os.path.join(compat.data_dir(), "claudito.log")
        mode = "w" if os.path.exists(path) and os.path.getsize(path) > 200_000 else "a"
        with open(path, mode, encoding="utf-8") as f:
            f.write(text + "\n")
    except OSError:
        pass


# ---------------------------------------------------------------------------
# Backend shared with QML as `backend`
# ---------------------------------------------------------------------------

class Backend(QObject):
    viewChanged = Signal()
    notify = Signal(str, object, float)   # "waiting" or "done", the session's view, seconds
    usageChanged = Signal()
    settingsChanged = Signal()
    activityChanged = Signal()
    clothesChanged = Signal()
    crowdChanged = Signal()
    limitChanged = Signal()
    skinChanged = Signal()
    chime = Signal(str)            # "waiting" or "done"
    limitWarning = Signal(str, object)   # "limit" or "week", insights' notice
    focusRequested = Signal(str)   # a session id
    dragStarted = Signal()
    _usageReady = Signal(str)

    def __init__(self, settings):
        super().__init__()
        self.settings = settings
        self._view = json.dumps(activity.ASLEEP)
        self._tracker = activity.Tracker()
        self._notifier = activity.Notifier(time.time())
        self._chimes = activity.Chimes(time.time())
        self._views = {}
        self._crowd = json.dumps({"others": [], "more": 0})
        self._limit = "{}"
        self._skin = skins.colors("coral")
        self._usage = ""
        self._usage_data = {}
        self._activity = ""
        self._mode = "sleep"
        self._worker = None
        self._fast = False
        self._poll_failed = False
        self.answering = answers.enabled()
        # The 5-hour history for the forecast, and today's stretches of work.
        self._samples_path = os.path.join(compat.data_dir(), "limits.json")
        self._plan = planusage.PlanUsage(os.path.join(compat.data_dir(), "plan.json"))
        self._day_path = os.path.join(compat.data_dir(), "today.json")
        self._samples = self._read_json(self._samples_path, [])
        self._day = self._read_json(self._day_path, None)
        if isinstance(self._day, dict):
            self._day["open"] = {}   # whatever ran when Claudito closed is over
        self._day_saved = 0.0
        self._day_dirty = False

        self._usageReady.connect(self._set_usage)
        self.refresh_skin()

        self._state_timer = QTimer(self, interval=500, timeout=self._poll_state)
        self._state_timer.start()
        self._poll_state()

        self._clothes = ("", "")
        self._season_timer = QTimer(self, interval=60000, timeout=self._refresh_season)
        self._season_timer.start()
        self._refresh_season()

        self._usage_timer = QTimer(self, interval=30000, timeout=self.refreshUsage)
        self._usage_timer.start()
        QTimer.singleShot(0, self.refreshUsage)

    @staticmethod
    def _read_json(path, default):
        try:
            with open(path, encoding="utf-8") as f:
                return json.load(f)
        except (OSError, ValueError):
            return default

    @staticmethod
    def _write_json(path, data):
        try:
            tmp = path + ".tmp"
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump(data, f)
            os.replace(tmp, path)
        except OSError:
            pass

    def _track_day(self, views, now):
        """Today's timeline: every session's stretch of work, saved now and then."""
        was_open = bool(self._day and self._day.get("open"))
        self._day = insights.track_all(self._day, now, {sid: {"mode": v.get("mode"), "project": v.get("project")}
                                                        for sid, v in views.items()})
        # Something to save while a stretch runs, and once more when the last one stops.
        if self._day.get("open") or was_open:
            self._day_dirty = True
        if self._day_dirty and now - self._day_saved >= 20:
            self._write_json(self._day_path, self._day)
            self._day_saved, self._day_dirty = now, False

    def save_day(self):
        if self._day is not None:
            self._write_json(self._day_path, self._day)

    # ----- what Claude is doing (state.json, written by the hook) -----
    def _poll_state(self):
        try:
            with open(compat.state_file(), encoding="utf-8") as f:
                text = f.read()
        except FileNotFoundError:
            text = ""
        except OSError:   # the hook is replacing it: try again on the next poll
            return
        now = time.time()
        try:
            view, views = self._tracker.update(text, activity.read_registry(), now)
            told = self._notifier.update(views, now) if views is not None else []
            # A permission request to answer from here (see answers.py).
            view = {**view, "ask": answers.current(view, views, now) if views is not None and self.answering else {}}
        except Exception:   # a surprise in those files must not stop the polling
            if not self._poll_failed:
                self._poll_failed = True
                log_error("state failed")
            return
        text = json.dumps(view)
        if text != self._view:
            self._view = text
            self.viewChanged.emit()
        self._publish_view(view)
        if views is not None:
            self._views = views
            try:
                self._track_day(views, now)
            except Exception:
                log_error("day failed")
            others, more = activity.crowd(views, view)
            crowd = json.dumps({"others": others, "more": more})
            if crowd != self._crowd:
                self._crowd = crowd
                self.crowdChanged.emit()
            for kind in self._chimes.update(views, now):
                self.chime.emit(kind)
        self._refresh_limit()
        for kind, v, seconds in told:
            self.notify.emit(kind, v, seconds)

    def _publish_view(self, view=None):
        """%LOCALAPPDATA%\\claudito\\view.json, as claudito-watch writes it on
        Linux: what Claude Code is doing and the 5-hour window last warned
        about, for other apps (Corico RGB's alerts, the mini screen's faces)."""
        if view is None:
            try:
                view = json.loads(self._view)
            except ValueError:
                return
        out = {"mode": view.get("mode") or "sleep", "tool": view.get("tool") or "",
               "project": view.get("project") or "", "ts": view.get("ts") or 0,
               "limitWarn": self.settings.value("limitWarned", 0.0, type=float)}
        text = json.dumps(out)
        if text == getattr(self, "_published", None):
            return
        self._published = text
        self._write_json(os.path.join(compat.data_dir(), "view.json"), out)

    def _get_view(self):
        return self._view

    viewText = Property(str, _get_view, notify=viewChanged)
    crowdText = Property(str, lambda self: self._crowd, notify=crowdChanged)

    def session_pid(self, sid):
        return (self._views.get(sid) or {}).get("pid") or 0

    @Slot(str, bool)
    def reply(self, ask_id, allow):
        """Your answer to the permission request shown."""
        try:
            answers.reply(ask_id, "allow" if allow else "deny")
        except OSError:
            log_error("reply failed")
        self._poll_state()

    @Slot(str)
    def focusSession(self, sid):
        if sid:
            self.focusRequested.emit(sid)

    # ----- the plan limit closest to running out, for the battery over the head -----
    def _refresh_limit(self):
        rows = limits.rows(self._usage_data)
        text = json.dumps(limits.closest(rows))
        if text != self._limit:
            self._limit = text
            self.limitChanged.emit()

    limitText = Property(str, lambda self: self._limit, notify=limitChanged)

    # ----- usage (claudito-usage, run in a thread) -----
    @Slot()
    def refreshUsage(self):
        if self._worker and self._worker.is_alive():
            return
        ask = self.settings.value("askLimits", True, type=bool)
        self._worker = threading.Thread(target=self._compute_usage, args=(ask,), daemon=True)
        self._worker.start()

    def _compute_usage(self, ask=False):
        try:
            mod = compat.load_usage()
            now = time.time()
            live = mod.live()
            problem = None
            if ask:   # the desktop app runs no status line: ask Anthropic for the limits
                try:
                    saved = (live or {}).get("updated")
                    if not (live or {}).get("limits") or not isinstance(saved, (int, float)) \
                            or now - saved > planusage.STALE:
                        fetched, at = self._plan.latest(now)
                        live = planusage.merge(live, fetched, at, now)
                        problem = self._plan.problem()
                except Exception:
                    log_error("plan limits failed")
            out = {"generated": now, "account": mod.account(), "live": live, "limitsProblem": problem}
            out.update(mod.totals(mod.transcripts()))
            try:   # today as the transcripts tell it, also from before Claudito was open
                out["todayFromTranscripts"] = insights.summary(
                    daylog.today(daylog.transcript_paths(mod.PROJECTS), now, mod.project_of), now)
            except Exception:
                log_error("day from transcripts failed")
            self._usageReady.emit(json.dumps(out))
        except Exception:  # keep the last good data
            log_error("usage failed")

    def _set_usage(self, text):
        try:
            data = json.loads(text)
        except ValueError:
            data = {}
        now = time.time()
        try:
            # What Omarchy's panel shows too: the forecast of the 5-hour limit,
            # the week's pace, today's timeline; and the notices before the limit.
            before = list(self._samples) if isinstance(self._samples, list) else []
            data, self._samples = limits.annotate(data, self._samples, now)
            if self._samples != before:
                self._write_json(self._samples_path, self._samples)
            # Today: what Claudito watched live, or what the transcripts tell if
            # that covers more (it was closed for part of the day).
            watched = insights.summary(self._day, now)
            told = data.pop("todayFromTranscripts", None) if isinstance(data, dict) else None
            data["today"] = told if told and told.get("seconds", 0) > watched["seconds"] else watched
            warned_five = self.settings.value("limitWarned", 0.0, type=float)
            warned_week = self.settings.value("weekWarned", 0.0, type=float)
            for kind, notice in limits.warnings(data, self._samples, now, warned_five, warned_week):
                self.settings.setValue("limitWarned" if kind == "limit" else "weekWarned", float(notice["resetsAt"]))
                self.limitWarning.emit(kind, notice)
            self._publish_view()
            text = json.dumps(data)
        except Exception:
            log_error("insights failed")
        self._usage = text
        self._usage_data = data
        self.usageChanged.emit()

    def _get_usage(self):
        return self._usage

    usageText = Property(str, _get_usage, notify=usageChanged)

    def set_fast_refresh(self, fast):
        """Refresh every 5 s while the panel is open, every 30 s otherwise."""
        self._fast = fast
        self._usage_timer.setInterval(5000 if fast else 30000)
        if fast:
            self.refreshUsage()

    def usage_data(self):
        return self._usage_data

    def tokens_today(self):
        today = (self._usage_data.get("periods") or {}).get("today") or {}
        out = today.get("out")
        return out if isinstance(out, (int, float)) else None

    def limit_rows(self):
        return limits.rows(self._usage_data)

    # ----- what the buddy is doing (set from QML, used by the tray) -----
    def _get_activity(self):
        return self._activity

    def _set_activity(self, v):
        if v != self._activity:
            self._activity = v
            self.activityChanged.emit()

    activity = Property(str, _get_activity, _set_activity, notify=activityChanged)

    def _get_mode(self):
        return self._mode

    def _set_mode(self, v):
        if v != self._mode:
            self._mode = v
            self.activityChanged.emit()

    mode = Property(str, _get_mode, _set_mode, notify=activityChanged)

    # ----- settings -----
    def _get_pixel(self):
        return SIZES.get(self.settings.value("size", "medium"), 3)

    pixelSize = Property(int, _get_pixel, notify=settingsChanged)

    def _get_on_top(self):
        return self.settings.value("onTop", True, type=bool)

    onTop = Property(bool, _get_on_top, notify=settingsChanged)
    captionStyle = Property(str, lambda self: self.settings.value("caption", "bubble"), notify=settingsChanged)
    captionAuto = Property(bool, lambda self: self.settings.value("captionAuto", False, type=bool), notify=settingsChanged)

    # ----- body colour -----
    def refresh_skin(self):
        name = self.settings.value("skin", "coral")
        colors = skins.colors(name, skins.windows_accent() if name == "accent" else None)
        if colors != self._skin:
            self._skin = colors
            self.skinChanged.emit()
            self.clothesChanged.emit()   # the tray icon and the panel's face too

    skinColors = Property("QVariantMap", lambda self: self._skin, notify=skinChanged)
    skin = property(lambda self: self._skin)

    # ----- seasonal clothes -----
    def auto_season(self):
        """What it wears on its own today: the special date, if there is one
        and you want it, or else the season."""
        territory = QLocale.territoryToCode(QLocale.system().territory())
        holiday = seasons.current_holiday(territory) if self.settings.value(
            "wearHolidays", True, type=bool) else ""
        return holiday or seasons.current(territory)

    def _refresh_season(self):
        """Dresses Claudito again if the season, the date, or what you chose,
        changed. Every minute: the Windows accent colour may have changed too."""
        self.refresh_skin()
        chosen = self.settings.value("season", "auto")
        name = (chosen if chosen in seasons.SEASONS or chosen in seasons.HOLIDAY_NAMES
                else "" if chosen == "none" else self.auto_season())
        clothes = (name if self.settings.value("wearHat", True, type=bool) else "",
                   name if self.settings.value("wearOutfit", True, type=bool) else "")
        if clothes != self._clothes:
            self._clothes = clothes
            self.clothesChanged.emit()

    def set_clothes(self, key, value):
        self.settings.setValue(key, value)
        self._refresh_season()

    seasonHat = Property(str, lambda self: self._clothes[0], notify=clothesChanged)
    seasonOutfit = Property(str, lambda self: self._clothes[1], notify=clothesChanged)
    # For the face in the usage panel.
    miniClothes = Property(str, lambda self: json.dumps(clothes_pixels(*self._clothes)), notify=clothesChanged)

    # ----- called from QML -----
    menuRequested = Signal()

    @Slot()
    def showMenu(self):
        self.menuRequested.emit()


# ---------------------------------------------------------------------------
# Tray icon: the panel's MiniClaudito, painted with QPainter
# ---------------------------------------------------------------------------

def clothes_pixels(hat, outfit):
    """(x, y, "#rrggbb") of the tiny Claudito's seasonal clothes."""
    out = []
    if outfit:
        for x, y, c in tray_sprites.pixels(tray_sprites.OUTFITS[outfit], tray_sprites.OUTFIT_TOP):
            # The left column is in shade, like the body's.
            out.append((x, y, QColor(c).darker(130).name() if x == 1 else c))
    if hat:
        out.extend(tray_sprites.pixels(tray_sprites.HATS[hat], tray_sprites.HAT_TOP))
    return out


def tray_pixmap(mood, waiting=False, size=32, hat="", outfit="", skin=None):
    """`hat` and `outfit` are seasons, or "" for none; `skin` the body colours."""
    pm = QPixmap(size, size)
    pm.fill(Qt.GlobalColor.transparent)
    qp = QPainter(pm)
    p = size // 16
    ox = (size - 16 * p) // 2
    # A hat needs the three rows above the head: stand on the bottom edge.
    oy = 3 * p if hat else p   # whole pixels: it stays sharp at 16 x 16

    def px(x, y, w, h, c):
        qp.fillRect(ox + x * p, oy + y * p, w * p, h * p, QColor(c))

    skin = skin or skins.SKINS["coral"]
    front, side, top, ink = skin["front"], skin["side"], skin["top"], "#1A1A1A"
    px(1, 2, 1, 9, side)
    px(2, 1, 13, 10, front)
    px(3, 0, 11, 1, top)
    px(2, 1, 1, 1, top)
    for x in (3, 6, 9, 12):
        px(x, 11, 1, 2, side)
    for x, y, c in clothes_pixels(hat, outfit):
        px(x, y, 1, 1, c)
    for i, x in enumerate((4, 10)):
        if mood == "sleep":
            px(x, 5, 3, 1, ink)
        elif mood == "happy":
            px(x + 1, 4, 1, 1, ink); px(x, 5, 1, 1, ink); px(x + 2, 5, 1, 1, ink)
        elif mood == "worried":
            if i == 0:
                px(x, 4, 1, 1, ink); px(x + 1, 5, 1, 1, ink); px(x, 6, 1, 1, ink)
            else:
                px(x + 2, 4, 1, 1, ink); px(x + 1, 5, 1, 1, ink); px(x + 2, 6, 1, 1, ink)
        else:
            px(x + 1, 4, 2, 2, ink)
    if mood == "worried":
        px(14, 1, 1, 1, "#74C0FC"); px(14, 2, 1, 2, "#1C7ED6")
    if mood == "happy":
        px(3, 7, 2, 1, "#F28B82"); px(12, 7, 2, 1, "#F28B82")
    if waiting:   # Claude Code is waiting for you: a little "!" badge
        qp.fillRect(size - 3 * p, 0, 3 * p, 8 * p, QColor("#E67700"))
        qp.fillRect(size - 2 * p, p, p, 4 * p, QColor("#FFF3BF"))
        qp.fillRect(size - 2 * p, 6 * p, p, p, QColor("#FFF3BF"))
    qp.end()
    return pm


# ---------------------------------------------------------------------------
# Updates of an installed copy (windows/updater.py)
# ---------------------------------------------------------------------------

class Updates(QObject):
    """Looks for a new version now and then, and installs it at a quiet moment."""

    FIRST_MS = 60_000             # after starting: the network may not be up yet
    EVERY_MS = 6 * 3600 * 1000
    LOOK_MS = 15_000              # with an update ready, how often to see if it is a quiet moment
    QUIET_LOOKS = 4               # how many in a row it has to be
    _ready = Signal(object)

    def __init__(self, parent, settings, version, quiet, leave):
        """`quiet` says if nobody would miss Claudito now; `leave` closes it."""
        super().__init__(parent)
        self.settings = settings
        self.version = version
        self.quiet = quiet
        self.leave = leave
        self.folder = os.path.join(compat.data_dir(), "update")
        self._worker = None
        self._found = None        # (version, path of its installer, its SHA-256)
        self._looks = 0
        self._ready.connect(self._set_ready)
        self._check_timer = QTimer(self, interval=self.EVERY_MS, timeout=self.check)
        self._look_timer = QTimer(self, interval=self.LOOK_MS, timeout=self._look)
        if self.enabled():
            self._check_timer.start()
            QTimer.singleShot(self.FIRST_MS, self.check)

    def enabled(self):
        return self.settings.value("autoUpdate", True, type=bool)

    def set_enabled(self, on):
        self.settings.setValue("autoUpdate", on)
        if on:
            self._check_timer.start()
            self.check()
        else:
            self._check_timer.stop()
            self._look_timer.stop()
            self._found = None

    def just_updated(self):
        """True the first time a new version runs."""
        before = self.settings.value("version", "")
        self.settings.setValue("version", self.version)
        return bool(before) and before != self.version

    def check(self):
        if not self.enabled() or (self._worker and self._worker.is_alive()):
            return
        tried = self.settings.value("updateTries", "")
        self._worker = threading.Thread(target=self._download, args=(tried,), daemon=True)
        self._worker.start()

    def _download(self, tried):
        try:
            found = updater.download(self.version, self.folder,
                                     skip=lambda v: updater.tries(tried, v) >= updater.MAX_TRIES)
        except updater.Offline:
            return
        except Exception:
            log_error("update failed")
            return
        if found:
            self._ready.emit(found)

    def _set_ready(self, found):
        if self.enabled():
            self._found, self._looks = found, 0
            self._look_timer.start()

    def _look(self):
        self._looks = self._looks + 1 if self.quiet() else 0
        if self._looks >= self.QUIET_LOOKS:
            self._look_timer.stop()
            self._install()

    def _install(self):
        (version, path, digest), self._found = self._found, None
        # Counted before trying: what happens next may well close this app.
        self.settings.setValue("updateTries", updater.count_try(self.settings.value("updateTries", ""), version))
        self.settings.sync()
        try:
            process = updater.run(path, digest, os.path.join(compat.data_dir(), "update.log"))
        except Exception:
            log_error("update failed")
            return
        # The installer closes Claudito anyway, but then its icon would stay in the tray.
        QTimer.singleShot(1000, lambda: self.leave() if process.poll() is None else None)


# ---------------------------------------------------------------------------
# Gravity: Claudito falls when you let go of it (windows/gravity.py)
# ---------------------------------------------------------------------------

class Gravity(QObject):
    """Drops the buddy onto the window below it, or onto the taskbar, and
    keeps it on that window while you move it around."""

    G = 2600            # logical pixels per second squared
    BOUNCE = 0.3
    MIN_BOUNCE = 260    # slower than this it just lands
    FRAME_MS = 16
    FOLLOW_MS = 200

    def __init__(self, parent, buddy, settings):
        super().__init__(parent)
        self.buddy = buddy
        self.settings = settings
        self.api = gravity.api()
        self.seat = None          # (hwnd, its rect) of the window it sits on
        self.dragging = False
        self._y = 0.0
        self._vy = 0.0
        self._target = 0.0
        self._fall_timer = QTimer(self, interval=self.FRAME_MS, timeout=self._step)
        self._follow_timer = QTimer(self, interval=self.FOLLOW_MS, timeout=self._follow)
        self._drag_timer = QTimer(self, interval=50, timeout=self._watch_drag)
        if self.enabled():
            QTimer.singleShot(800, self.drop)

    def enabled(self):
        return bool(self.api) and self.settings.value("gravity", False, type=bool)

    def set_enabled(self, on):
        self.settings.setValue("gravity", on)
        if on:
            self.drop()
        else:
            self._stop()

    def _stop(self):
        self._fall_timer.stop()
        self._follow_timer.stop()
        self.seat = None
        self.buddy.setProperty("falling", False)
        self.buddy.setProperty("sitting", False)

    def drag_started(self):
        if not self.enabled():
            return
        self._stop()
        self.dragging = True
        self._drag_timer.start()

    def _watch_drag(self):
        if self.api.mouse_down():
            return
        self._drag_timer.stop()
        self.dragging = False
        self.drop()

    # ----- geometry, in physical pixels -----
    def _probe(self):
        """(x of the main Claudito, its body's bottom, its feet, the work area,
        the scale) or None."""
        if not self.buddy.isVisible():
            return None
        hwnd = int(self.buddy.winId())
        own = self.api.own_rect(hwnd)
        area = self.api.work_area(hwnd)
        if not area:
            return None
        d = self.buddy.screen().devicePixelRatio()
        x = own[0] + self.buddy.property("mainCenterX") * d
        seat = own[1] + self.buddy.property("seatY") * d
        feet = own[1] + self.buddy.property("feetY") * d
        return x, seat, feet, area, d

    def drop(self):
        """Falls from where it is now."""
        if not self.enabled() or self.dragging:
            return
        probe = self._probe()
        if not probe:
            return
        x, seat, feet, area, d = probe
        edge, hwnd = gravity.landing(self.api.windows(), x, seat, area[3])
        if hwnd and edge > area[1]:
            delta = (edge - seat) / d
            self.seat = (hwnd, None)
        else:
            delta = (area[3] - feet) / d
            self.seat = None
        self.buddy.setProperty("sitting", False)
        self._y = float(self.buddy.y())
        self._target = self._y + delta
        self._vy = 0.0
        if delta <= 1:   # already there, or below the floor: straight there
            self._land()
            return
        self.buddy.setProperty("falling", True)
        self._fall_timer.start()

    def _move_to(self, x, y):
        self.buddy.setPosition(int(round(x)), int(round(y)))

    def _step(self):
        dt = self.FRAME_MS / 1000
        self._vy += self.G * dt
        self._y += self._vy * dt
        if self._y >= self._target:
            self._y = self._target
            if self._vy > self.MIN_BOUNCE:
                self._vy = -self._vy * self.BOUNCE
                self.buddy.setProperty("falling", False)
            else:
                self._land()
                return
        self._move_to(self.buddy.x(), self._y)

    def _land(self):
        self._fall_timer.stop()
        self._move_to(self.buddy.x(), self._target)
        self.buddy.setProperty("falling", False)
        if self.seat:
            probe = self._probe()
            rect = probe and gravity.still_there(self.api.windows(), self.seat[0], probe[0], probe[1])
            self.seat = (self.seat[0], rect) if rect else None
        self.buddy.setProperty("sitting", bool(self.seat))
        self._follow_timer.start()

    def _follow(self):
        """On a window: go with it, or fall when it goes away. On the taskbar:
        fall again if the taskbar moved or the screen changed."""
        if self.dragging or self._fall_timer.isActive():
            return
        probe = self._probe()
        if not probe:
            return
        x, seat, feet, area, d = probe
        if not self.seat:
            if abs(area[3] - feet) > 2 * d:
                self.drop()
            return
        hwnd, old = self.seat
        rect = gravity.still_there(self.api.windows(), hwnd, x, seat)
        if not rect or rect[1] <= area[1]:   # closed, minimized, covered or maximized
            self.seat = None
            self.drop()
            return
        if old and rect != old:
            dx, dy = (rect[0] - old[0]) / d, (rect[1] - old[1]) / d
            self._move_to(self.buddy.x() + dx, self.buddy.y() + dy)
        self.seat = (hwnd, rect)


# ---------------------------------------------------------------------------
# App
# ---------------------------------------------------------------------------

class Claudito(QObject):
    def __init__(self, app):
        super().__init__()
        self.app = app
        # CLAUDITO_PROFILE=test keeps the settings of a test copy apart from yours.
        profile = os.environ.get("CLAUDITO_PROFILE")
        self.settings = QSettings("corico", "Claudito-" + profile if profile else "Claudito")
        self.backend = Backend(self.settings)

        self.engine = QQmlApplicationEngine()
        self.engine.rootContext().setContextProperty("backend", self.backend)
        self.buddy = self._load("Buddy.qml")
        self.panel = self._load("UsagePanel.qml")

        self._panel_hidden_at = 0.0
        self.panel.visibleChanged.connect(self._on_panel_visible)

        # Buddy position: restore, keep on a visible screen, save when moved.
        self._save_pos = QTimer(self, singleShot=True, interval=400, timeout=self._store_position)
        self._place_buddy()
        self.buddy.xChanged.connect(lambda _: self._save_pos.start())
        self.buddy.yChanged.connect(lambda _: self._save_pos.start())
        self.buddy.widthChanged.connect(lambda _: QTimer.singleShot(0, self._keep_on_screen))
        self.gravity = Gravity(self, self.buddy, self.settings)
        self.backend.dragStarted.connect(self.gravity.drag_started)
        self.backend.settingsChanged.connect(lambda: QTimer.singleShot(50, self.gravity.drop))
        self._covered = False   # a full-screen app is on its screen
        self._quiet_now = False  # Windows asks for quiet (Do not disturb, a presentation)
        self._quiet_timer = QTimer(self, interval=2000, timeout=self._check_quiet)
        self._quiet_timer.start()
        self._check_quiet()
        self._fullscreen = fullscreen.Detector()
        self._apply_visible()
        self._full_timer = QTimer(self, interval=1000, timeout=self._check_fullscreen)
        self._full_timer.start()

        version = updater.installed_version()
        self.updates = Updates(self, self.settings, version, self._quiet, self._leave) if version else None
        self._build_tray()
        self.backend.menuRequested.connect(lambda: self.menu.popup(QCursor.pos()))
        self._toast_timer = QTimer(self, singleShot=True, interval=TOAST_MS, timeout=self._hide_toast)
        self._toast_session = ""
        self.tray.messageClicked.connect(lambda: self._focus(self._toast_session))
        self.backend.notify.connect(self._notify)
        self.backend.limitWarning.connect(self._notify_limit)
        app.aboutToQuit.connect(self.backend.save_day)
        self.backend.focusRequested.connect(self._focus)
        self._sounds = chimes.Chimes(compat.data_dir())
        self.backend.chime.connect(self._chime)
        self.hotkey = hotkey.Hotkey(app)
        self.hotkey.pressed.connect(lambda: self.set_buddy_visible(not self._flag("visible")))
        if self.settings.value("hotkey", True, type=bool):
            self.hotkey.register()
        self.backend.usageChanged.connect(self._update_tray)
        self.backend.activityChanged.connect(self._update_tray)
        self.backend.clothesChanged.connect(self._update_tray)
        self._update_tray()
        if self.updates and self.updates.just_updated():
            self._toast(tr("toastUpdated"), tr("toastUpdatedText").format(version=version), self._icon("happy", size=64))

    def _load(self, name):
        self.engine.load(QUrl.fromLocalFile(os.path.join(QML_DIR, name)))
        roots = self.engine.rootObjects()
        if not roots:
            sys.exit(f"claudito: could not load {name}")
        return roots[-1]

    # ----- buddy window -----
    def _place_buddy(self):
        w, h = self.buddy.width(), self.buddy.height()
        if self.settings.contains("x") and self.settings.contains("y"):
            x = self.settings.value("x", 0, type=int)
            y = self.settings.value("y", 0, type=int)
            if QGuiApplication.screenAt(QPoint(x + w // 2, y + h // 2)):
                # Saved as if nobody stood at its left (see _store_position).
                self.buddy.setPosition(x - self.buddy.property("leftW"), y)
                return
        area = QGuiApplication.primaryScreen().availableGeometry()
        self.buddy.setPosition(area.right() - w - 24, area.bottom() - h - 24)

    def _keep_on_screen(self):
        """Others at its left make the window wider: never past the screen's edges."""
        screen = self.buddy.screen()
        if not screen:
            return
        area = screen.availableGeometry()
        x = min(self.buddy.x(), area.right() + 1 - self.buddy.width())
        x = max(x, area.left())
        if x != self.buddy.x():
            self.buddy.setX(x)

    def _store_position(self):
        # Where the window would be without the other sessions at its left.
        self.settings.setValue("x", self.buddy.x() + self.buddy.property("leftW"))
        self.settings.setValue("y", self.buddy.y())

    def _flag(self, key):
        return self.settings.value(key, True, type=bool)

    def _apply_visible(self):
        hidden = self._covered or self._quiet_now
        self.buddy.setVisible(self._flag("visible") and not hidden)

    def set_buddy_visible(self, on):
        self.settings.setValue("visible", on)
        self._apply_visible()
        self.show_action.setChecked(on)

    def _check_fullscreen(self):
        covered = (self._flag("visible")
                   and self._fullscreen.covered(int(self.buddy.winId()), self._flag("hideFull"), self._flag("hideGames")))
        if covered != self._covered:
            self._covered = covered
            self._apply_visible()

    def _check_quiet(self):
        quiet = self.settings.value("respectQuiet", True, type=bool) and focus.windows_wants_quiet()
        if quiet != self._quiet_now:
            self._quiet_now = quiet
            self._apply_visible()

    def _focus(self, sid):
        """Brings the terminal or app of a session to the front."""
        pid = self.backend.session_pid(sid)
        try:
            focus.bring_forward(pid)
        except Exception:
            log_error("focus failed")

    def _chime(self, kind):
        if self.settings.value("sounds", False, type=bool) and not self._quiet_now:
            try:
                self._sounds.play(kind)
            except Exception:
                log_error("sound failed")

    def set_answer(self, on):
        """Buttons to allow or deny in the bubble. Claude Code reads the hook
        only in sessions started after this."""
        try:
            install.set_answer(on)
        except (Exception, SystemExit):   # a settings.json it can't read: left alone
            log_error("answer setting failed")
            on = answers.enabled()
        self.backend.answering = on
        self.backend._poll_state()

    def set_hotkey(self, on):
        self.settings.setValue("hotkey", on)
        if on:
            if not self.hotkey.register():
                self._toast("Claudito", tr("hotkeyTaken"), self._icon("worried", size=64))
        else:
            self.hotkey.unregister()

    def set_hide_full(self, on):
        self.settings.setValue("hideFull", on)
        self._check_fullscreen()

    def set_hide_games(self, on):
        self.settings.setValue("hideGames", on)
        self._check_fullscreen()

    def set_size(self, key):
        self.settings.setValue("size", key)
        self.backend.settingsChanged.emit()

    def _set_setting(self, key, value):
        self.settings.setValue(key, value)
        self.backend.settingsChanged.emit()

    def set_on_top(self, on):
        self.settings.setValue("onTop", on)
        self.backend.settingsChanged.emit()

    # ----- usage panel -----
    def _on_panel_visible(self, visible):
        self.backend.set_fast_refresh(visible)
        if not visible:
            self._panel_hidden_at = time.monotonic()

    def toggle_panel(self):
        if self.panel.isVisible():
            self.panel.hide()
            return
        # Clicking the tray icon closes the panel (it loses focus) right
        # before this runs: don't reopen it.
        if time.monotonic() - self._panel_hidden_at < 0.3:
            return
        self._place_panel()
        self.panel.show()
        self.panel.raise_()
        self.panel.requestActivate()

    def _place_panel(self):
        w, h = self.panel.width(), self.panel.height()
        icon = self.tray.geometry()
        anchor = icon.center() if not icon.isEmpty() else QCursor.pos()
        screen = QGuiApplication.screenAt(anchor) or QGuiApplication.primaryScreen()
        area = screen.availableGeometry()
        margin = 8
        x = min(max(anchor.x() - w // 2, area.left() + margin), area.right() - w - margin)
        # Taskbar at the bottom (the usual) or at the top.
        y = area.bottom() - h - margin if anchor.y() >= area.center().y() else area.top() + margin
        if anchor.x() < area.left() or anchor.x() > area.right():   # taskbar at a side
            x = area.left() + margin if anchor.x() < area.left() else area.right() - w - margin
            y = min(max(anchor.y() - h // 2, area.top() + margin), area.bottom() - h - margin)
        self.panel.setPosition(x, y)

    # ----- tray -----
    def _build_tray(self):
        self.tray = QSystemTrayIcon(self)
        menu = self.menu = QMenu()

        self.show_action = QAction(tr("show"), menu, checkable=True)
        self.show_action.setChecked(self._flag("visible"))
        self.show_action.toggled.connect(self.set_buddy_visible)
        menu.addAction(self.show_action)

        usage = QAction(tr("usage"), menu)
        usage.triggered.connect(lambda: (self._place_panel(), self.panel.show(), self.panel.requestActivate()))
        menu.addAction(usage)
        ask_limits = QAction(tr("askLimits"), menu, checkable=True)
        ask_limits.setChecked(self._flag("askLimits"))
        ask_limits.toggled.connect(lambda on: (self.settings.setValue("askLimits", on), self.backend.refreshUsage()))
        menu.addAction(ask_limits)
        answer = QAction(tr("answer"), menu, checkable=True)
        answer.setChecked(self.backend.answering and install.answer_enabled())
        answer.toggled.connect(self.set_answer)
        menu.addAction(answer)
        menu.addSeparator()

        size_menu = menu.addMenu(tr("size"))
        group = QActionGroup(size_menu)
        current = self.settings.value("size", "medium")
        for key in SIZES:
            a = QAction(tr(key), size_menu, checkable=True)
            a.setChecked(key == current)
            a.triggered.connect(lambda _=False, k=key: self.set_size(k))
            group.addAction(a)
            size_menu.addAction(a)

        skin_menu = menu.addMenu(tr("skin"))
        skin_group = QActionGroup(skin_menu)
        current_skin = self.settings.value("skin", "coral")
        for key in skins.NAMES:
            a = QAction(tr(key), skin_menu, checkable=True)
            a.setChecked(key == current_skin)
            a.triggered.connect(lambda _=False, k=key: (self.settings.setValue("skin", k), self.backend.refresh_skin()))
            skin_group.addAction(a)
            skin_menu.addAction(a)

        caption_menu = menu.addMenu(tr("caption"))
        caption_group = QActionGroup(caption_menu)
        current_caption = self.settings.value("caption", "bubble")
        for key in ("bubble", "classic"):
            a = QAction(tr(key), caption_menu, checkable=True)
            a.setChecked(key == current_caption)
            a.triggered.connect(lambda _=False, k=key: self._set_setting("caption", k))
            caption_group.addAction(a)
            caption_menu.addAction(a)
        caption_menu.addSeparator()
        auto_caption = QAction(tr("captionAuto"), caption_menu, checkable=True)
        auto_caption.setChecked(self.settings.value("captionAuto", False, type=bool))
        auto_caption.toggled.connect(lambda on: self._set_setting("captionAuto", on))
        caption_menu.addAction(auto_caption)

        season_menu = menu.addMenu(tr("season"))
        season_group = QActionGroup(season_menu)
        chosen = self.settings.value("season", "auto")
        for key in ("auto", *seasons.SEASONS, "-", *seasons.HOLIDAY_NAMES, "-", "none"):
            if key == "-":
                season_menu.addSeparator()
                continue
            a = QAction(tr(key), season_menu, checkable=True)
            a.setChecked(key == chosen)
            a.triggered.connect(lambda _=False, k=key: self.backend.set_clothes("season", k))
            season_group.addAction(a)
            season_menu.addAction(a)
            if key == "auto":
                season_menu.aboutToShow.connect(
                    lambda a=a: a.setText(tr("auto").format(season=tr(self.backend.auto_season()).lower())))
        season_menu.addSeparator()
        for key in ("wearHat", "wearOutfit", "wearHolidays"):
            a = QAction(tr(key), season_menu, checkable=True)
            a.setChecked(self._flag(key))
            a.toggled.connect(lambda on, k=key: self.backend.set_clothes(k, on))
            season_menu.addAction(a)

        on_top = QAction(tr("onTop"), menu, checkable=True)
        on_top.setChecked(self.backend.onTop)
        on_top.toggled.connect(self.set_on_top)
        menu.addAction(on_top)

        notify_menu = menu.addMenu(tr("notify"))
        for key in ("notifyWaiting", "notifyDone", "notifyLimit"):
            a = QAction(tr(key), notify_menu, checkable=True)
            a.setChecked(self._flag(key))
            a.toggled.connect(lambda on, k=key: self.settings.setValue(k, on))
            notify_menu.addAction(a)
        notify_menu.addSeparator()
        sounds = QAction(tr("sounds"), notify_menu, checkable=True)
        sounds.setChecked(self.settings.value("sounds", False, type=bool))
        sounds.toggled.connect(lambda on: self.settings.setValue("sounds", on))
        notify_menu.addAction(sounds)

        if compat.IS_WINDOWS:
            hide_full = QAction(tr("hideFull"), menu, checkable=True)
            hide_full.setChecked(self._flag("hideFull"))
            hide_full.toggled.connect(self.set_hide_full)
            menu.addAction(hide_full)

            hide_games = QAction(tr("hideGames"), menu, checkable=True)
            hide_games.setChecked(self._flag("hideGames"))
            hide_games.toggled.connect(self.set_hide_games)
            menu.addAction(hide_games)

            quiet = QAction(tr("respectQuiet"), menu, checkable=True)
            quiet.setChecked(self.settings.value("respectQuiet", True, type=bool))
            quiet.toggled.connect(lambda on: (self.settings.setValue("respectQuiet", on), self._check_quiet()))
            menu.addAction(quiet)

            grav = QAction(tr("gravity"), menu, checkable=True)
            grav.setChecked(self.gravity.enabled())
            grav.toggled.connect(self.gravity.set_enabled)
            menu.addAction(grav)

            keys = QAction(tr("hotkey"), menu, checkable=True)
            keys.setChecked(self.settings.value("hotkey", True, type=bool))
            keys.toggled.connect(self.set_hotkey)
            menu.addAction(keys)

            auto = QAction(tr("autostart"), menu, checkable=True)
            auto.setChecked(install.autostart_enabled())
            auto.toggled.connect(lambda on: install.set_autostart(on))
            menu.addAction(auto)

        if self.updates:
            update = QAction(tr("update"), menu, checkable=True)
            update.setChecked(self.updates.enabled())
            update.toggled.connect(self.updates.set_enabled)
            menu.addAction(update)

        menu.addSeparator()
        quit_action = QAction(tr("quit"), menu)
        quit_action.triggered.connect(self.app.quit)
        menu.addAction(quit_action)

        self.tray.setContextMenu(menu)
        self.tray.activated.connect(self._on_tray)
        self.tray.setIcon(self._icon("sleep"))
        self.tray.show()

    def _on_tray(self, reason):
        if reason == QSystemTrayIcon.ActivationReason.Trigger:
            self.toggle_panel()
        elif reason == QSystemTrayIcon.ActivationReason.MiddleClick:
            self.set_buddy_visible(not self._flag("visible"))

    def _notify(self, kind, view, seconds):
        if not self._flag("notifyWaiting" if kind == "waiting" else "notifyDone") or self._quiet_now:
            return
        self._toast_session = view.get("session", "")
        if kind == "waiting":
            title = tr("toastWaiting")
            # A permission request says which tool; a question, only that it waits.
            what = ": ".join(t for t in (view["tool"], view["detail"]) if t)
            text = what if view["detail"] else tr("toastWaitingText")
        else:
            title, text = tr("toastDone"), tr("toastDoneText").format(time=duration(seconds))
        if view["project"]:
            title += " · " + view["project"]
        mood = "worried" if kind == "waiting" else "happy"
        self._toast(title, text, self._icon(mood, waiting=kind == "waiting", size=64))

    def _notify_limit(self, kind, n):
        if not self._flag("notifyLimit") or self._quiet_now:
            return
        if kind == "limit":
            resets = reset_time(n["resetsAt"])
            text = (tr("toastLimitPace").format(at=reset_time(n["at"]), resets=resets) if n.get("at")
                    else tr("toastLimitPct").format(pct=round(n["pct"]), resets=resets))
            self._toast(tr("toastLimit"), text, self._icon("worried", size=64))
        else:
            when = reset_time(n["resetsAt"])
            self._toast(tr("toastWeek"), tr("toastWeekText").format(
                pct=round(n["pct"]), ahead=round(n["ahead"]), resets=when, per_day=round(n["perDay"])),
                self._icon("worried", size=64))

    def _toast(self, title, text, icon):
        self.tray.showMessage(title, text, icon, TOAST_MS)
        if compat.IS_WINDOWS:
            self._toast_timer.start()   # counts again if one was already up

    def _hide_toast(self):
        # Windows ignores the time asked for. An empty message takes the
        # notification away, also from the notification center.
        self.tray.showMessage("", "", QIcon(), 0)

    # ----- updates -----
    def _quiet(self):
        """Nobody would miss Claudito for a few seconds. Claude Code has to be
        at rest too: its hooks use the files that an update replaces."""
        return (self.backend.mode in ("idle", "sleep") and not self._covered and not self.gravity.dragging
                and not self.panel.isVisible() and not self.menu.isVisible())

    def _leave(self):
        self.tray.hide()
        self.app.quit()

    def _icon(self, mood, **kw):
        return QIcon(tray_pixmap(mood, hat=self.backend.seasonHat, outfit=self.backend.seasonOutfit,
                                 skin=self.backend.skin, **kw))

    def _update_tray(self):
        mode = self.backend.mode
        mood = ("sleep" if mode == "sleep" else "worried" if mode in ("waiting", "oops")
                else "happy" if mode in ("idle", "done", "wake") else "focus")
        rows = self.backend.limit_rows()
        if mood != "sleep" and limits.strained(rows):   # little left of the plan
            mood = "worried"
        self.tray.setIcon(self._icon(mood, waiting=mode == "waiting"))

        lines = ["Claudito: " + self.backend.activity if self.backend.activity else "Claudito"]
        out = self.backend.tokens_today()
        if out is not None:
            text = f"{out / 1000:.1f} k" if out >= 1000 else str(int(out))
            lines.append(tr("tipToday").format(out=text))
        if rows:
            lines.append(tr("tipLimits").format(limits=limits.text(rows, reset_time)))
        # Like the Omarchy bar: when the 5-hour window runs out before it resets.
        forecast = limits.running_out(self.backend.usage_data(), time.time())
        if forecast:
            lines.append(tr("tipForecast").format(at=reset_time(forecast["at"])))
        self.tray.setToolTip(limits.fit(lines))


def main():
    # Pixel art wants whole pixels; the software renderer also keeps the
    # transparent window reliable on every GPU. CLAUDITO_GRAPHICS=d3d11 or
    # opengl switches back to hardware rendering.
    graphics = os.environ.get("CLAUDITO_GRAPHICS", "software" if compat.IS_WINDOWS else "").lower()
    api = {"software": QSGRendererInterface.GraphicsApi.Software,
           "opengl": QSGRendererInterface.GraphicsApi.OpenGL,
           "d3d11": QSGRendererInterface.GraphicsApi.Direct3D11}.get(graphics)
    if api is not None:
        QQuickWindow.setGraphicsApi(api)
    QQuickWindow.setDefaultAlphaBuffer(True)
    QQuickStyle.setStyle("Fusion")

    app = QApplication(sys.argv)
    app.setApplicationName("Claudito")
    app.setOrganizationName("corico")
    app.setQuitOnLastWindowClosed(False)

    os.makedirs(compat.data_dir(), exist_ok=True)
    lock = QLockFile(os.path.join(compat.data_dir(), "app.lock"))
    if not lock.tryLock(100):
        print(tr("already"), file=sys.stderr)
        return 0

    if not QSystemTrayIcon.isSystemTrayAvailable():
        print("claudito: no system tray found", file=sys.stderr)

    claudito = Claudito(app)  # noqa: F841  (keeps everything alive)
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
