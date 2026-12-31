"""Convert a local full WAV export, its index and working.md to Ticky banks."""

import argparse
import csv
import json
import re
import struct
import zipfile
from pathlib import Path

# Display names and IDs are independent of the source's filenames.
PROFILES = {
    "gateron-red": ("Ember", "Penguin", "A low, smooth tap with a light return.", "ff907c"),
    "holy-panda": ("Bamboo", "Holy Panda", "A rounded knock with a distinct tactile pop.", "a7dc88"),
    "alps-blue": ("Glacier", "Alps Blue", "Bright, short clicks with a crisp return.", "89d7ff"),
    "box-navy": ("Harbor", "Box Navy", "A sharp snap over a deeper knock.", "9caeff"),
    "cream": ("Custard", "Cream Linear", "Soft, mellow strokes with a little extra sustain.", "ffda89"),
    "buckling-spring": ("Rivet", "Buckling Spring", "A ringing, typewriter-like strike and a strong release.", "ffad82"),
    "ink-black": ("Eclipse", "Ink Black", "A deep, muted stroke with a very quiet return.", "aba2da"),
    "turquoise-tealios": ("Lagoon", "Turquoise Tealios", "A clean, light tap with a bright edge.", "72e1db"),
    "alpaca": ("Velvet", "Alpaca Linear", "A warm, even stroke with very little click.", "f3a7ca"),
    "topre": ("Mist", "Topre", "A soft, low tap with a subtle release.", "bac9dc"),
    "akko-piano-pro": ("Sonata", "Akko Piano Pro", "A clear, higher tap with a quick decay.", "dfa8ff"),
    "keychron-k2-brown": ("Walnut", "Keychron Brown", "A compact tactile knock with a short tail.", "dbab88"),
}


def pcm(archive, row, take):
    path = row["first_file"].removesuffix("_01.wav") + f"_{take:02}.wav"
    data = archive.read(path)
    frames = int(row["frames_per_variation"])
    # The full export uses a 16-byte fmt chunk, a fact chunk and mono IEEE floats.
    if (data[:4] != b"RIFF" or data[8:16] != b"WAVEfmt "
            or struct.unpack_from("<IHHIIHH", data, 16) != (16, 3, 1, 44100, 176400, 4, 32)
            or data[48:52] != b"data" or len(data) != 56 + frames * 4
            or struct.unpack_from("<I", data, 52)[0] != frames * 4):
        raise ValueError(f"Unexpected WAV format in {path}")
    return data[56:]


def convert(source, output):
    positions = {}
    for line in (source / "working.md").read_text(encoding="utf-8-sig").splitlines():
        if re.match(r"^\| \w+ \| \d+ \| \w+ \| -?[\d.]+ \|", line):
            _, label, vk, _, x, *_ = [cell.strip() for cell in line.split("|")]
            positions[label] = (int(vk), round(float(x) * 100))

    with (source / "Index.csv").open(encoding="utf-8-sig", newline="") as index:
        rows = list(csv.DictReader(index))
    if {row["profile_id"] for row in rows} != PROFILES.keys():
        raise ValueError("The index does not match the profile list")

    archives = list(source.glob("*All Variations.zip"))
    if len(archives) != 1:
        raise ValueError("Expected exactly one full export ending in 'All Variations.zip'")
    with zipfile.ZipFile(archives[0]) as archive:
        for profile, (name, keyboard_name, description, color) in PROFILES.items():
            events = {(r["key"], r["event"]): r for r in rows if r["profile_id"] == profile}
            if len(events) != 208 or len(positions) != 104:
                raise ValueError(f"Incomplete key map for {profile}")
            # TKB1: little-endian key count and variation count followed by
            # (VK, pan in hundredths, press frames, release frames) and PCM.
            bank = bytearray(struct.pack("<4sHH", b"TKB1", 104, 12))
            seen = set()
            for label, (vk, pan) in positions.items():
                press, release = (events[label, phase] for phase in ("press", "release"))
                code = vk + (256 if label == "NumpadEnter" else 0)
                if code in seen or not -100 <= pan <= 100:
                    raise ValueError(label)
                seen.add(code)
                bank.extend(struct.pack("<HhHH", code, pan, int(press["frames_per_variation"]),
                                        int(release["frames_per_variation"])))
                for row in (press, release):
                    if int(row["windows_vk"]) + 256 * int(row["extended_enter"]) != code or int(row["variations"]) != 12:
                        raise ValueError(f"Invalid event for {label}")
                    for take in range(1, 13):
                        bank.extend(pcm(archive, row, take))

            folder = output / name.lower()
            folder.mkdir(parents=True, exist_ok=True)
            (folder / "keys.tkb").write_bytes(bank)
            fields = dict(id=name.lower(), name=name, keyboard_name=keyboard_name, color=color,
                          description=description, bank="keys.tkb")
            (folder / "pack.toml").write_text(
                "".join(f"{k} = {json.dumps(v)}\n" for k, v in fields.items()), encoding="utf-8")
            print(name, len(seen) * 24, "samples")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[1] / "assets/packs")
    args = parser.parse_args()
    convert(args.source, args.output)
