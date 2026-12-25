//! Only synthetic results. A path is checked by extension, never opened.
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Photo,
    Camera,
    Manual,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Stage {
    Ready,
    Reading(u8),
    Complete(String),
}

pub fn file_id(paths: &[PathBuf]) -> Result<&'static str, &'static str> {
    let [path] = paths else {
        return Err("Choose one image at a time.");
    };
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default();
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "webp" => Ok("1042"),
        _ => Err("Use a JPG, PNG or WebP file."),
    }
}

pub fn manual_id(input: &str) -> Result<&str, &'static str> {
    let id = input.trim();
    if id.len() == 4 && id.bytes().all(|c| c.is_ascii_digit()) {
        Ok(id)
    } else {
        Err("Enter four digits, for example 1042.")
    }
}

#[cfg(test)]
mod tests {
    use super::{file_id, manual_id};

    #[test]
    fn accepts_one_image_name_without_reading_it() {
        assert_eq!(file_id(&["夕暮れ.PNG".into()]), Ok("1042"));
        assert!(file_id(&[]).is_err());
        assert!(file_id(&["a.png".into(), "b.jpg".into()]).is_err());
        assert!(file_id(&["photo.jpg.txt".into()]).is_err());
    }

    #[test]
    fn manual_entry_preserves_leading_zeroes() {
        assert_eq!(manual_id(" 0123 "), Ok("0123"));
        for value in ["", "123", "12a4", "12345", "１２３４"] {
            assert!(manual_id(value).is_err());
        }
    }
}
