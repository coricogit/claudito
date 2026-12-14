"""Windows of other apps: bringing the one of a Claude Code session to the
front, and whether Windows wants quiet ("Do not disturb", a presentation, a
full-screen game). Windows only; elsewhere nothing happens."""
import os

SW_RESTORE = 9
GA_ROOT = 2
TH32CS_SNAPPROCESS = 0x2
# QUERY_USER_NOTIFICATION_STATE of a presentation (Win+P, PowerPoint).
QUNS_PRESENTATION_MODE = 4
# The shell's "quiet hours" state: 0 is off, anything else is "Do not
# disturb" (Windows 11) or Focus assist (Windows 10). Undocumented but stable
# since Windows 10 1803; if it ever fails, only presentations count.
WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED = 0x0D83063EA3BF1C75
# Processes that own no window of their own on the way up from claude.exe.
SKIP = {"cmd.exe", "powershell.exe", "pwsh.exe", "bash.exe", "sh.exe", "node.exe", "claude.exe",
        "conhost.exe", "openconsole.exe", "wsl.exe", "wslhost.exe"}


def skipped(p, start, names):
    """Whether to look past the windows of process `p` on the way up from the
    Claude Code process `start`. Shells and consoles, yes; but claude.exe is
    also the name of the Claude desktop app, whose window is the one wanted
    for a session of its Code tab: only the session's own claude.exe is passed."""
    name = names.get(p)
    if name == "claude.exe":
        return p == start
    return name in SKIP


def parents(pid, table):
    """pid, its parent, its grandparent... `table` is {pid: (parent, exe name)}."""
    seen = set()
    while pid and pid not in seen and pid in table:
        seen.add(pid)
        yield pid
        pid = table[pid][0]


def pick_window(pid, table, windows_of):
    """The window to bring forward for the process `pid`: the first one found
    going up through its parents. `windows_of(pid)` lists a process's windows."""
    for p in parents(pid, table):
        found = windows_of(p)
        if found:
            return found[0]
    return None


class _Api:
    def __init__(self):
        import ctypes
        from ctypes import wintypes as w

        class PROCESSENTRY32W(ctypes.Structure):
            _fields_ = [("dwSize", w.DWORD), ("cntUsage", w.DWORD), ("th32ProcessID", w.DWORD),
                        ("th32DefaultHeapID", ctypes.c_size_t), ("th32ModuleID", w.DWORD),
                        ("cntThreads", w.DWORD), ("th32ParentProcessID", w.DWORD),
                        ("pcPriClassBase", w.LONG), ("dwFlags", w.DWORD), ("szExeFile", w.WCHAR * 260)]

        self.c, self.w, self.PE = ctypes, w, PROCESSENTRY32W
        self.k = ctypes.WinDLL("kernel32", use_last_error=True)
        self.u = ctypes.WinDLL("user32")
        self.k.CreateToolhelp32Snapshot.restype = w.HANDLE
        self.k.CreateToolhelp32Snapshot.argtypes = (w.DWORD, w.DWORD)
        self.k.Process32FirstW.argtypes = self.k.Process32NextW.argtypes = (w.HANDLE, ctypes.POINTER(PROCESSENTRY32W))
        self.k.CloseHandle.argtypes = (w.HANDLE,)
        self.ENUM = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
        self.u.EnumWindows.argtypes = (self.ENUM, w.LPARAM)
        self.u.GetWindowThreadProcessId.argtypes = (w.HWND, ctypes.POINTER(w.DWORD))
        self.u.GetWindowThreadProcessId.restype = w.DWORD
        self.u.IsWindowVisible.argtypes = self.u.IsIconic.argtypes = (w.HWND,)
        self.u.GetWindowTextLengthW.argtypes = (w.HWND,)
        self.u.GetWindow.argtypes = (w.HWND, ctypes.c_uint)
        self.u.GetWindow.restype = w.HWND
        self.u.ShowWindow.argtypes = (w.HWND, ctypes.c_int)
        self.u.SetForegroundWindow.argtypes = (w.HWND,)
        self.u.BringWindowToTop.argtypes = (w.HWND,)

    def processes(self):
        snap = self.k.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
        if not snap or snap == self.w.HANDLE(-1).value:
            return {}
        out = {}
        try:
            e = self.PE(dwSize=self.c.sizeof(self.PE))
            ok = self.k.Process32FirstW(snap, self.c.byref(e))
            while ok:
                out[e.th32ProcessID] = (e.th32ParentProcessID, e.szExeFile.lower())
                ok = self.k.Process32NextW(snap, self.c.byref(e))
        finally:
            self.k.CloseHandle(snap)
        return out

    def windows(self):
        """{pid: [hwnd, ...]} of the visible, titled top-level windows, front first."""
        out = {}

        def each(hwnd, _):
            if self.u.IsWindowVisible(hwnd) and self.u.GetWindowTextLengthW(hwnd) > 0 \
                    and not self.u.GetWindow(hwnd, 4):   # GW_OWNER: no dialogs or tool windows
                pid = self.w.DWORD()
                self.u.GetWindowThreadProcessId(hwnd, self.c.byref(pid))
                out.setdefault(pid.value, []).append(hwnd)
            return True

        self.u.EnumWindows(self.ENUM(each), 0)
        return out

    def raise_window(self, hwnd):
        if self.u.IsIconic(hwnd):
            self.u.ShowWindow(hwnd, SW_RESTORE)
        self.u.BringWindowToTop(hwnd)
        if self.u.SetForegroundWindow(hwnd):
            return True
        # Windows only lets the app that got the last input change the front
        # window. A tap of Alt counts as input of ours (and does nothing else).
        self.u.keybd_event(0x12, 0, 0, 0)   # VK_MENU down
        self.u.keybd_event(0x12, 0, 2, 0)   # and up
        return bool(self.u.SetForegroundWindow(hwnd))

    def presenting(self):
        state = self.c.c_int(0)
        shell = self.c.WinDLL("shell32")
        return shell.SHQueryUserNotificationState(self.c.byref(state)) == 0 and state.value == QUNS_PRESENTATION_MODE

    def do_not_disturb(self):
        c = self.c
        nt = c.WinDLL("ntdll")
        name = c.c_ulonglong(WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED)
        stamp, value, size = c.c_ulong(0), c.c_uint32(0), c.c_ulong(4)
        status = nt.NtQueryWnfStateData(c.byref(name), None, None, c.byref(stamp), c.byref(value), c.byref(size))
        return status == 0 and size.value >= 4 and value.value != 0


_api = None


def _get_api():
    global _api
    if _api is None and os.name == "nt":
        _api = _Api()
    return _api


def bring_forward(pid):
    """Brings the window of the Claude Code process `pid` (its terminal, its
    editor or the Claude app) to the front. True if it found one."""
    api = _get_api()
    if not api or not pid:
        return False
    table = api.processes()
    wins = api.windows()
    names = {p: name for p, (_, name) in table.items()}
    hwnd = pick_window(pid, table, lambda p: [] if skipped(p, pid, names) else wins.get(p, []))
    if not hwnd:
        # A console of its own (conhost): its window belongs to no ancestor.
        hwnd = pick_window(pid, table, lambda p: wins.get(p, []))
    return bool(hwnd) and api.raise_window(hwnd)


def windows_wants_quiet():
    """True with "Do not disturb" (or Focus assist) on, or during a presentation."""
    api = _get_api()
    if not api:
        return False
    try:
        return api.do_not_disturb() or api.presenting()
    except (OSError, AttributeError):
        return False
