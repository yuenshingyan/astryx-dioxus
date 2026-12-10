use std::future::Future;
use std::pin::Pin;

use dioxus::html::FileData;
use dioxus::prelude::*;

use crate::i18n::use_message;

/// A controlled FileInput's selection and required change handler.
#[derive(Clone, PartialEq)]
pub enum FileInputSelection {
    /// Select one file; removal reports `None`.
    Single {
        /// Caller-owned file.
        value: Option<FileData>,
        /// Reports selection and removal.
        on_change: EventHandler<Option<FileData>>,
    },
    /// Select multiple files; removal reports an empty vector.
    Multiple {
        /// Caller-owned files.
        value: Vec<FileData>,
        /// Reports selection and removal.
        on_change: EventHandler<Vec<FileData>>,
    },
}

/// Caller-owned asynchronous action for a selection or removal (empty vector).
/// Single-file controls pass at most one handle. FileInput only manages pending UI.
pub type FileInputChangeAction = Callback<Vec<FileData>, Pin<Box<dyn Future<Output = ()>>>>;

impl FileInputSelection {
    pub(super) fn files(&self) -> &[FileData] {
        match self {
            Self::Single { value, .. } => value.as_slice(),
            Self::Multiple { value, .. } => value,
        }
    }

    pub(super) fn report(&self, files: &[FileData]) {
        match self {
            Self::Single { on_change, .. } => on_change.call(files.first().cloned()),
            Self::Multiple { on_change, .. } => on_change.call(files.to_vec()),
        }
    }
}

pub(super) fn validate_files(
    mut files: Vec<FileData>,
    accept: Option<&str>,
    max_size: Option<u64>,
    max_files: Option<usize>,
    is_multiple: bool,
) -> (Vec<FileData>, Vec<String>) {
    let mut errors = Vec::new();
    let accepted_types = accept
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    if !accepted_types.is_empty() {
        files.retain(|file| {
            let name = file.name().to_ascii_lowercase();
            let mime = file.content_type().unwrap_or_default().to_ascii_lowercase();
            let matches = accepted_types.iter().any(|entry| {
                if entry.starts_with('.') {
                    name.ends_with(entry)
                } else if let Some(prefix) = entry.strip_suffix('*').filter(|s| s.ends_with('/')) {
                    mime.starts_with(prefix)
                } else {
                    mime == *entry
                }
            });
            if !matches {
                errors.push(
                    use_message(
                        "@astryx.fileInput.errorInvalidType",
                        "{fileName} is not an accepted file type.",
                    )
                    .replace("{fileName}", &file.name()),
                );
            }
            matches
        });
    }
    if let Some(max_size) = max_size {
        files.retain(|file| {
            if file.size() <= max_size {
                return true;
            }
            errors.push(
                use_message(
                    "@astryx.fileInput.errorMaxSize",
                    "{fileName} exceeds the maximum file size of {maxSize}.",
                )
                .replace("{maxSize}", &format_size(max_size))
                .replace("{fileName}", &file.name()),
            );
            false
        });
    }
    if !is_multiple {
        files.truncate(1);
    } else if let Some(max_files) = max_files
        && files.len() > max_files
    {
        errors.push(
            use_message(
                "@astryx.fileInput.errorMaxFiles",
                "Choose at most {maxFiles} files.",
            )
            .replace("{maxFiles}", &max_files.to_string()),
        );
        files.truncate(max_files);
    }
    (files, errors)
}

fn format_size(size: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * KIB;
    let (key, fallback, amount) = if size < KIB {
        (
            "@astryx.fileInput.fileSize.bytes",
            "{size} bytes",
            size.to_string(),
        )
    } else if size < MIB {
        (
            "@astryx.fileInput.fileSize.kilobytes",
            "{size} KB",
            (size as f64 / KIB as f64).to_string(),
        )
    } else {
        (
            "@astryx.fileInput.fileSize.megabytes",
            "{size} MB",
            (size as f64 / MIB as f64).to_string(),
        )
    };
    use_message(key, fallback).replace("{size}", &amount)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::html::FileData;
    use dioxus::prelude::*;

    use super::FileInputSelection;

    #[test]
    fn controlled_removal_reports_none_for_single_and_empty_vector_for_multiple() {
        let mut dom = VirtualDom::new(|| {
            let single_calls = Rc::new(Cell::new(0));
            let multiple_calls = Rc::new(Cell::new(0));
            let single = FileInputSelection::Single {
                value: None,
                on_change: Callback::new({
                    let calls = single_calls.clone();
                    move |value: Option<FileData>| {
                        assert!(value.is_none());
                        calls.set(calls.get() + 1);
                    }
                }),
            };
            let multiple = FileInputSelection::Multiple {
                value: Vec::new(),
                on_change: Callback::new({
                    let calls = multiple_calls.clone();
                    move |value: Vec<FileData>| {
                        assert!(value.is_empty());
                        calls.set(calls.get() + 1);
                    }
                }),
            };
            assert!(single.files().is_empty());
            assert!(multiple.files().is_empty());
            single.report(&[]);
            multiple.report(&[]);
            assert_eq!(single_calls.get(), 1);
            assert_eq!(multiple_calls.get(), 1);
            rsx! {}
        });
        dom.rebuild_in_place();
    }
}
