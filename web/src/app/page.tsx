import About from "@/components/About";
import Faq from "@/components/Faq";
import Footer from "@/components/Footer";
import Keyboard from "@/components/Keyboard";
import Main from "@/components/main";
import "@/components/styles/sections.css";

export default function Home() {
  return (
    <>
      <main className="min-h-screen w-full bg-[#F3F2EE]">
        <Main />
        <section className="mx-auto mt-10 geist-mono w-[90%] sm:w-[80%]">
          <Keyboard />
        </section>
        <div className="ticky-sections geist-latin">
          <About />
          <Faq />
        </div>
      </main>
      <Footer />
    </>
  );
}
