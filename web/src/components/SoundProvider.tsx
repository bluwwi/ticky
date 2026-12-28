"use client";

import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";

type Clip = "mist" | "button" | "custard" | "lagoon";
type SoundControls = {
  volume: number;
  setVolume: (value: number) => void;
  play: (clip: Clip, slot: number, release?: boolean, gain?: number) => Promise<void>;
};

const SoundContext = createContext<SoundControls | null>(null);

export function useSound() {
  const sound = useContext(SoundContext);
  if (!sound) throw new Error("Missing SoundProvider");
  return sound;
}

export default function SoundProvider({ children }: { children: ReactNode }) {
  const [volume, setVolume] = useState(100);
  const context = useRef<AudioContext | null>(null);
  const clips = useRef(new Map<Clip, Promise<AudioBuffer>>());

  useEffect(() => () => {
    void context.current?.close();
    context.current = null;
  }, []);

  const play = useCallback(async (clip: Clip, slot: number, release = false, gain = 1) => {
    if (!volume || (release && clip === "button")) return;
    const audio = context.current ??= new AudioContext({ latencyHint: "interactive" });
    if (audio.state === "suspended") await audio.resume();
    let buffer = clips.current.get(clip);
    if (!buffer) {
      buffer = fetch("/sounds/" + clip + ".wav")
        .then((response) => {
          if (!response.ok) throw new Error("Sound unavailable");
          return response.arrayBuffer();
        })
        .then((bytes) => audio.decodeAudioData(bytes))
        .catch((error) => {
          clips.current.delete(clip);
          throw error;
        });
      clips.current.set(clip, buffer);
    }
    const decoded = await buffer;
    if (audio.state === "closed") return;
    const source = audio.createBufferSource();
    source.buffer = decoded;
    const level = audio.createGain();
    level.gain.value = volume / 100 * gain;
    source.connect(level).connect(audio.destination);
    if (clip === "button") {
      source.start();
    } else {
      // Each 50 ms slot holds a press and a release starting at 36 ms.
      if (clip === "lagoon" && release) source.detune.value = 285;
      source.start(0, slot * 0.05 + (release ? 0.036 : 0), release ? 0.014 : 0.036);
    }
  }, [volume]);

  useEffect(() => {
    function mouseSound(event: PointerEvent) {
      if (event.pointerType !== "mouse" || event.button < 0 || event.button > 4) return;
      const release = event.type === "pointerup";
      const preview = event.target instanceof Element && event.target.closest(".keycap, .sound-boards button");
      const gain = (release ? 0.48 : 0.78) * (preview ? 0.35 : 1);
      void play("lagoon", event.button, release, gain).catch(() => {
        // Keep navigation working if the browser blocks audio.
      });
    }

    window.addEventListener("pointerdown", mouseSound, true);
    window.addEventListener("pointerup", mouseSound, true);
    return () => {
      window.removeEventListener("pointerdown", mouseSound, true);
      window.removeEventListener("pointerup", mouseSound, true);
    };
  }, [play]);

  return <SoundContext.Provider value={{ volume, setVolume, play }}>{children}</SoundContext.Provider>;
}
