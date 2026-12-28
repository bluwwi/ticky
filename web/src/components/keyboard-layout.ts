// ANSI 75% layout. Each row is 16 units, with quarter-unit modifier widths.
type Entry = [code: string, legend: string, width?: number];

const upperLegends: Record<string, string> = {
  Backquote: "~",
  Digit1: "!", Digit2: "@", Digit3: "#", Digit4: "$", Digit5: "%",
  Digit6: "^", Digit7: "&", Digit8: "*", Digit9: "(", Digit0: ")",
  Minus: "_", Equal: "+", BracketLeft: "{", BracketRight: "}", Backslash: "|",
  Semicolon: ":", Quote: '"', Comma: "<", Period: ">", Slash: "?",
  Backspace: "⌫", Tab: "⇥", CapsLock: "⇪", Enter: "↵", ShiftLeft: "⇧", ShiftRight: "⇧",
};

function characters(text: string): Entry[] {
  return Array.from(text, (char) => [(/\d/.test(char) ? "Digit" : "Key") + char, char]);
}

const rows: Entry[][] = [
  [
    ["Escape", "Esc"],
    ...Array.from({ length: 12 }, (_, i): Entry => [`F${i + 1}`, `F${i + 1}`]),
    ["PrintScreen", "PrtSc"], ["ScrollLock", "ScrLk"], ["Pause", "Pause"],
  ],
  [
    ["Backquote", "`"], ...characters("1234567890"), ["Minus", "-"], ["Equal", "="],
    ["Backspace", "Backspace", 2], ["Delete", "Del"],
  ],
  [
    ["Tab", "Tab", 1.5], ...characters("QWERTYUIOP"), ["BracketLeft", "["], ["BracketRight", "]"],
    ["Backslash", "\\", 1.5], ["PageUp", "PgUp"],
  ],
  [
    ["CapsLock", "Caps", 1.75], ...characters("ASDFGHJKL"), ["Semicolon", ";"], ["Quote", "'"],
    ["Enter", "Enter", 2.25], ["PageDown", "PgDn"],
  ],
  [
    ["ShiftLeft", "Shift", 2.25], ...characters("ZXCVBNM"), ["Comma", ","], ["Period", "."],
    ["Slash", "/"], ["ShiftRight", "Shift", 1.75], ["ArrowUp", "↑"], ["End", "End"],
  ],
  [
    ["ControlLeft", "Ctrl", 1.25], ["MetaLeft", "Win", 1.25], ["AltLeft", "Alt", 1.25],
    ["Space", "Space", 6.25], ["AltRight", "Alt"], ["Fn", "Fn"], ["ControlRight", "Ctrl"],
    ["ArrowLeft", "←"], ["ArrowDown", "↓"], ["ArrowRight", "→"],
  ],
];

export const keys = rows.flatMap((row) =>
  row.map(([code, legend, width = 1], index) => {
    const arrow = code.startsWith("Arrow");
    const side = code.endsWith("Left") ? "Left " : code.endsWith("Right") ? "Right " : "";
    const label = arrow ? "Arrow " + code.slice(5) : side + legend;
    const accent = ["Escape", "Enter", "Space"].includes(code);
    const white = (width === 1 && legend.length === 1) || ["F1", "F2", "F3", "F4", "F10", "F11", "F12"].includes(code);
    const compact = code === "Backspace" || (width === 1 && legend.length >= 4) || (index === row.length - 1 && !arrow);
    return { code, legend, upper: upperLegends[code], label, width, accent, white, compact };
  }),
);
