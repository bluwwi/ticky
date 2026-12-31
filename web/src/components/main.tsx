import { FaGithub } from "react-icons/fa";
import Image from "next/image";
import { releaseTag, releaseUrl } from "@/release";
import DownloadButton from "./DownloadButton";

const Main = () => {
  return (
    <div className="bg-[#F3F2EE] flex flex-col items-center justify-start w-full">

      <div className="w-full flex flex-col justify-start gap-4 geist-mono  sm:w-[80%]   mt-8  leading-none text-black">
        <h1 className="text-[min(10vw,5rem)] tracking-tight uppercase">
          Your Keyboard. <br /> Now With Better Sound
        </h1>
        <div className="flex items-center gap-2 sm:gap-4">
          <DownloadButton />
          <a
            href={releaseUrl}
            aria-label={`Ticky ${releaseTag} release on GitHub`}
            className="flex shrink-0 items-center gap-1.5 self-stretch rounded-2xl px-1 text-sm text-black hover:border-black border-2 border-black sm:gap-2 sm:px-3 sm:text-lg"
          >
            <FaGithub aria-hidden="true" className="size-6 sm:size-[33px]" />
            <span>{releaseTag}</span>
          </a>
        </div>
      </div>

      <div className="mt-18 w-[90%] max-w-[1008px] overflow-hidden rounded-2xl border-2 border-black sm:w-[70%]">
        <Image
          src="/previews/keyboard.png"
          alt="Ticky for Windows with the Penguin keyboard and its volume control"
          width={1008}
          height={600}
          sizes="(max-width: 640px) 90vw, (max-width: 1440px) 70vw, 1008px"
          className="h-auto w-full"
          preload
        />
      </div>

    </div>
  )
}

export default Main
