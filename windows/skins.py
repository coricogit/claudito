"""Claudito's body colours: {front, side, top, bottom} for every skin."""

SKINS = {
    "coral": {"front": "#EE7E55", "side": "#C2582F", "top": "#F7A07B", "bottom": "#D96A41"},
    "kanagawa": {"front": "#7E9CD8", "side": "#4E5F94", "top": "#A9BEEA", "bottom": "#6580BC"},
    "mint": {"front": "#5FC39E", "side": "#378A6C", "top": "#92DDC0", "bottom": "#4AA886"},
    "midnight": {"front": "#5D6290", "side": "#393C5E", "top": "#8489B8", "bottom": "#4B4F78"},
}
NAMES = (*SKINS, "accent")   # "accent": the accent colour of Windows


def _rgb(color):
    color = color.lstrip("#")
    return tuple(int(color[i:i + 2], 16) for i in (0, 2, 4))


def _hex(rgb):
    return "#" + "".join(f"{max(0, min(255, round(c))):02X}" for c in rgb)


def mix(color, other, amount):
    """`color` moved `amount` (0..1) of the way to `other`."""
    a, b = _rgb(color), _rgb(other)
    return _hex(x + (y - x) * amount for x, y in zip(a, b))


def from_accent(accent):
    """A body built around one colour, shaded like the coral one."""
    return {"front": _hex(_rgb(accent)), "side": mix(accent, "#000000", 0.28),
            "top": mix(accent, "#FFFFFF", 0.32), "bottom": mix(accent, "#000000", 0.12)}


def colors(name, accent=None):
    if name == "accent" and accent:
        return from_accent(accent)
    return dict(SKINS.get(name) or SKINS["coral"])


def windows_accent():
    """The accent colour of Windows (Settings > Personalization > Colours), or None."""
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\DWM") as k:
            abgr = winreg.QueryValueEx(k, "AccentColor")[0]
    except (OSError, ImportError):
        return None
    return _hex(((abgr >> 0) & 0xFF, (abgr >> 8) & 0xFF, (abgr >> 16) & 0xFF))
