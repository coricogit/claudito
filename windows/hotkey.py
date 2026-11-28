"""A keyboard shortcut for the whole system (Win+Alt+C by default) that shows
or hides Claudito. Windows only; elsewhere it never fires."""
import ctypes
import os

from PySide6.QtCore import QAbstractNativeEventFilter, QObject, Signal

MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, MOD_NOREPEAT = 0x1, 0x2, 0x4, 0x8, 0x4000
WM_HOTKEY = 0x0312
HOTKEY_ID = 0xC1A0
DEFAULT = (MOD_WIN | MOD_ALT, ord("C"))


class _Filter(QAbstractNativeEventFilter):
    def __init__(self, hotkey):
        super().__init__()
        self.hotkey = hotkey

    def nativeEventFilter(self, kind, message):
        if kind == b"windows_generic_MSG" or kind == "windows_generic_MSG":
            from ctypes import wintypes
            msg = wintypes.MSG.from_address(int(message))
            if msg.message == WM_HOTKEY and msg.wParam == HOTKEY_ID:
                self.hotkey.pressed.emit()
                return True, 0
        return False, 0


class Hotkey(QObject):
    pressed = Signal()

    def __init__(self, app):
        super().__init__()
        self.app = app
        self.on = False
        self._filter = None

    def register(self, keys=DEFAULT):
        """True if Windows gave us the shortcut (another app may hold it)."""
        if os.name != "nt" or self.on:
            return self.on
        if not self._filter:
            self._filter = _Filter(self)
            self.app.installNativeEventFilter(self._filter)
        mods, key = keys
        # No window: WM_HOTKEY goes to this thread's queue, which Qt passes to the filter.
        self.on = bool(ctypes.windll.user32.RegisterHotKey(None, HOTKEY_ID, mods | MOD_NOREPEAT, key))
        return self.on

    def unregister(self):
        if self.on:
            ctypes.windll.user32.UnregisterHotKey(None, HOTKEY_ID)
            self.on = False
