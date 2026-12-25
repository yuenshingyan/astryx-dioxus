use std::str::CharIndices;

/// Converts monotonically increasing native RegExp offsets without repeatedly
/// encoding prefixes or allocating a full index table.
pub(super) struct Utf16Cursor<'a> {
    chars: CharIndices<'a>,
    utf16: usize,
    byte: usize,
}

impl<'a> Utf16Cursor<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            chars: text.char_indices(),
            utf16: 0,
            byte: 0,
        }
    }

    pub(super) fn byte_index(&mut self, index: usize) -> Option<usize> {
        if index < self.utf16 {
            return None;
        }
        while self.utf16 < index {
            let (byte, ch) = self.chars.next()?;
            self.utf16 += ch.len_utf16();
            self.byte = byte + ch.len_utf8();
        }
        (index == self.utf16).then_some(self.byte)
    }
}

#[cfg(test)]
mod tests {
    use super::Utf16Cursor;

    #[test]
    fn bmp_and_astral_scalars_map_to_actual_utf8_boundaries() {
        let mut cursor = Utf16Cursor::new("é😀z");
        assert_eq!(cursor.byte_index(0), Some(0));
        assert_eq!(cursor.byte_index(1), Some(2));
        assert_eq!(cursor.byte_index(2), None);
        assert_eq!(cursor.byte_index(3), Some(6));
        assert_eq!(cursor.byte_index(4), Some(7));
        assert_eq!(cursor.byte_index(5), None);
    }

    #[test]
    fn skipped_matches_do_not_require_rewinding_or_reencoding_prefixes() {
        let mut cursor = Utf16Cursor::new("a😀b界");
        assert_eq!(cursor.byte_index(2), None);
        assert_eq!(cursor.byte_index(3), Some(5));
        assert_eq!(cursor.byte_index(4), Some(6));
        assert_eq!(cursor.byte_index(5), Some(9));
        assert_eq!(cursor.byte_index(3), None);
    }

    #[test]
    fn empty_text_has_only_its_zero_boundary() {
        let mut cursor = Utf16Cursor::new("");
        assert_eq!(cursor.byte_index(0), Some(0));
        assert_eq!(cursor.byte_index(1), None);
    }
}
