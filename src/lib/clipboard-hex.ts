const HEX = /^#?([\da-f]+)$/i;

export function clipboardHex(text: string): string {
  return text.replace(HEX, (_, digits: string) => digits.toUpperCase());
}
