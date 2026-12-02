"""Drive only the real native window on the private X11 display."""

import csv
import hashlib
import io
from pathlib import Path
import re
import subprocess
import time


class GateError(Exception):
    """Stable checkpoint name safe to place in the fetched receipt."""


def until(fn, name, seconds=14):
    deadline = time.monotonic() + seconds
    while True:
        result = fn()
        if result:
            return result
        if time.monotonic() >= deadline:
            raise GateError(name)
        # X11 window mapping and rendered pixels are observations, not barriers.
        time.sleep(0.18)


def output(argv, **options):
    return subprocess.check_output(argv, text=True, stderr=subprocess.DEVNULL, timeout=10, **options)


def normalize(text):
    return re.sub(r"[^a-z0-9%]+", " ", text.casefold()).strip()


class Desktop:
    def __init__(self, process, private: Path):
        self.process = process
        self.private = private
        self.frame = private / "last.png"
        self.receipts = []
        self.window = until(self.find_window, "map_gpui_window", 25)

    def find_window(self):
        if self.process.poll() is not None:
            raise GateError("gpui_process_exited")
        try:
            ids = output(["xdotool", "search", "--onlyvisible", "--name", "^Vessel GPUI"]).split()
        except subprocess.CalledProcessError:
            return None
        return ids[0] if len(ids) == 1 else None

    def capture(self):
        if self.process.poll() is not None:
            raise GateError("gpui_process_exited")
        output(["import", "-window", self.window, str(self.frame)])

    def lines(self):
        self.capture()
        # Dense lists and narrow navigation labels are detected independently.
        # The source image, rather than OCR text, is the retained checkpoint.
        tsv = output(["tesseract", str(self.frame), "stdout", "--psm", "11", "-l", "eng", "tsv"])
        return self.text_lines(tsv)

    @staticmethod
    def text_lines(tsv):
        rows = csv.DictReader(io.StringIO(tsv), delimiter="\t")
        lines = {}
        for row in rows:
            if row["level"] == "5" and row["text"].strip():
                key = tuple(row[column] for column in ("block_num", "par_num", "line_num"))
                word = row["text"]
                box = tuple(int(row[column]) for column in ("left", "top", "width", "height"))
                lines.setdefault(key, []).append((word, box))
        return lines.values()

    def locate(self, value, *, region="any", exact=False, near_y=None, rightmost=False):
        words = normalize(value).split()
        possibilities = []
        for line in self.lines():
            # OCR can attach punctuation to labels, such as ellipses and the branch icon.
            tokens = [(part, box) for word, box in line for part in normalize(word).split()]
            # Tesseract may place multiple adjacent top-bar labels on one
            # line. The header/nav bounds keep these matches out of the page body.
            if exact and region not in ("header", "nav") and len(tokens) != len(words):
                continue
            for start in range(len(tokens) - len(words) + 1):
                part = tokens[start:start + len(words)]
                if [token for token, _ in part] != words:
                    continue
                left = min(box[0] for _, box in part)
                top = min(box[1] for _, box in part)
                right = max(box[0] + box[2] for _, box in part)
                bottom = max(box[1] + box[3] for _, box in part)
                x, y = (left + right) // 2, (top + bottom) // 2
                if ((region == "header" and y > 78)
                        or (region == "nav" and not 55 <= y <= 112)
                        or (region == "content" and y < 104)):
                    continue
                possibilities.append((x, y))
        if near_y is not None:
            matches = [point for point in possibilities if abs(point[1] - near_y) < 36]
            return min(matches, key=lambda pos: abs(pos[1] - near_y), default=None)
        order = (lambda pos: (-pos[0], pos[1])) if rightmost else (lambda pos: (pos[1], pos[0]))
        return min(possibilities, key=order, default=None)

    def visible(self, value, checkpoint, **options):
        point = until(lambda: self.locate(value, **options), checkpoint)
        self.record_frame(checkpoint)
        return point

    def record_frame(self, checkpoint, frame=None):
        frame = frame if frame is not None else self.frame
        if not frame.is_file():
            return
        pixels = frame.read_bytes()
        digest = hashlib.sha256(pixels).hexdigest()
        screenshot = self.private / f"{checkpoint}-{digest[:16]}.png"
        screenshot.write_bytes(pixels)
        self.receipts.append(f"{checkpoint}={digest}")

    def record_failure(self, index):
        try:
            self.capture()
        except (GateError, OSError, subprocess.SubprocessError):
            # The prior frame still helps when the window itself is gone, but
            # must not be mistaken for a post-action observation.
            self.record_frame(f"flow_{index:02}_last_observation")
        else:
            self.record_frame(f"flow_{index:02}_failure_frame")

    def visible_crop(self, value, checkpoint, bounds):
        x, y, width, height = bounds
        cropped = self.private / "last-crop.png"

        def matches():
            self.capture()
            output(["convert", str(self.frame), "-crop", f"{width}x{height}+{x}+{y}",
                    "+repage", "-resize", "200%", str(cropped)])
            rows = output(["tesseract", str(cropped), "stdout", "--psm", "6", "-l", "eng"])
            return any(normalize(row) == normalize(value) for row in rows.splitlines())

        until(matches, checkpoint)
        self.record_frame(checkpoint, cropped)

    def click_cropped_word(self, value, checkpoint, bounds):
        x, y, width, height = bounds
        cropped = self.private / "last-crop.png"

        def find_word():
            self.capture()
            output(["convert", str(self.frame), "-crop", f"{width}x{height}+{x}+{y}",
                    "+repage", "-resize", "300%", str(cropped)])
            tsv = output(["tesseract", str(cropped), "stdout", "--psm", "11", "-l", "eng", "tsv"])
            for row in csv.DictReader(io.StringIO(tsv), delimiter="\t"):
                if row["level"] == "5" and normalize(row["text"]) == normalize(value):
                    left, top, w, h = (int(row[column]) for column in ("left", "top", "width", "height"))
                    return x + (left + w // 2) // 3, y + (top + h // 2) // 3
            return None

        point = until(find_word, checkpoint)
        self.record_frame(checkpoint, cropped)
        self.click_at(*point)

    def visible_cropped_label(self, value, checkpoint, bounds, *, mode="7", scale=3,
                              contrast=("-normalize",)):
        """Witness an entire label and return its coordinates in the live window."""
        x, y, width, height = bounds
        cropped = self.private / "last-crop.png"
        target = normalize(value)

        def find_label():
            self.capture()
            output(["convert", str(self.frame), "-crop", f"{width}x{height}+{x}+{y}",
                    "+repage", "-colorspace", "gray", *contrast, "-resize", f"{scale * 100}%",
                    str(cropped)])
            tsv = output(["tesseract", str(cropped), "stdout", "--psm", mode, "-l", "eng", "tsv"])
            for line in self.text_lines(tsv):
                words = [(word, box) for word, box in line if normalize(word)]
                if normalize(" ".join(word for word, _ in words)) != target:
                    continue
                boxes = [box for _, box in words]
                left = min(box[0] for box in boxes)
                top = min(box[1] for box in boxes)
                right = max(box[0] + box[2] for box in boxes)
                bottom = max(box[1] + box[3] for box in boxes)
                return x + (left + right) // (2 * scale), y + (top + bottom) // (2 * scale)
            return None

        point = until(find_label, checkpoint)
        self.record_frame(checkpoint, cropped)
        return point

    def click_cropped_label(self, value, checkpoint, bounds, **options):
        self.click_at(*self.visible_cropped_label(value, checkpoint, bounds, **options))

    def present_now(self, value):
        return self.locate(value) is not None

    def click(self, value, checkpoint, **options):
        x, y = self.visible(value, checkpoint, **options)
        self.click_at(x, y)

    def click_on_row(self, label, action, checkpoint, *, vertical_offset=0):
        _, y = self.visible(label, f"{checkpoint}_row", region="content")
        self.click(action, checkpoint, region="content", exact=True, near_y=y + vertical_offset)

    def click_at(self, x, y):
        output(["xdotool", "mousemove", "--window", self.window, str(x), str(y), "click", "1"])

    def nav(self, route):
        self.click(route, f"nav_{normalize(route).replace(' ', '_')}", region="nav", exact=True)

    def scroll_to(self, label, checkpoint, *, region="content"):
        for _ in range(9):
            if self.locate(label, region=region):
                return self.visible(label, checkpoint, region=region)
            self.scroll_down()
        return self.visible(label, checkpoint, region=region)

    def scroll_down(self):
        output(["xdotool", "mousemove", "--window", self.window, "800", "600", "click", "5", "click", "5"])

    def key(self, *keys):
        output(["xdotool", "key", "--clearmodifiers", *keys])

    def type(self, value):
        output(["xdotool", "type", "--clearmodifiers", "--delay", "12", "--", value])

    def replace(self, value):
        self.key("ctrl+a")
        self.type(value)
