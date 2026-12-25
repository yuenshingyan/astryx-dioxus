use std::collections::HashSet;

pub(super) struct Words {
    pub text: String,
    pub order: u64,
}

pub(super) fn join_repeat<'a>(incoming: &mut Words, existing: impl Iterator<Item = &'a mut Words>) {
    let repeats = existing
        .filter(|words| words.text == incoming.text)
        .collect::<Vec<_>>();
    if let Some(first) = repeats.iter().map(|words| words.order).min() {
        incoming.order = incoming.order.min(first);
        // Either holder may withdraw without changing the place of the surviving words.
        for words in repeats {
            words.order = incoming.order;
        }
    }
}

pub(super) fn joined<'a>(words: impl Iterator<Item = &'a Words>) -> String {
    let mut words = words.collect::<Vec<_>>();
    words.sort_unstable_by_key(|words| words.order);
    let mut seen = HashSet::new();
    words
        .into_iter()
        .map(|words| words.text.as_str())
        .filter(|text| seen.insert(*text))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{Words, join_repeat, joined};

    fn words(text: &str, order: u64) -> Words {
        Words {
            text: text.to_owned(),
            order,
        }
    }

    #[test]
    fn repeats_join_once_and_survive_withdrawal_in_the_original_position() {
        let mut batch = vec![words("Loading", 1), words("Three results", 2)];
        let mut repeat = words("Loading", 3);
        join_repeat(&mut repeat, batch.iter_mut());
        batch.push(repeat);
        assert_eq!(joined(batch.iter()), "Loading Three results");
        batch.remove(0);
        assert_eq!(joined(batch.iter()), "Loading Three results");
    }

    #[test]
    fn a_forwarded_repeat_preserves_its_earlier_order() {
        let mut batch = [words("Retry", 3), words("Saved", 4)];
        let mut forwarded = words("Saved", 1);
        join_repeat(&mut forwarded, batch.iter_mut());
        assert_eq!(joined(batch.iter()), "Saved Retry");
    }
}
