// Adapted from Astryx utils/typeaheadMatch.ts. See THIRD_PARTY_NOTICES.md.
use web_sys::js_sys::JsString;

fn unstroked(character: char) -> Option<char> {
    Some(match character {
        'đ' | 'Đ' => 'd',
        'ł' | 'Ł' => 'l',
        'ø' | 'Ø' => 'o',
        'ħ' | 'Ħ' => 'h',
        'ŧ' | 'Ŧ' => 't',
        'ƀ' | 'Ƀ' => 'b',
        'ı' => 'i',
        _ => return None,
    })
}

fn is_mark(character: char) -> bool {
    ('\u{0300}'..='\u{036f}').contains(&character)
}

fn fold(text: &str) -> String {
    let decomposed = String::from(JsString::from(text).normalize("NFD"));
    let base: String = decomposed
        .chars()
        .filter(|&character| !is_mark(character))
        .map(|character| unstroked(character).unwrap_or(character))
        .collect();
    String::from(
        JsString::from(base.as_str())
            .normalize("NFC")
            .to_lower_case(),
    )
}

fn exact_fold(text: &str) -> String {
    let composed = String::from(JsString::from(text).normalize("NFC"));
    let turkish = composed.replace('I', "ı").replace('İ', "i");
    String::from(JsString::from(turkish.as_str()).to_lower_case())
}

pub(crate) fn next_buffer(buffer: &str, key: &str) -> Option<String> {
    let folded = fold(key);
    if buffer.is_empty() && folded.is_empty() {
        return None;
    }
    if buffer
        .chars()
        .all(|character| fold(character.encode_utf8(&mut [0; 4])) == folded)
    {
        return Some(key.to_owned());
    }
    Some(format!("{buffer}{key}"))
}

pub(crate) fn find_match<T, Label: AsRef<str>>(
    mut items: impl Iterator<Item = T> + Clone,
    label: impl Fn(&T) -> Label,
    query: &str,
) -> Option<T> {
    let trimmed = |item: &T| String::from(JsString::from(label(item).as_ref()).trim());
    let decomposed = String::from(JsString::from(query).normalize("NFD"));
    if decomposed
        .chars()
        .any(|character| is_mark(character) || unstroked(character).is_some())
    {
        let exact = exact_fold(query);
        if let Some(item) = items
            .clone()
            .find(|item| exact_fold(&trimmed(item)).starts_with(&exact))
        {
            return Some(item);
        }
    }
    let folded = fold(query);
    if folded.is_empty() {
        return None;
    }
    items.find(|item| fold(&trimmed(item)).starts_with(&folded))
}
