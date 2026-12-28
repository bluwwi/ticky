"use client";

import { useState, useSyncExternalStore } from "react";
import { FaGithub } from "react-icons/fa";
import Link from "next/link"
import Image from "next/image";

const SCROLLED_SCALE = 0.8; // 0.7 = 70% of the original navbar size

const items = [
  { id: "home", label: "Home", href: "#home" },
  { id: "Features", label: "Features", href: "#Features" },
  { id: "Tryout", label: "Tryout", href: "#Tryout" },
  { id: "about", label: "About", href: "#about" },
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
    <header className="pointer-events-none geist-latin sticky  top-2 z-50 flex justify-center px-2">
      <div className="flex w-full justify-between items-stretch gap-2">
        <div className="w-20"></div>
      <nav
        aria-label="Main"
        style={{ scale }}
        className="pointer-events-auto flex origin-top items-center gap-2 overflow-hidden rounded-2xl bg-black p-1 transition-transform duration-200 ease-out motion-reduce:transition-none"
      >
        <Image src={"/brand/penguin.png"} width={100} height={100} alt="logo" className="rounded-2xl select-none border border-black w-16 h-16 bg-none aspect-square"></Image>

        <div className="rounded-xl gap-1.75 flex overflow-hidden">


        {/*<Link
          href="#home"
          aria-label="Home"
          onClick={() => setActive("home")}
          className={` w-16 flex items-center justify-center aspect-square rounded-xl light p-2`}
        >
          <GrHomeRounded size={22} aria-hidden="true" />
        </Link>*/}

        {items.slice(1).map((item) => (
          <a
            key={item.id}
            href={item.href}
            onClick={() => setActive(item.id)}
            className={`flex h-14 items-center rounded-xl  leading-none px-4 text-xl border-2  border-black hover:border-white transition-colors duration-200 ${
              active === item.id ? "bg-white/10 text-white" : "text-white hover:text-white"
            }`}
          >
            <div className="-mt-0.5">
              {item.label}
            </div>
          </a>
        ))}

        </div>


      </nav>
      <Link
        href="https://github.com/bluwwi/ticky"
        aria-label="Home"
        style={{ scale }}
        className="pointer-events-auto h-16 flex aspect-square shrink-0 origin-top-right items-center justify-center rounded-2xl py-1 px-3 text-black light gap-2 geist-mono transition-transform duration-200 ease-out motion-reduce:transition-none"
      >
          <FaGithub size={33} aria-hidden="true" className="h-fit" />
          <div className="text-black  text-lg"> {"v1.02"} </div>
        </Link>
    </div>
    </header>
  );
}
