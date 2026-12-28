import { FaGithub } from "react-icons/fa";
import { GrDownload } from "react-icons/gr";

const Main = () => {
  return (
    <div className="bg-[#F3F2EE] flex flex-col items-center justify-start w-full">

      <div className="w-full flex flex-col justify-start gap-4 geist-mono  sm:w-[80%]   mt-8  leading-none text-black">
        <h1 className="text-[min(10vw,5rem)] tracking-tight uppercase">
          Your Keyboard. <br /> Now With Better Sound
        </h1>
        <div className="flex items-center gap-2 sm:gap-4">
          <div className="flex cursor-pointer select-none items-center gap-2 rounded-2xl bg-black p-1.5 pr-3 sm:pr-4">
            <div className="light aspect-square shrink-0 rounded-xl p-2">
              <GrDownload size={20} />
            </div>
            <div className="geist-latin text-base text-[#F3F2EE] sm:text-xl">Download for Windows</div>
          </div>
          <a
            href="https://github.com/bluwwi/ticky"
            aria-label="Ticky v1.02 on GitHub"
            className="flex shrink-0 items-center gap-1.5 self-stretch rounded-2xl px-1 text-sm text-black hover:border-black border-2 border-black sm:gap-2 sm:px-3 sm:text-lg"
          >
            <FaGithub aria-hidden="true" className="size-6 sm:size-[33px]" />
            <span>v1.02</span>
          </a>
        </div>
      </div>

      <div className="border-2 border-black w-[70%] rounded-lg mt-18 aspect-video p-2"></div>

    </div>
  )
}

export default Main
