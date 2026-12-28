"use client";

import { useCallback, useEffect, useRef, useState } from "react";

type Key = { label: string; code: string; span?: number; rowSpan?: number; kind?: "function" | "modifier" | "space" | "numpad" };
type SoundFeel = "Soft" | "Tactile" | "Crisp";
const typingPrompt = "ticky makes every keystroke feel a little more like you";

const alphaRows: Key[][] = [
  [{ label: "`", code: "Backquote" }, ..."1234567890".split("").map((label) => ({ label, code: `Digit${label}` })), { label: "-", code: "Minus" }, { label: "=", code: "Equal" }, { label: "⌫", code: "Backspace", span: 2, kind: "modifier" }],
  [{ label: "Tab", code: "Tab", span: 2, kind: "modifier" }, ..."QWERTYUIOP".split("").map((label) => ({ label, code: `Key${label}` })), { label: "[", code: "BracketLeft" }, { label: "]", code: "BracketRight" }, { label: "\\", code: "Backslash" }],
  [{ label: "Caps", code: "CapsLock", span: 2, kind: "modifier" }, ..."ASDFGHJKL".split("").map((label) => ({ label, code: `Key${label}` })), { label: ";", code: "Semicolon" }, { label: "'", code: "Quote" }, { label: "Enter", code: "Enter", span: 2, kind: "modifier" }],
  [{ label: "⇧ Shift", code: "ShiftLeft", span: 2, kind: "modifier" }, ..."ZXCVBNM".split("").map((label) => ({ label, code: `Key${label}` })), { label: ",", code: "Comma" }, { label: ".", code: "Period" }, { label: "/", code: "Slash" }, { label: "⇧", code: "ShiftRight", span: 3, kind: "modifier" }],
  [{ label: "Ctrl", code: "ControlLeft", span: 2, kind: "modifier" }, { label: "⊞", code: "MetaLeft", kind: "modifier" }, { label: "Alt", code: "AltLeft", kind: "modifier" }, { label: "", code: "Space", span: 6, kind: "space" }, { label: "Alt", code: "AltRight", kind: "modifier" }, { label: "⊞", code: "MetaRight", kind: "modifier" }, { label: "Fn", code: "ContextMenu", kind: "modifier" }, { label: "Ctrl", code: "ControlRight", span: 2, kind: "modifier" }],
];

const functionKeys: Key[] = [
  { label: "esc", code: "Escape", kind: "function" },
  ...Array.from({ length: 12 }, (_, i) => ({ label: `F${i + 1}`, code: `F${i + 1}`, kind: "function" as const })),
  { label: "Prt", code: "PrintScreen", kind: "function" },
  { label: "ScrLk", code: "ScrollLock", kind: "function" },
  { label: "Pause", code: "Pause", kind: "function" },
];

const navKeys: Key[] = [
  { label: "Ins", code: "Insert", kind: "function" }, { label: "Home", code: "Home", kind: "function" }, { label: "PgUp", code: "PageUp", kind: "function" },
  { label: "Del", code: "Delete", kind: "function" }, { label: "End", code: "End", kind: "function" }, { label: "PgDn", code: "PageDown", kind: "function" },
  { label: "←", code: "ArrowLeft", kind: "function" }, { label: "↓", code: "ArrowDown", kind: "function" }, { label: "→", code: "ArrowRight", kind: "function" },
];

const numRows: Key[][] = [
  [{ label: "Num", code: "NumLock" }, { label: "/", code: "NumpadDivide" }, { label: "×", code: "NumpadMultiply" }, { label: "−", code: "NumpadSubtract" }],
  [{ label: "7", code: "Numpad7" }, { label: "8", code: "Numpad8" }, { label: "9", code: "Numpad9" }, { label: "+", code: "NumpadAdd", rowSpan: 2 }],
  [{ label: "4", code: "Numpad4" }, { label: "5", code: "Numpad5" }, { label: "6", code: "Numpad6" }],
  [{ label: "1", code: "Numpad1" }, { label: "2", code: "Numpad2" }, { label: "3", code: "Numpad3" }, { label: "↵", code: "NumpadEnter", rowSpan: 2 }],
  [{ label: "0", code: "Numpad0", span: 2 }, { label: ".", code: "NumpadDecimal" }],
].map((row) => row.map((key) => ({ ...key, kind: "numpad" as const })));

function makeClick(context: AudioContext, feel: SoundFeel) {
  const now = context.currentTime;
  const oscillator = context.createOscillator();
  const envelope = context.createGain();
  const profile = {
    Soft: { wave: "sine" as OscillatorType, start: 410, end: 170, time: 0.075, volume: 0.05 },
    Tactile: { wave: "triangle" as OscillatorType, start: 620, end: 175, time: 0.052, volume: 0.055 },
    Crisp: { wave: "square" as OscillatorType, start: 960, end: 240, time: 0.032, volume: 0.025 },
  }[feel];
  oscillator.type = profile.wave;
  oscillator.frequency.setValueAtTime(profile.start, now);
  oscillator.frequency.exponentialRampToValueAtTime(profile.end, now + profile.time * 0.68);
  envelope.gain.setValueAtTime(profile.volume, now);
  envelope.gain.exponentialRampToValueAtTime(0.0001, now + profile.time);
  oscillator.connect(envelope);
  envelope.connect(context.destination);
  oscillator.start(now);
  oscillator.stop(now + profile.time);
}

export default function Keyboard() {
  const [active, setActive] = useState<string | null>(null);
  const [soundEnabled, setSoundEnabled] = useState(true);
  const [feel, setFeel] = useState<SoundFeel>("Tactile");
  const [typed, setTyped] = useState("");
  const [startedAt, setStartedAt] = useState<number | null>(null);
  const [elapsed, setElapsed] = useState(0);
  const context = useRef<AudioContext | null>(null);
  const releaseTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const press = useCallback((code: string) => {
    setActive(code);
    if (releaseTimer.current) clearTimeout(releaseTimer.current);
    releaseTimer.current = setTimeout(() => setActive(null), 115);
    if (!soundEnabled || typeof window === "undefined") return;
    const AudioContextClass = window.AudioContext;
    context.current ??= new AudioContextClass();
    if (context.current.state === "suspended") void context.current.resume();
    makeClick(context.current, feel);
  }, [feel, soundEnabled]);

  useEffect(() => {
    if (startedAt === null) return;
    const timer = setInterval(() => setElapsed((performance.now() - startedAt) / 1000), 250);
    return () => clearInterval(timer);
  }, [startedAt]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.target instanceof HTMLElement && /^(INPUT|TEXTAREA|SELECT)$/.test(event.target.tagName)) return;
      press(event.code);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [press]);

  useEffect(() => () => {
    if (releaseTimer.current) clearTimeout(releaseTimer.current);
    if (context.current) void context.current.close();
  }, []);

  const renderKey = (key: Key, i: number) => <button
    key={`${key.code}-${i}`}
    type="button"
    aria-label={key.kind === "space" ? "Space bar" : key.label || "Space bar"}
    onClick={() => press(key.code)}
    style={{ gridColumn: `span ${key.span ?? 1}`, ...(key.rowSpan ? { gridRow: `span ${key.rowSpan}` } : {}) }}
    className={`demo-key${key.kind ? ` key-${key.kind}` : ""}${active === key.code ? " key-pressed" : ""}`}
  >{key.label}</button>;

  const correct = Array.from(typed).reduce((count, char, index) => count + Number(char === typingPrompt[index]), 0);
  const accuracy = typed.length === 0 ? 100 : Math.round((correct / typed.length) * 100);
  const wpm = elapsed < 1 ? 0 : Math.round(correct / 5 / (elapsed / 60));

  function updateTyping(value: string) {
    const timingOrigin = startedAt ?? performance.now();
    setTyped(value);
    if (value.length > 0 && startedAt === null) setStartedAt(performance.now());
    if (value.length >= typingPrompt.length) { setElapsed((performance.now() - timingOrigin) / 1000); setStartedAt(null); }
    if (value.length === 0) { setStartedAt(null); setElapsed(0); }
  }

  return <div className="keyboard-shell">
    <div className="keyboard-topline"><div><span className="keyboard-brand-mark">t.</span><span className="keyboard-board-name">Everyday 104</span><span className="keyboard-board-subtitle">MECHANICAL FEEL · DIGITAL DESK</span></div><button type="button" className={`sound-toggle${soundEnabled ? " is-on" : ""}`} onClick={() => setSoundEnabled((enabled) => !enabled)} aria-pressed={soundEnabled}><span className="speaker-icon" aria-hidden="true">{soundEnabled ? "◖))" : "◖×"}</span><span>Sound {soundEnabled ? "on" : "off"}</span><span className="toggle-track"><span /></span></button></div>
    <div className="demo-controls"><div className="sound-modes" role="group" aria-label="Try a keyboard sound style">{(["Soft", "Tactile", "Crisp"] as SoundFeel[]).map((item) => <button type="button" key={item} className={feel === item ? "mode-active" : ""} onClick={() => setFeel(item)} aria-pressed={feel === item}>{item}</button>)}<a className="mode-more" href="#sound-library">Explore sound library ↓</a></div><span className="demo-use-hint">Click any key or press a key on your keyboard</span></div>
    <div className="keyboard-scroll" aria-label="Interactive keyboard demo. Click any key or type while the page is focused.">
      <div className="keyboard-layout">
        <div className="keyboard-main">
          <div className="function-row">{functionKeys.map((key, i) => <span key={`slot-${key.code}`} className={i === 1 || i === 5 || i === 9 || i === 13 ? "function-gap" : undefined}>{renderKey(key, i)}</span>)}</div>
          <div className="alpha-rows">{alphaRows.map((row, i) => <div className="alpha-row" key={i}>{row.map(renderKey)}</div>)}</div>
        </div>
        <div className="navigation-cluster"><span className="mini-label">NAV</span><div className="nav-key-grid">{navKeys.map(renderKey)}</div></div>
        <div className="numpad-cluster"><span className="mini-label">NUMPAD</span><div className="numpad-grid">{numRows.flat().map(renderKey)}</div></div>
      </div>
    </div>
    <div className="typing-test"><div className="typing-heading"><div><span className="mini-label">OR TAKE THE TYPING TEST</span><div className="typing-prompt" aria-hidden="true">{Array.from(typingPrompt).map((char, index) => <span key={index} className={index < typed.length ? typed[index] === char ? "typed-correct" : "typed-error" : ""}>{char === " " ? " " : char}</span>)}</div></div><div className="typing-stats"><div><strong>{wpm}</strong><span>WPM</span></div><div><strong>{accuracy}%</strong><span>ACCURACY</span></div></div></div><label className="typing-input-label" htmlFor="typing-test-input">Click here and type the line above. Backspace fixes mistakes.</label><input id="typing-test-input" className="typing-input" type="text" value={typed} onChange={(event) => updateTyping(event.target.value)} onKeyDown={(event) => { if (!event.repeat) press(event.code); }} maxLength={typingPrompt.length} autoComplete="off" autoCapitalize="off" spellCheck={false} placeholder="Click here and start typing…" /></div>
    <div className="keyboard-bottomline"><span><span className="keyboard-bottom-dot" /> BROWSER DEMO · SYNTH CLICK</span><span>Your test stays in this browser page</span><span>104 KEYS <span className="bottom-separator">/</span> WINDOWS</span></div>
  </div>;
}
