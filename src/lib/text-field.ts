const TEXT_FIELD =
  'textarea, input:not([type="range"], [type="radio"], [type="checkbox"])';

export function isTextField(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || target.matches(TEXT_FIELD))
  );
}

export function hasSelectedText(): boolean {
  const field = document.activeElement;
  if (
    field instanceof HTMLTextAreaElement ||
    (field instanceof HTMLInputElement && isTextField(field))
  ) {
    return field.selectionStart !== field.selectionEnd;
  }
  return document.getSelection()?.isCollapsed === false;
}
