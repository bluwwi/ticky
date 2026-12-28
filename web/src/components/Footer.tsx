import { ArrowUp, ArrowUpRight } from "lucide-react";

export default function Footer() {
  return (
    <footer className="ticky-footer geist-latin">
      <div className="footer-links">
        <a href="https://github.com/bluwwi/ticky" className="ticky-link">
          GitHub <ArrowUpRight size={18} aria-hidden="true" />
        </a>
        <a href="#home" className="ticky-link">
          Back to top <ArrowUp size={18} aria-hidden="true" />
        </a>
      </div>
      <svg viewBox="0 0 1000 274" role="img" aria-label="Ticky" fill="currentColor">
        <text className="geist-mono tracking-wide select-none" x="0" y="265" fontSize="360" fontWeight="900" letterSpacing="-18"
          textLength="985" lengthAdjust="spacingAndGlyphs">TICKY</text>
      </svg>
    </footer>
  );
}
