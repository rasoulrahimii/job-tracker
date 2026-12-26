//! Files kept with an application: the CV that was sent, a cover letter, an assignment.

use serde::{Deserialize, Serialize};

const MEGABYTE: u64 = 1024 * 1024;

/// The largest file that can be attached.
pub const MAX_BYTES: u64 = 20 * MEGABYTE;

/// How much the browser build holds in total. Its backup is a single JSON file, which has to stay small enough
/// for a browser to read back.
pub const MAX_BROWSER_BYTES: u64 = 200 * MEGABYTE;

const MAX_NAME: usize = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "server", derive(laravel::Enum))]
#[serde(rename_all = "snake_case")]
pub enum AttachmentKind {
    Cv,
    CoverLetter,
    Assignment,
    #[default]
    Other,
}

impl AttachmentKind {
    pub const ALL: [AttachmentKind; 4] = [
        AttachmentKind::Cv,
        AttachmentKind::CoverLetter,
        AttachmentKind::Assignment,
        AttachmentKind::Other,
    ];

    pub fn key(self) -> &'static str {
        match self {
            AttachmentKind::Cv => "cv",
            AttachmentKind::CoverLetter => "cover_letter",
            AttachmentKind::Assignment => "assignment",
            AttachmentKind::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Option<AttachmentKind> {
        AttachmentKind::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// What a file most likely is, going by the words in its name.
    pub fn guess(name: &str) -> AttachmentKind {
        let name = name.to_lowercase();
        let has = |words: &[&str]| {
            name.split(|character: char| !character.is_alphanumeric())
                .any(|word| words.contains(&word))
        };

        if has(&["cover", "coverletter", "motivation"]) {
            AttachmentKind::CoverLetter
        } else if has(&["cv", "resume", "résumé", "curriculum"]) {
            AttachmentKind::Cv
        } else if has(&["assignment", "assessment", "challenge", "task", "homework", "exercise"]) {
            AttachmentKind::Assignment
        } else {
            AttachmentKind::Other
        }
    }
}

/// A file's name without any folders or control characters, shortened if needed but keeping its extension.
pub fn clean_name(name: &str) -> String {
    let name: String = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    let name = name.trim();

    if name.is_empty() {
        return "file".to_owned();
    }

    if name.chars().count() <= MAX_NAME {
        return name.to_owned();
    }

    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| format!(".{extension}"))
        .filter(|extension| extension.chars().count() <= 10)
        .unwrap_or_default();
    let stem: String = name.chars().take(MAX_NAME - extension.chars().count()).collect();

    stem + &extension
}

/// The content type to open a file as. Only types that cannot run scripts are named: an attached web page or
/// SVG would otherwise run with the tracker's own access to the data.
fn viewable_type(name: &str) -> Option<&'static str> {
    let (_, extension) = name.rsplit_once('.')?;

    match extension.to_lowercase().as_str() {
        "pdf" => Some("application/pdf"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "txt" | "md" => Some("text/plain; charset=utf-8"),
        _ => None,
    }
}

/// Whether a browser can show the file itself. Anything else is downloaded.
pub fn is_viewable(name: &str) -> bool {
    viewable_type(name).is_some()
}

pub fn content_type(name: &str) -> &'static str {
    viewable_type(name).unwrap_or("application/octet-stream")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_files_name_suggests_what_it_is() {
        for (name, kind) in [
            ("Sam_Doe-CV-2026.pdf", AttachmentKind::Cv),
            ("resume.docx", AttachmentKind::Cv),
            ("Cover Letter - CV attached.pdf", AttachmentKind::CoverLetter),
            ("Backend challenge.zip", AttachmentKind::Assignment),
            ("cvs-receipt.pdf", AttachmentKind::Other),
        ] {
            assert_eq!(AttachmentKind::guess(name), kind, "{name}");
        }
    }

    #[test]
    fn names_lose_folders_and_keep_their_extension() {
        assert_eq!(clean_name("../../etc/cv.pdf"), "cv.pdf");
        assert_eq!(clean_name("C:\\Users\\sam\\cv.pdf"), "cv.pdf");
        assert_eq!(clean_name("a\r\nb.pdf"), "ab.pdf");
        assert_eq!(clean_name("  "), "file");

        let long = clean_name(&format!("{}.pdf", "é".repeat(400)));

        assert_eq!(long.chars().count(), MAX_NAME);
        assert!(long.ends_with(".pdf"));
    }

    #[test]
    fn files_that_could_run_scripts_are_never_opened() {
        assert!(is_viewable("CV.PDF"));

        for name in [
            "page.html",
            "logo.svg",
            "page.xhtml",
            "feed.xml",
            "cv.pdf.html",
            "README",
        ] {
            assert!(!is_viewable(name), "{name}");
            assert_eq!(content_type(name), "application/octet-stream");
        }
    }

    #[test]
    fn keys_match_what_is_stored_and_sent() {
        for kind in AttachmentKind::ALL {
            assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{}\"", kind.key()));
            assert_eq!(AttachmentKind::from_key(kind.key()), Some(kind));
        }
    }
}
