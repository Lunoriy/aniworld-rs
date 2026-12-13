#!/usr/bin/env python3
"""Record a real TUI session from a pty and write an animated GIF.

The binary runs for real, network included. pyte decodes the pty output into a
character grid and Pillow paints the frames.

    pip install pyte pillow
    python record_tui.py ./target/release/aniworld-rs ./screenshots/tui-demo.gif 8
"""

from __future__ import annotations

import codecs
import fcntl
import os
import pty
import re
import select
import struct
import sys
import termios
import time

import pyte
from PIL import Image, ImageDraw, ImageFont

COLS, ROWS = 140, 42
CW, CH = 9, 19
FONT_SIZE = 15
PAD = 16
CHROME = 32
W = COLS * CW + PAD * 2
H = ROWS * CH + PAD * 2 + CHROME
BG = "#0a0c13"
CHROME_BG = "#151823"

DEFAULT_FG = "#e2e8f0"
NAMED = {
    "black": "#1b1e27",
    "red": "#f87171",
    "green": "#6ae3b9",
    "brown": "#ffb84c",
    "blue": "#7da6ff",
    "magenta": "#c792ea",
    "cyan": "#67e8f9",
    "white": "#e2e8f0",
    "brightblack": "#70788e",
    "brightred": "#fca5a5",
    "brightgreen": "#86efac",
    "brightbrown": "#ffd28a",
    "brightblue": "#a5b4fc",
    "brightmagenta": "#e9b3ff",
    "brightcyan": "#a5f3fc",
    "brightwhite": "#ffffff",
}
ORDER = list(NAMED)


def to_hex(value: str | None, background: bool) -> str:
    default = BG if background else DEFAULT_FG
    if not value or value == "default":
        return default
    if value.startswith("#"):
        return value
    if re.fullmatch(r"[0-9a-fA-F]{6}", value):
        return "#" + value
    if value in NAMED:
        return NAMED[value]
    if value.isdigit():
        index = int(value)
        if index < 16:
            return NAMED.get(ORDER[index], default)
        r = 55 + (index - 16) // 36 % 6 * 40
        g = 55 + (index - 16) // 6 % 6 * 40
        b = 55 + (index - 16) % 6 * 40
        return f"#{r:02x}{g:02x}{b:02x}"
    return default


class Tui:
    def __init__(self, binary: str, env: dict[str, str]):
        self.decoder = codecs.getincrementaldecoder("utf-8")("replace")
        self.screen = pyte.Screen(COLS, ROWS)
        self.stream = pyte.Stream(self.screen)
        self.master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
        self.pid = os.fork()
        if self.pid == 0:
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
            os.dup2(slave, 0)
            os.dup2(slave, 1)
            os.dup2(slave, 2)
            os.close(self.master)
            os.close(slave)
            os.execvpe(binary, [binary, "tui"], {**os.environ, **env})
        os.close(slave)
        self.pump(1.2)

    def pump(self, seconds: float):
        deadline = time.time() + seconds
        while True:
            left = deadline - time.time()
            if left <= 0:
                return
            ready, _, _ = select.select([self.master], [], [], min(left, 0.05))
            if not ready:
                continue
            try:
                chunk = os.read(self.master, 65536)
            except OSError:
                return
            if not chunk:
                return
            self.stream.feed(self.decoder.decode(chunk))

    def text(self) -> str:
        return "\n".join(
            "".join(cell.data for cell in self.screen.buffer[y].values()) for y in range(ROWS)
        )

    def wait_for(self, text: str, timeout: float = 30.0) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            self.pump(0.2)
            if text in self.text():
                return True
        return False

    def send(self, text: str):
        os.write(self.master, text.encode())
        self.pump(0.05)

    @staticmethod
    def style(cell):
        fg = to_hex(cell.fg, False)
        bg = to_hex(cell.bg, True)
        if cell.reverse:
            fg, bg = bg, fg
        return fg, bg, bool(cell.bold)

    def render(self, fonts: dict, title: str) -> Image.Image:
        image = Image.new("RGB", (W, H), BG)
        draw = ImageDraw.Draw(image)
        draw.rectangle([0, 0, W, CHROME], fill=CHROME_BG)
        for index, colour in enumerate(("#f87171", "#ffb84c", "#6ae3b9")):
            draw.ellipse([16 + index * 18, 11, 26 + index * 18, 21], fill=colour)
        draw.text((92, 8), title, font=fonts["title"], fill="#b6bdcd")

        for y in range(ROWS):
            row = self.screen.buffer[y]
            x = 0
            while x < COLS:
                fg, bg, bold = self.style(row[x])
                end = x + 1
                while end < COLS and self.style(row[end]) == (fg, bg, bold):
                    end += 1
                px, py = PAD + x * CW, CHROME + PAD + y * CH
                if bg != BG:
                    draw.rectangle([px, py, PAD + end * CW - 1, py + CH - 1], fill=bg)
                text = "".join(row[i].data for i in range(x, end))
                if text.strip():
                    draw.text((px, py), text, font=fonts["bold" if bold else "regular"], fill=fg)
                x = end

        draw.rectangle([0, 0, W - 1, H - 1], outline="#232838")
        return image

    def close(self):
        try:
            os.write(self.master, b"q")
            self.pump(0.5)
        except OSError:
            pass
        try:
            os.kill(self.pid, 15)
        except ProcessLookupError:
            pass
        os.close(self.master)


def main():
    binary, out = sys.argv[1], sys.argv[2]
    work_seconds = float(sys.argv[3]) if len(sys.argv) > 3 else 8.0
    font = os.environ.get("TUI_FONT", "/tmp/DejaVuSansMono.ttf")
    font_bold = os.environ.get("TUI_FONT_BOLD", "/tmp/DejaVuSansMono-Bold.ttf")
    fonts = {
        "regular": ImageFont.truetype(font, FONT_SIZE),
        "bold": ImageFont.truetype(font_bold, FONT_SIZE),
        "title": ImageFont.truetype(font_bold, 13),
    }

    env = {
        "ANIWORLD_DOWNLOAD_PATH": "/tmp/gifdl",
        "ANIWORLD_BANDWIDTH_LIMIT": "3M",
        "ANIWORLD_JOBS": "1",
        "ANIWORLD_FFMPEG": "ffmpeg",
        "TERM": "xterm-256color",
    }
    tui = Tui(binary, env)
    frames, times = [], []

    def shot():
        frames.append(tui.render(fonts, "aniworld-rs — real tty capture"))
        times.append(time.time())

    def hold(seconds: float, interval: float = 0.12):
        end = time.time() + seconds
        while time.time() < end:
            tui.pump(min(interval, max(0.02, end - time.time())))
            shot()

    shot()
    tui.send("/")
    for char in "frieren":
        tui.send(char)
        shot()
        time.sleep(0.03)
    tui.send("\r")
    if not tui.wait_for("result(s)", 25):
        print("no search result")
    hold(1.3)

    tui.send("\r")
    if not tui.wait_for("episode(s) loaded", 35):
        print("no episodes")
    hold(1.4)

    tui.send("\r")
    tui.wait_for("running", 30)
    hold(work_seconds, 0.1)

    print("frames", len(frames), "tail:", tui.text().strip().splitlines()[-1][:90])
    tui.close()

    width = 1100
    height = int(H * width / W)
    delays = []
    for index in range(len(frames) - 1):
        delays.append(int(min(600, max(60, (times[index + 1] - times[index]) * 1000))))
    delays.append(900)

    small = [
        frame.resize((width, height), Image.LANCZOS).convert(
            "P", palette=Image.ADAPTIVE, colors=64
        )
        for frame in frames
    ]
    small[0].save(
        out,
        save_all=True,
        append_images=small[1:],
        duration=delays,
        loop=0,
        optimize=True,
        disposal=2,
    )
    print("wrote", out, os.path.getsize(out), "bytes")


if __name__ == "__main__":
    main()
