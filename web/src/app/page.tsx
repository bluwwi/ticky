import Keyboard from "@/components/Keyboard";
import Main from "@/components/main";

export default function Home() {
  return (
    <div className="min-h-screen w-full bg-[#F3F2EE] pb-20">
      <Main />

      <section className="mx-auto mt-10 geist-mono w-[90%] sm:w-[80%]">
        <Keyboard />
      </section>
    </div>
  );
}
