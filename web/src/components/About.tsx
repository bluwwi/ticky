import DownloadButton from "./DownloadButton";
import { releaseUrl } from "@/release";

export default function About() {
  return (
    <section id="about" aria-labelledby="about-title" className="ticky-about">
      <h2 id="about-title" className="geist-mono tracking-wider">ABOUT</h2>
      <div>
        <p className="about-lead">
          Ticky lets you change how your keyboard sounds without replacing the
          one on your desk. It’s a small Windows app that plays a sound as you
          type, click and scroll.
        </p>

        <h3>The story behind Ticky</h3>
        <p>
          The first version of Ticky was completely silent. It had a single
          button marked <strong>Test</strong>. Clicking it changed one line of
          text to “UI is alive - audio comes next.”
        </p>
        <p>
          The next build brought the keys and mouse to life. Then the work
          turned to the little sounds you hear in a sentence, from the thump
          of the spacebar to the soft tick as a key springs back. Ticky now
          has 12 keyboard profiles, each with separate recordings of all 104
          keys going down and coming back up.
        </p>

        <h3 id="features">Find your sound</h3>
        <p>
          There are 71 sounds to mix and match. Ticky starts with Penguin
          for the keyboard and Custard for the mouse. You can tune the
          pitch, tone and volume of each independently, then close the window
          and keep typing.
        </p>
        <div className="mt-8 flex flex-wrap items-center gap-3">
          <DownloadButton />
          <a
            href={releaseUrl}
            className="inline-flex h-12 items-center rounded-2xl border-2 border-black px-4 text-base sm:text-xl"
          >
            GitHub releases
          </a>
        </div>
      </div>
    </section>
  );
}
