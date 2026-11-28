"""Where Claudito lands when you let go of it: the top edge of the window
below it, or the taskbar. All coordinates here are physical pixels, as
Windows gives them. Windows only; elsewhere there is only the taskbar."""
import os

from fullscreen import SHELL_CLASSES

TOLERANCE = 3          # an edge this far above the feet still counts as below
MIN_WIDTH = 120        # narrower windows (tooltips, popups) are no place to sit
WS_EX_TOOLWINDOW = 0x00000080
WS_EX_NOACTIVATE = 0x08000000
DWMWA_CLOAKED = 14
DWMWA_EXTENDED_FRAME_BOUNDS = 9


def contains(rect, x, y):
    return rect[0] <= x < rect[2] and rect[1] <= y < rect[3]


def landing(windows, x, feet, floor):
    """(edge y, hwnd) of the first surface under the point (x, feet), or
    (floor, None) for the taskbar. `windows` is [(hwnd, (l, t, r, b))], front
    first; an edge hidden behind a window in front of it doesn't count."""
    best = (floor, None)
    for i, (hwnd, rect) in enumerate(windows):
        top = rect[1]
        if not (rect[0] <= x < rect[2]) or top < feet - TOLERANCE or top >= best[0]:
            continue
        if any(contains(r, x, top + 1) for _, r in windows[:i]):
            continue
        best = (top, hwnd)
    return best


def still_there(windows, hwnd, x, seat):
    """The window Claudito sits on, if it is still under it and nothing covers
    the spot: its rect, or None (then it falls)."""
    for i, (h, rect) in enumerate(windows):
        if h != hwnd:
            continue
        if not (rect[0] <= x < rect[2]):
            return None
        if any(contains(r, x, rect[1] + 1) for _, r in windows[:i]):
            return None
        return rect
    return None


class _Api:
    def __init__(self):
        import ctypes
        from ctypes import wintypes as w

        class MONITORINFO(ctypes.Structure):
            _fields_ = [("cbSize", w.DWORD), ("rcMonitor", w.RECT), ("rcWork", w.RECT), ("dwFlags", w.DWORD)]

        self.c, self.w, self.MONITORINFO = ctypes, w, MONITORINFO
        u = self.u = ctypes.WinDLL("user32")
        try:
            self.dwm = ctypes.WinDLL("dwmapi")
        except OSError:
            self.dwm = None
        self.ENUM = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
        for name, res, args in (
                ("EnumWindows", w.BOOL, (self.ENUM, w.LPARAM)),
                ("GetWindowRect", w.BOOL, (w.HWND, ctypes.POINTER(w.RECT))),
                ("IsWindowVisible", w.BOOL, (w.HWND,)),
                ("IsIconic", w.BOOL, (w.HWND,)),
                ("IsZoomed", w.BOOL, (w.HWND,)),
                ("GetWindowLongW", w.LONG, (w.HWND, ctypes.c_int)),
                ("GetClassNameW", ctypes.c_int, (w.HWND, w.LPWSTR, ctypes.c_int)),
                ("GetWindowTextLengthW", ctypes.c_int, (w.HWND,)),
                ("GetWindowThreadProcessId", w.DWORD, (w.HWND, ctypes.POINTER(w.DWORD))),
                ("MonitorFromWindow", w.HANDLE, (w.HWND, w.DWORD)),
                ("GetMonitorInfoW", w.BOOL, (w.HANDLE, ctypes.POINTER(MONITORINFO))),
                ("GetAsyncKeyState", ctypes.c_short, (ctypes.c_int,))):
            f = getattr(u, name)
            f.restype, f.argtypes = res, args

    def rect(self, hwnd):
        """The visible frame: without the invisible resize borders of Windows 10/11."""
        r = self.w.RECT()
        if self.dwm and self.dwm.DwmGetWindowAttribute(
                self.w.HWND(hwnd), DWMWA_EXTENDED_FRAME_BOUNDS, self.c.byref(r), self.c.sizeof(r)) == 0:
            return (r.left, r.top, r.right, r.bottom)
        self.u.GetWindowRect(hwnd, self.c.byref(r))
        return (r.left, r.top, r.right, r.bottom)

    def _cloaked(self, hwnd):
        if not self.dwm:
            return False
        v = self.w.DWORD(0)
        ok = self.dwm.DwmGetWindowAttribute(self.w.HWND(hwnd), DWMWA_CLOAKED, self.c.byref(v), self.c.sizeof(v)) == 0
        return ok and v.value != 0

    def windows(self):
        """[(hwnd, rect)] of the app windows on screen, front first (ours left out)."""
        out = []
        me = os.getpid()
        buf = self.c.create_unicode_buffer(128)

        def each(hwnd, _):
            if not self.u.IsWindowVisible(hwnd) or self.u.IsIconic(hwnd) or self._cloaked(hwnd):
                return True
            pid = self.w.DWORD()
            self.u.GetWindowThreadProcessId(hwnd, self.c.byref(pid))
            if pid.value == me:
                return True
            ex = self.u.GetWindowLongW(hwnd, -20) & 0xFFFFFFFF   # GWL_EXSTYLE
            if ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) or self.u.GetWindowTextLengthW(hwnd) == 0:
                return True
            self.u.GetClassNameW(hwnd, buf, 128)
            if buf.value in SHELL_CLASSES:
                return True
            rect = self.rect(hwnd)
            if rect[2] - rect[0] >= MIN_WIDTH and rect[3] > rect[1]:
                out.append((hwnd, rect))
            return True

        self.u.EnumWindows(self.ENUM(each), 0)
        return out

    def work_area(self, hwnd):
        """(l, t, r, b) of the screen of `hwnd` without the taskbar."""
        info = self.MONITORINFO(cbSize=self.c.sizeof(self.MONITORINFO))
        if not self.u.GetMonitorInfoW(self.u.MonitorFromWindow(hwnd, 2), self.c.byref(info)):
            return None
        r = info.rcWork
        return (r.left, r.top, r.right, r.bottom)

    def own_rect(self, hwnd):
        r = self.w.RECT()
        self.u.GetWindowRect(hwnd, self.c.byref(r))
        return (r.left, r.top, r.right, r.bottom)

    def mouse_down(self):
        return bool(self.u.GetAsyncKeyState(0x01) & 0x8000)   # VK_LBUTTON


def api():
    return _Api() if os.name == "nt" else None
