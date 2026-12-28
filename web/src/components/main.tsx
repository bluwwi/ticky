import { GrDownload } from "react-icons/gr";

const Main = () => {
  return (
    <main className="bg-[#F3F2EE] flex flex-col items-center justify-start w-full  min-h-screen">

      <div className="w-full flex flex-col justify-start gap-4 geist-latin  sm:w-[80%]   mt-8  leading-none text-black">
        <div className="flex w-[80%] text-[2.45rem] uppercase">
          I’m a multidisciplinary creative being, designing product, for people.
        </div>
        <div className=" w-fit cursor-pointer select-none bg-black p-1.5 px-1.5 rounded-2xl  gap-2  pr-4 flex items-center">
          <div className="light aspect-square rounded-xl p-2">
            <GrDownload size={20} />
          </div>
          <div className="text-[#F3F2EE] text-xl">Download for Windows</div>
        </div>
      </div>

      <div className="border-2 border-black w-[70%] rounded-lg mt-18 aspect-video p-2"></div>

    </main>
  )
}

export default Main
