import { memo } from "react";

const tokenColors = {
  plain: "text-sample-foreground",
  comment: "text-sample-comment",
  keyword: "text-sample-keyword",
  string: "text-sample-string",
  function: "text-sample-function",
  number: "text-sample-number",
  type: "text-sample-type",
};

type Token = readonly [kind: keyof typeof tokenColors, text: string];
type Line = { tokens: readonly Token[]; selected?: readonly Token[] };

const lines: readonly Line[] = [
  { tokens: [["comment", "// Contrast between two colors, from 1 to 21"]] },
  {
    tokens: [
      ["keyword", "export function "],
      ["function", "contrast"],
      ["plain", "(a: "],
      ["type", "Color"],
      ["plain", ", b: "],
      ["type", "Color"],
      ["plain", "): "],
      ["type", "number"],
      ["plain", " {"],
    ],
  },
  {
    tokens: [["plain", "  "]],
    selected: [
      ["keyword", "const "],
      ["plain", "first = "],
      ["function", "luminance"],
      ["plain", "(a) + "],
      ["number", "0.05"],
      ["plain", ";"],
    ],
  },
  {
    tokens: [],
    selected: [
      ["keyword", "  const "],
      ["plain", "second = "],
      ["function", "luminance"],
      ["plain", "(b) + "],
      ["number", "0.05"],
      ["plain", ";"],
    ],
  },
  {
    tokens: [
      ["keyword", "  return "],
      ["type", "Math"],
      ["plain", "."],
      ["function", "max"],
      ["plain", "(first / second, second / first);"],
    ],
  },
  { tokens: [["plain", "}"]] },
  { tokens: [] },
  {
    tokens: [
      ["keyword", "const "],
      ["plain", "page = "],
      ["function", "parse"],
      ["plain", "("],
      ["string", '"#fdf6e3"'],
      ["plain", ");"],
    ],
  },
  {
    tokens: [
      ["keyword", "const "],
      ["plain", "inks = ["],
      ["string", '"#1f2328"'],
      ["plain", ", "],
      ["string", '"#586069"'],
      ["plain", ", "],
      ["string", '"#8b949e"'],
      ["plain", "];"],
    ],
  },
  { tokens: [] },
  { tokens: [["comment", "// Keep the inks that pass AA for body text"]] },
  {
    tokens: [
      ["keyword", "const "],
      ["plain", "readable = inks"],
    ],
  },
  {
    tokens: [
      ["plain", "  ."],
      ["function", "map"],
      ["plain", "("],
      ["function", "parse"],
      ["plain", ")"],
    ],
  },
  {
    tokens: [
      ["plain", "  ."],
      ["function", "filter"],
      ["plain", "((ink) => "],
      ["function", "contrast"],
      ["plain", "(ink, page) >= "],
      ["number", "4.5"],
      ["plain", ");"],
    ],
  },
];

function Tokens({ tokens }: { tokens: readonly Token[] }) {
  return tokens.map(([kind, text], index) => (
    <span key={index} className={tokenColors[kind]}>
      {text}
    </span>
  ));
}

export const CodeSpecimen = memo(function CodeSpecimen() {
  return (
    <div className="py-5 font-mono text-body/6 whitespace-pre @lg:text-sm/6 @xl:py-6 @xl:text-base/7">
      {lines.map(({ tokens, selected }, index) => (
        <div key={index} className="flex">
          <span className="w-11 shrink-0 pr-4 text-right text-sample-line-number tabular-nums @xl:w-14 @xl:pr-5">
            {index + 1}
          </span>
          <Tokens tokens={tokens} />
          {selected && (
            <span className="bg-sample-selection">
              <Tokens tokens={selected} />
            </span>
          )}
        </div>
      ))}
    </div>
  );
});
