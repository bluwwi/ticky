"use client";

import { useCallback, useEffect, useRef, useState, type CSSProperties } from "react";
import {
  Check, FastForward, Keyboard as KeyboardIcon, Mic, Moon, PanelsTopLeft,
  Play, Rewind, Search, Sun, SunDim, Volume1, Volume2, VolumeX,
} from "lucide-react";
import { keys } from "./keyboard-layout";
import { useSound } from "./SoundProvider";
import "./styles/keyboard.css";

const boards = [
  { name: "Mist", clip: "mist", color: "#3584ff", wave: [8, 16, 28, 12, 20, 10, 6] },
  { name: "Button", clip: "button", color: "#31c889", wave: [10, 20, 12, 26, 14, 22, 8] },
  { name: "Custard", clip: "custard", color: "#ff602a", wave: [6, 14, 22, 12, 30, 16, 8] },
] as const;

type Board = typeof boards[number];
const slots = new Map(keys.map((key, index) => [key.code, index]));

const functionIcons: Record<string, React.ReactNode> = {
  F1: <SunDim />, F2: <Sun />, F3: <PanelsTopLeft />, F4: <Search />,
  F5: <Mic />, F6: <Moon />, F7: <Rewind />, F8: <Play />,
  F9: <FastForward />, F10: <VolumeX />, F11: <Volume1 />, F12: <Volume2 />,
};

export default function Keyboard() {
  const [board, setBoard] = useState<Board>(boards[2]);
  const [error, setError] = useState(false);
  const { volume, setVolume, play: playClip } = useSound();
  const play = useCallback(async (sound: Board, code = "KeyA", release = false) => {
    const slot = slots.get(code);
    if (slot === undefined) return;
    try {
      await playClip(sound.clip, slot, release);
      setError(false);
    } catch {
      setError(true);
    }
  }, [playClip]);

  const panel = useRef<HTMLDivElement>(null);
  const caps = useRef(new Map<string, HTMLButtonElement>());
  const taps = useRef(new Map<string, number>());

  // Short taps finish the full stroke. Held keys stay down independently.
  const press = useCallback((code: string) => {
    const cap = caps.current.get(code);
    if (!cap) return;
    void play(board, code);
    cap.dataset.tap = "";
    const timers = taps.current;
    window.clearTimeout(timers.get(code));
    timers.set(code, window.setTimeout(() => {
      delete cap.dataset.tap;
      timers.delete(code);
    }, 95));
  }, [board, play]);

  useEffect(() => {
    const timers = taps.current;
    return () => timers.forEach((timer) => window.clearTimeout(timer));
  }, []);

  useEffect(() => {
    const element = panel.current!;
    const buttons = caps.current;
    let visible = false;
    const releaseAll = () => buttons.forEach((cap) => delete cap.dataset.held);
    const observer = new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      if (!visible) releaseAll();
    });
    observer.observe(element);

    function down(event: KeyboardEvent) {
      const { code, target } = event;
      if (!visible || !slots.has(code) || event.defaultPrevented || event.isComposing) return;
      if ((event.ctrlKey || event.altKey || event.metaKey) && !/^(Control|Alt|Meta)/.test(code)) return;
      if (target instanceof HTMLElement) {
        if (target.isContentEditable || target.closest("textarea, select, input:not([type=range])")) return;
        if (target.matches("input[type=range]") && /^(Arrow|Page|Home|End)/.test(code)) return;
        if (target.closest("button, a") && ["Space", "Enter"].includes(code)) return;
      }
      if (code === "Space") event.preventDefault();
      if (event.repeat) return;
      const cap = buttons.get(code);
      if (cap) cap.dataset.held = "";
      press(code);
    }

    function up(event: KeyboardEvent) {
      const cap = buttons.get(event.code);
      if (cap?.dataset.held !== undefined) {
        delete cap.dataset.held;
        void play(board, event.code, true);
      }
    }

    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", releaseAll);
    return () => {
      observer.disconnect();
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", releaseAll);
      releaseAll();
    };
  }, [press, play, board]);

  return (
    <div ref={panel} id="try-the-sound" className="keyboard-demo geist-latin py-20"
      style={{ "--accent": board.color } as CSSProperties}>
      <div className="keyboard-heading geist-mono">
        <h2>TRY THE SOUND</h2>
        <p><KeyboardIcon size={20} aria-hidden /> Type or tap a key to play</p>
      </div>

      <div className="sound-boards" role="group" aria-label="Keyboard sound">
        {boards.map((option) => (
          <button key={option.name} type="button" aria-pressed={board === option}
            style={{ "--accent": option.color } as CSSProperties}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => { setBoard(option); void play(option); }}>
            <span className="sound-wave" aria-hidden>
              {option.wave.map((height, i) => <i key={i} style={{ height }} />)}
            </span>
            {option.name}
            <span className="sound-check" aria-hidden>
              {board === option && <Check size={15} strokeWidth={3} />}
            </span>
          </button>
        ))}
      </div>

      <div className="keyboard-volume">
        <label htmlFor="keyboard-volume">Sound level</label>
        <div className="volume-track" style={{ "--fill": volume / 2 + "%" } as CSSProperties}>
          {volume ? <Volume2 size={19} aria-hidden /> : <VolumeX size={19} aria-hidden />}
          <input id="keyboard-volume" type="range" min="0" max="200" value={volume}
            aria-valuetext={volume + "%"} onChange={(event) => setVolume(event.target.valueAsNumber)} />
        </div>
        <output htmlFor="keyboard-volume">{volume}%</output>
      </div>
      {error && <p role="alert">Sound couldn’t load. Tap a key to retry.</p>}

      <p className="keyboard-scroll-hint">Scroll sideways for more keys →</p>
      <div className="keyboard-viewport" role="group" aria-label={`75% keyboard, ${keys.length} keys`}>
        <div className="keyboard-75-grid">
          {keys.map(({ code, label, legend, upper, width, white, compact, accent }) => (
            <button key={code} type="button" aria-label={label}
              ref={(node) => {
                if (node) caps.current.set(code, node);
                else caps.current.delete(code);
              }}
              className="keycap flex items-end cursor-pointer touch-none appearance-none border-0 bg-transparent p-0 text-left focus:outline-none"
              data-face={accent ? "accent" : white ? "white" : "modifier"}
              data-compact={compact || undefined}
              style={{ gridColumn: "span " + width * 4 }}
              onMouseDown={(event) => event.preventDefault()}
              onPointerDown={(event) => {
                if (event.button !== 0) return;
                event.currentTarget.setPointerCapture(event.pointerId);
                press(code);
              }}
              onPointerUp={(event) => {
                if (event.button === 0) void play(board, code, true);
              }}
              onClick={(event) => { if (event.detail === 0) press(code); }}>
              <span className="geist-mono" data-upper={upper}>{functionIcons[code]}{legend}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
