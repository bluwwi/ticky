import { GrDownload } from "react-icons/gr";
import { installerUrl, releaseTag } from "@/release";

export default function DownloadButton() {
  return (
    <a
      href={installerUrl}
      aria-label={`Download for Windows x64 (Ticky ${releaseTag})`}
      className="flex cursor-pointer select-none items-center gap-2 rounded-2xl bg-black p-1.5 pr-3 sm:pr-4"
    >
      <span className="light aspect-square shrink-0 rounded-xl p-2 text-black">
        <GrDownload size={20} aria-hidden="true" />
      </span>
      <span className="geist-latin text-base text-[#F3F2EE] sm:text-xl">Download for Windows</span>
    </a>
  );
}
