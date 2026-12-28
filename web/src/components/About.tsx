import Image from "next/image";
import { AudioLines, Keyboard, Mouse, SlidersHorizontal } from "lucide-react";

const features = [
  {
    icon: Keyboard,
    title: "73 sounds",
    description: "Try a soft tap with Mist, a deeper stroke with Custard or a bright click with Lagoon.",
  },
  {
    icon: Mouse,
    title: "Separate controls",
    description: "Choose one sound for your keyboard and another for your mouse and trackpad. Set each volume independently.",
  },
  {
    icon: SlidersHorizontal,
    title: "Fine tuning",
    description: "Adjust pitch, tone and stereo width. Ticky remembers your settings for each sound.",
  },
];

const waveform = [4, 8, 17, 9, 26, 40, 15, 55, 86, 33, 19, 47, 24, 10, 28, 60, 94, 43, 78, 54];

export default function About() {
  return (
    <section id="about" aria-labelledby="about-title" className="ticky-about">
      <div className="about-intro">
        <div>
          <h2 id="about-title" className="geist-mono">
            <AudioLines aria-hidden="true" /> About Ticky
          </h2>
          <p className="about-headline">Same keyboard.<br />New sound.</p>
          <p className="about-copy">
            Ticky is a little Windows app that plays a sound as you type, click
            and scroll. Give your laptop the clack of a mechanical keyboard or
            keep it quiet with a soft, mellow tap.
          </p>
        </div>
        <div className="about-art" aria-hidden="true">
          <svg viewBox="0 0 410 200" fill="none" stroke="currentColor" strokeWidth="5" strokeLinecap="round">
            {waveform.map((height, i) => (
              <path key={i} d={`M${5 + i * 10} ${100 - height}v${2 * height} M${405 - i * 10} ${100 - height}v${2 * height}`} />
            ))}
          </svg>
          <Image src="/brand/penguin.png" alt="" width={240} height={240} />
        </div>
      </div>
      <ul id="features" className="about-features" aria-label="Ticky features">
        {features.map(({ icon: Icon, title, description }) => (
          <li key={title}>
            <h3><Icon size={20} aria-hidden="true" />{title}</h3>
            <p>{description}</p>
          </li>
        ))}
      </ul>
    </section>
  );
}
