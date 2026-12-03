.pragma library

// Claudito's body colours: {front, side, top, bottom} for every skin.
// "accent" builds one around the accent colour of the Omarchy theme.
var SKINS = {
  coral: { front: "#EE7E55", side: "#C2582F", top: "#F7A07B", bottom: "#D96A41" },
  kanagawa: { front: "#7E9CD8", side: "#4E5F94", top: "#A9BEEA", bottom: "#6580BC" },
  mint: { front: "#5FC39E", side: "#378A6C", top: "#92DDC0", bottom: "#4AA886" },
  midnight: { front: "#5D6290", side: "#393C5E", top: "#8489B8", bottom: "#4B4F78" }
}
var NAMES = ["coral", "kanagawa", "mint", "midnight", "accent"]

function rgb(color) {
  var m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(String(color || ""))
  return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : null
}

function hex(c) {
  return "#" + c.map(function(v) {
    var n = Math.max(0, Math.min(255, Math.round(v)))
    return (n < 16 ? "0" : "") + n.toString(16).toUpperCase()
  }).join("")
}

// `color` moved `amount` (0..1) of the way to `other`.
function mix(color, other, amount) {
  var a = rgb(color), b = rgb(other)
  return hex(a.map(function(x, i) { return x + (b[i] - x) * amount }))
}

// A body built around one colour, shaded like the coral one.
function fromAccent(accent) {
  return { front: hex(rgb(accent)), side: mix(accent, "#000000", 0.28),
           top: mix(accent, "#FFFFFF", 0.32), bottom: mix(accent, "#000000", 0.12) }
}

function colors(name, accent) {
  if (name === "accent" && rgb(accent)) return fromAccent(accent)
  var s = SKINS[name] || SKINS.coral
  return { front: s.front, side: s.side, top: s.top, bottom: s.bottom }
}

// "#RRGGBB" of a QML color.
function hexOf(c) {
  return c ? hex([c.r * 255, c.g * 255, c.b * 255]) : ""
}
