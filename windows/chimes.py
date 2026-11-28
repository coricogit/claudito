"""Little 8-bit sounds, made here as WAV files the first time and played
with winsound (Windows only; elsewhere nothing plays)."""
import io
import math
import os
import struct
import wave

RATE = 22050
VOLUME = 0.22
# (frequency in Hz, or 0 for a pause; length in seconds)
TUNES = {
    "done": [(784, 0.07), (988, 0.07), (1175, 0.07), (1568, 0.16)],     # G5 B5 D6 G6: ta-da
    "waiting": [(1319, 0.09), (0, 0.06), (1319, 0.09), (0, 0.06), (1760, 0.14)],   # E6 E6 A6: hey!
}


def wav_bytes(notes, rate=RATE, volume=VOLUME):
    """A square wave per note, with a short fade so nothing clicks."""
    frames = bytearray()
    for freq, length in notes:
        n = int(rate * length)
        fade = max(1, min(n // 4, int(rate * 0.012)))
        for i in range(n):
            if not freq:
                v = 0.0
            else:
                v = 1.0 if math.sin(2 * math.pi * freq * i / rate) >= 0 else -1.0
                v *= min(1.0, i / fade, (n - i) / fade)
            frames += struct.pack("<h", int(v * volume * 32767))
    out = io.BytesIO()
    with wave.open(out, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(bytes(frames))
    return out.getvalue()


class Chimes:
    def __init__(self, folder):
        self.folder = folder

    def path(self, name):
        path = os.path.join(self.folder, f"sound-{name}.wav")
        data = wav_bytes(TUNES[name])
        try:
            with open(path, "rb") as f:
                if f.read() == data:
                    return path
        except OSError:
            pass
        os.makedirs(self.folder, exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)
        return path

    def play(self, name):
        if os.name != "nt" or name not in TUNES:
            return
        import winsound
        winsound.PlaySound(self.path(name), winsound.SND_FILENAME | winsound.SND_ASYNC | winsound.SND_NODEFAULT)
