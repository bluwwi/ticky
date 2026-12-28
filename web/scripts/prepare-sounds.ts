// Run with Bun from web/ when the key order or desktop recordings change.
import { readFileSync, writeFileSync } from "node:fs";
import { keys } from "../src/components/keyboard-layout";

const vk: Record<string, number> = {
  PrintScreen: 44, ScrollLock: 145, Pause: 19, Backquote: 192,
  Escape: 27, Minus: 189, Equal: 187, Backspace: 8, Delete: 46, Tab: 9,
  BracketLeft: 219, BracketRight: 221, Backslash: 220, PageUp: 33, CapsLock: 20,
  Semicolon: 186, Quote: 222, Enter: 13, PageDown: 34, ShiftLeft: 160, Comma: 188,
  Period: 190, Slash: 191, ShiftRight: 161, ArrowUp: 38, End: 35, ControlLeft: 162,
  MetaLeft: 91, AltLeft: 164, Space: 32, AltRight: 165, Fn: 93, ControlRight: 163,
  ArrowLeft: 37, ArrowDown: 40, ArrowRight: 39,
};

const button = readFileSync("../assets/packs/effects/click_002.wav");
writeFileSync("public/sounds/button.wav", button);

// Reuse Button's mono 44.1 kHz PCM16 header for the desktop banks.
if (button.toString("ascii", 36, 40) !== "data" || button.readUInt32LE(24) !== 44100 ||
    button.readUInt16LE(22) !== 1 || button.readUInt16LE(34) !== 16) {
  throw new Error("Unexpected Button WAV format");
}
const frames = 2205; // 50 ms
const releaseAt = Math.round(44100 * 0.036);

// Same as PointerSamples in src/hooks.rs, ordered by browser mouse button number
// (left, middle, right, back, forward).
const mouseButtons = [65, 32, 76, 8, 13];
const keyboard = keys.map(({ code, legend }) => {
  if (/^F\d+$/.test(code)) return 111 + Number(code.slice(1));
  return vk[code] ?? legend.charCodeAt(0);
});

for (const name of ["mist", "custard", "lagoon"]) {
  const bank = readFileSync("../assets/packs/" + name + "/keys.tkb");
  if (bank.toString("ascii", 0, 4) !== "TKB1") throw new Error("Invalid bank");
  const takes = bank.readUInt16LE(6);
  const offsets = new Map<number, number>();
  let pos = 8;
  for (let i = 0; i < bank.readUInt16LE(4); i++) {
    offsets.set(bank.readUInt16LE(pos), pos);
    pos += 8 + (bank.readUInt16LE(pos + 4) + bank.readUInt16LE(pos + 6)) * takes * 4;
  }

  const samples = name === "lagoon" ? mouseButtons : keyboard;
  const wav = Buffer.alloc(44 + samples.length * frames * 2);
  button.copy(wav, 0, 0, 44);
  wav.writeUInt32LE(wav.length - 8, 4);
  wav.writeUInt32LE(wav.length - 44, 40);
  samples.forEach((id, index) => {
    const entry = offsets.get(id);
    if (entry === undefined) throw new Error("Missing key " + id);
    const down = bank.readUInt16LE(entry + 4);
    const up = bank.readUInt16LE(entry + 6);
    if (down > releaseAt || up > frames - releaseAt) throw new Error("Clip exceeds slot");
    // The first press and release takes are separated by the other press takes.
    for (let i = 0; i < down + up; i++) {
      const sample = i < down ? i : down * takes + i - down;
      const frame = index * frames + (i < down ? i : releaseAt + i - down);
      wav.writeInt16LE(Math.round(bank.readFloatLE(entry + 8 + sample * 4) * 32767), 44 + frame * 2);
    }
  });
  writeFileSync("public/sounds/" + name + ".wav", wav);
}
