export function createCollator(
  locale, numeric, sensitivity, ignorePunctuation, caseFirst, usage, localeMatcher, collation,
) {
  return new Intl.Collator(locale, {
    numeric, sensitivity, ignorePunctuation, caseFirst, usage, localeMatcher, collation,
  });
}

export function compareWithCollator(collator, left, right) {
  return Math.sign(collator.compare(left, right));
}
