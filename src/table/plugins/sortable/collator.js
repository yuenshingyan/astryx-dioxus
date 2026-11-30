export class NumericCollator {
  constructor(locale) {
    const options = {numeric: true};
    try {
      this.collator = new Intl.Collator(locale, options);
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      this.collator = new Intl.Collator('en', options);
    }
  }

  compare(left, right) {
    return this.collator.compare(left, right);
  }
}
