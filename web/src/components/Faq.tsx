import { ArrowUpRight, Plus } from "lucide-react";

const questions = [
  {
    question: "Do I need a mechanical keyboard?",
    answer: "No. Ticky works with your laptop keyboard or an external keyboard. The sounds play through your speakers or headphones.",
  },
  {
    question: "Can I use Ticky outside this browser?",
    answer: "Yes. The demo plays on this page. The Windows app runs in the background, so you can hear your sounds while writing, coding or browsing.",
  },
  {
    question: "How do I turn off mouse clicks or scrolling?",
    answer: "Open Settings in Ticky. Switch off Mouse clicks & trackpad taps, scroll ticks or both. Your keyboard sounds will keep playing.",
  },
  {
    question: "Can I send the sounds to my headphones?",
    answer: "In Settings, open Audio output and choose your headphones. Select Automatic (Windows) to follow your default playback device instead.",
  },
  {
    question: "Why do I still hear sounds after closing Ticky?",
    answer: "Closing the window hides Ticky in the Windows system tray. Click the penguin to reopen it, then select Sounds off to pause playback. To exit before an update, open the three-dot menu and choose Quit Ticky.",
  },
];

export default function Faq() {
  return (
    <section id="faq" className="ticky-faq" aria-labelledby="faq-title">
      <div>
        <h2 id="faq-title" className="geist-mono">FAQ</h2>
        <a className="ticky-link" href="https://github.com/bluwwi/ticky/issues">
          Ask on GitHub <ArrowUpRight size={18} aria-hidden="true" />
        </a>
      </div>
      <div>
        {questions.map(({ question, answer }) => (
          <details key={question}>
            <summary>{question}<Plus aria-hidden="true" /></summary>
            <p>{answer}</p>
          </details>
        ))}
      </div>
    </section>
  );
}
