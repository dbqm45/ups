use crate::PortResult;

/// iOS data protection class of a file (spec §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileProtection {
    /// `NSFileProtectionComplete`: unreadable while the device is locked. Vault header, records,
    /// registry, audit log, backup package.
    Complete,
    /// `NSFileProtectionCompleteUntilFirstUserAuthentication`: usable in the background after the
    /// first unlock. DBAR state and the relay queue.
    UntilFirstUserAuthentication,
}

/// Relative path of a blob inside the vault directory (`<App Group container>/ups/`).
///
/// Only lowercase ASCII letters, digits, `.`, `_`, `-` and `/` separators are accepted; empty
/// segments, `.` and `..` are rejected, so a path can never leave the vault directory.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobPath(String);

impl BlobPath {
    /// Validates and wraps a relative path such as `records/0a1b.rec`.
    pub fn new(path: impl Into<String>) -> PortResult<Self> {
        let path = path.into();
        let valid_segment = |s: &str| {
            !s.is_empty()
                && s != "."
                && s != ".."
                && s.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
                })
        };
        if path.split('/').all(valid_segment) {
            Ok(Self(path))
        } else {
            Err(crate::PortError::Storage(format!(
                "invalid blob path: {path:?}"
            )))
        }
    }

    /// The path as a string with `/` separators.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this path starts with `prefix` (plain string prefix, e.g. `records/`).
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.0.starts_with(prefix)
    }
}

impl std::fmt::Display for BlobPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Persistent storage port (spec §7.3, `BlobStore`). Synchronous, as in the spec: calls are
/// short and local.
///
/// The iOS adapter writes into the App Group container through a temporary file and an atomic
/// rename, under a file lock shared by the app and the passkey extension, with files excluded
/// from backups (spec §2.4 rule 5, §5.1).
pub trait BlobStore: Send + Sync {
    /// Reads a blob; `Ok(None)` if it does not exist.
    fn read(&self, path: &BlobPath) -> PortResult<Option<Vec<u8>>>;

    /// Replaces a blob atomically: readers see either the old or the new content, never a mix.
    fn write_atomic(
        &self,
        path: &BlobPath,
        bytes: &[u8],
        protection: FileProtection,
    ) -> PortResult<()>;

    /// Paths of all blobs whose path starts with `prefix`, sorted.
    fn list(&self, prefix: &str) -> PortResult<Vec<BlobPath>>;

    /// Deletes a blob; deleting a missing blob succeeds.
    fn delete(&self, path: &BlobPath) -> PortResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_vault_layout_paths() {
        for p in [
            "vault.hdr",
            "records/0a1b2c.rec",
            "registry.log",
            "dbar.state",
        ] {
            assert_eq!(BlobPath::new(p).unwrap().as_str(), p);
        }
    }

    #[test]
    fn rejects_paths_that_could_escape_or_are_ambiguous() {
        for p in [
            "",
            "/abs",
            "a//b",
            "../x",
            "records/../vault.hdr",
            ".",
            "a/",
            "Upper",
            "sp ace",
            "a\\b",
        ] {
            assert!(BlobPath::new(p).is_err(), "{p:?} must be rejected");
        }
    }
}
