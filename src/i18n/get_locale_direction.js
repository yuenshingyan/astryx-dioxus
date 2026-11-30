export function isLocaleRtl(locale) {
    try {
        const tag = new Intl.Locale(locale);
        const info = typeof tag.getTextInfo === 'function' ? tag.getTextInfo() : tag.textInfo;
        return info?.direction === 'rtl';
    } catch {
        return false;
    }
}
