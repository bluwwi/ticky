import DownloadButton from "./DownloadButton";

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

        <h3 id="features">Find your sound</h3>
        <p>
          Today there are 73 sounds to mix and match. Try Mist for a soft tap
          on the keys and Pebble for a crisp mouse click. You can tune the
          pitch, tone and volume of each independently, then close the window
          and keep typing.
        </p>
        <div className="mt-8 flex flex-wrap items-center gap-3">
          <DownloadButton />
          <button
            type="button"
            className="h-12 rounded-2xl border-2 border-black px-4 text-base sm:text-xl"
          >
            GitHub releases
          </button>
        </div>
      </div>
    </section>
  );
}
