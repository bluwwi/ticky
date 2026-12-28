import type { Metadata } from "next";
import Navbar from "@/components/Navbar";
import SoundProvider from "@/components/SoundProvider";
import "./globals.css";

export const metadata: Metadata = {
  title: "Ticky — Keyboard, mouse & trackpad sounds for Windows",
  description: "Give every keystroke, click and scroll a sound of its own. Meet Ticky, your little Windows desk companion.",
  applicationName: "Ticky",
  openGraph: {
    title: "Ticky — A little sound. A big difference.",
    description: "Make every keystroke, click and scroll feel a little more like you.",
    siteName: "Ticky",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title: "Ticky — Keyboard, mouse & trackpad sounds for Windows",
    description: "Make every keystroke, click and scroll feel a little more like you.",
  },
  icons: { icon: "/brand/penguin.png" },
};



export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" className="bg-[#F3F2EE] antialiased">
      <body id="home">
        <SoundProvider>
          <Navbar />
          {children}
        </SoundProvider>
      </body>
    </html>
  );
}
