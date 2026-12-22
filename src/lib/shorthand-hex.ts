const SHORTHAND_HEX = /^\s*#?[\da-f]{3,4}\s*$/i;

export function isShorthandHex(text: string): boolean {
  return SHORTHAND_HEX.test(text);
}
