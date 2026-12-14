"""Which season it is where you live, and which special date, for
Claudito's clothes. A special date (Christmas, Halloween...) wins over the
season while it lasts."""
import datetime as dt
import os

SEASONS = ("spring", "summer", "autumn", "winter")

# First day of each season in the northern hemisphere (the equinoxes and
# solstices move a day or so between years).
STARTS = (((3, 20), "spring"), ((6, 21), "summer"), ((9, 22), "autumn"), ((12, 21), "winter"))
OPPOSITE = {"spring": "autumn", "summer": "winter", "autumn": "spring", "winter": "summer"}

# Countries with (nearly) all their people south of the equator.
SOUTHERN = set("AO AR AU BI BO BR BW CD CG CL FJ ID KM LS MG MU MW MZ NA NC NZ PE PF PG PY "
               "RE RW SB SC SZ TL TO TZ UY VU WS ZA ZM ZW".split())

# Where the Day of the Dead is kept (with Halloween just before).
DEAD = set("MX GT SV HN NI BO EC PE".split())

# Special dates: (name, first day, last day, countries or None for everywhere).
# A range that goes past New Year wraps around. Earlier ones win on overlaps.
HOLIDAYS = (
    ("valentine", (2, 13), (2, 14), None),
    ("patrias", (9, 13), (9, 16), {"MX"}),
    ("halloween", (10, 24), (10, 31), None),
    ("muertos", (11, 1), (11, 2), DEAD),
    ("christmas", (12, 1), (1, 6), None),   # to the Three Kings, as in Mexico and Spain
)
HOLIDAY_NAMES = tuple(h[0] for h in HOLIDAYS)


def season_on(day, southern=False):
    name = "winter"   # before the first start of the year
    for start, season in STARTS:
        if (day.month, day.day) >= start:
            name = season
    return OPPOSITE[name] if southern else name


def _within(md, first, last):
    if first <= last:
        return first <= md <= last
    return md >= first or md <= last   # wraps past New Year


def holiday_on(day, country=""):
    """The special date `day` falls on in `country`, or ""."""
    md = (day.month, day.day)
    for name, first, last, where in HOLIDAYS:
        if (where is None or country.upper() in where) and _within(md, first, last):
            return name
    return ""


def country(fallback=""):
    """Two-letter code of the country chosen in Windows settings."""
    if os.name == "nt":
        import winreg
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Control Panel\International\Geo") as key:
                return str(winreg.QueryValueEx(key, "Name")[0]).upper()
        except OSError:
            pass
    return fallback.upper()


def current(fallback_country=""):
    return season_on(dt.date.today(), country(fallback_country) in SOUTHERN)


def current_holiday(fallback_country=""):
    return holiday_on(dt.date.today(), country(fallback_country))
