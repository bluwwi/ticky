"use client";

import { useState } from "react";
import { FaGithub } from "react-icons/fa";
import { GrHomeRounded } from "react-icons/gr";
import Link from "next/link"
import Image from "next/image";

const items = [
  { id: "home", label: "Home", href: "#home" },
  { id: "work", label: "Work", href: "#work" },
  { id: "articles", label: "Articles", href: "#articles" },
  { id: "about", label: "About", href: "#about" },
];

export default function Navbar() {
  const [active, setActive] = useState("home");

  return (
    <header className="pointer-events-none geist-latin sticky top-1.5 z-50 flex justify-between px-2">
      <Image src={"/brand/penguin.png"} width={100} height={100} alt="logo" className="rounded-2xl select-none border-2 border-black w-16 bg-none aspect-square"></Image>

      <nav
        aria-label="Main"
        className="pointer-events-auto fkex h-fit  rounded-2xl items-center  overflow-hidden  bg-black p-1 "
      >
        <div className="rounded-xl gap-1.75 flex overflow-hidden">


        <Link
          href="#home"
          aria-label="Home"
          onClick={() => setActive("home")}
          className={` w-11 flex items-center justify-center aspect-square rounded-xl light p-2`}
        >
          <GrHomeRounded size={22} aria-hidden="true" />
        </Link>

        {items.slice(1).map((item) => (
          <a
            key={item.id}
            href={item.href}
            onClick={() => setActive(item.id)}
            className={`flex h-11 items-center rounded-xl  leading-none px-4 text-xl border-2  border-black hover:border-white transition-colors duration-200 ${
              active === item.id ? "bg-white/10 text-white" : "text-white hover:text-white"
            }`}
          >
            <div className="-mt-0.5">
              {item.label}
            </div>
          </a>
        ))}

        <Link
          href="#home"
          aria-label="Home"
          onClick={() => setActive("home")}
          className={` h-11 w-11 flex items-center justify-center aspect-square rounded-xl light p-2`}
        >
          <FaGithub size={22} aria-hidden="true" />
          </Link>
      </div>
      </nav>

      <div className="text-black pr-5 text-lg"> {"v1.02"} </div>
    </header>
  );
}
