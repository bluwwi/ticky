"use client";

import { useState, useSyncExternalStore } from "react";
import Image from "next/image";

const SCROLLED_SCALE = 0.7;

const items = [
  { id: "features", label: "Features" },
  { id: "try-the-sound", label: "Tryout" },
  { id: "about", label: "About" },
  { id: "faq", label: "FAQ" },
];

function subscribeToScroll(onChange: () => void) {
  window.addEventListener("scroll", onChange, { passive: true });
  return () => window.removeEventListener("scroll", onChange);
}

export default function Navbar() {
  const [active, setActive] = useState("home");
  const scrolled = useSyncExternalStore(subscribeToScroll, () => window.scrollY > 0, () => false);
  const scale = scrolled ? SCROLLED_SCALE : 1;

  return (
    <header className="pointer-events-none geist-latin sticky top-2 z-50 flex justify-center px-2">
      <nav
        aria-label="Main"
        style={{ scale }}
        className="pointer-events-auto flex origin-top items-center gap-1 rounded-2xl bg-black p-1 pr-2 transition-transform duration-200 ease-out motion-reduce:transition-none sm:gap-2"
      >
        <a href="#home" aria-label="Ticky home" onClick={() => setActive("home")} className="shrink-0">
          <Image src="/brand/penguin.png" width={100} height={100} alt="" className="size-10 rounded-xl select-none sm:size-16 sm:rounded-2xl" />
        </a>
        <div className="flex sm:gap-1.75">
          {items.map((item) => (
            <a
              key={item.id}
              href={`#${item.id}`}
              onClick={() => setActive(item.id)}
              className={`flex h-11 items-center rounded-xl border-2 border-black px-[1.5vw] text-[clamp(12px,3.6vw,16px)] leading-none text-white transition-colors duration-200 hover:border-white sm:h-14 sm:px-4 sm:text-xl ${
                active === item.id ? "bg-white/10" : ""
              }`}
            >
              {item.label}
            </a>
          ))}
        </div>
      </nav>
    </header>
  );
}
