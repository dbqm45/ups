use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use ups_ports::{BlobPath, BlobStore, FileProtection, PortError, PortResult};

/// In-memory blob store. Remembers the protection class of every write so tests can check that
/// files land in the class required by spec §5.1.
#[derive(Debug, Default)]
pub struct MemoryBlobStore {
    blobs: Mutex<BTreeMap<BlobPath, (Vec<u8>, FileProtection)>>,
}

impl MemoryBlobStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Protection class used by the last write of `path`.
    pub fn protection(&self, path: &BlobPath) -> Option<FileProtection> {
        self.lock().get(path).map(|(_, p)| *p)
    }

    /// Every stored blob, for tests that inspect the whole container (e.g. TA-06).
    pub fn snapshot(&self) -> BTreeMap<BlobPath, Vec<u8>> {
        self.lock()
            .iter()
            .map(|(k, (v, _))| (k.clone(), v.clone()))
            .collect()
    }

    /// Replaces the whole content, e.g. with an older snapshot to simulate a rollback (TA-40).
    pub fn restore(&self, blobs: BTreeMap<BlobPath, Vec<u8>>) {
        *self.lock() = blobs
            .into_iter()
            .map(|(k, v)| (k, (v, FileProtection::Complete)))
            .collect();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<BlobPath, (Vec<u8>, FileProtection)>> {
        self.blobs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl BlobStore for MemoryBlobStore {
    fn read(&self, path: &BlobPath) -> PortResult<Option<Vec<u8>>> {
        Ok(self.lock().get(path).map(|(v, _)| v.clone()))
    }

    fn write_atomic(
        &self,
        path: &BlobPath,
        bytes: &[u8],
        protection: FileProtection,
    ) -> PortResult<()> {
        self.lock()
            .insert(path.clone(), (bytes.to_vec(), protection));
        Ok(())
    }

    fn list(&self, prefix: &str) -> PortResult<Vec<BlobPath>> {
        Ok(self
            .lock()
            .keys()
            .filter(|p| p.starts_with(prefix))
            .cloned()
            .collect())
    }

    fn delete(&self, path: &BlobPath) -> PortResult<()> {
        self.lock().remove(path);
        Ok(())
    }
}

/// Blob store in a directory on disk, with the same atomicity as the iOS adapter: write to a
/// temporary file in the target directory, `fsync`, rename over the target, `fsync` the
/// directory. File protection classes do not exist on Linux and are ignored.
#[derive(Debug)]
pub struct DirBlobStore {
    root: PathBuf,
    counter: AtomicU64,
}

/// Prefix of temporary files; never a valid [`BlobPath`] segment, so they never show in `list`.
const TEMP_PREFIX: &str = ".tmp-";

impl DirBlobStore {
    /// A store rooted at `root`, which is created if missing.
    pub fn new(root: impl Into<PathBuf>) -> PortResult<Self> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(storage)?;
        Ok(Self {
            root,
            counter: AtomicU64::new(0),
        })
    }

    fn full_path(&self, path: &BlobPath) -> PathBuf {
        path.as_str()
            .split('/')
            .fold(self.root.clone(), |acc, segment| acc.join(segment))
    }

    fn collect(&self, dir: &Path, rel: &str, out: &mut Vec<BlobPath>) -> PortResult<()> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(storage(e)),
        };
        for entry in entries {
            let entry = entry.map_err(storage)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(TEMP_PREFIX) {
                continue;
            }
            let child = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            if entry.file_type().map_err(storage)?.is_dir() {
                self.collect(&entry.path(), &child, out)?;
            } else if let Ok(path) = BlobPath::new(child) {
                out.push(path);
            }
        }
        Ok(())
    }
}

impl BlobStore for DirBlobStore {
    fn read(&self, path: &BlobPath) -> PortResult<Option<Vec<u8>>> {
        match fs::read(self.full_path(path)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(storage(e)),
        }
    }

    fn write_atomic(
        &self,
        path: &BlobPath,
        bytes: &[u8],
        _protection: FileProtection,
    ) -> PortResult<()> {
        let target = self.full_path(path);
        let dir = target
            .parent()
            .ok_or_else(|| PortError::Storage("blob path has no parent".into()))?;
        fs::create_dir_all(dir).map_err(storage)?;

        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!("{TEMP_PREFIX}{}-{n}", std::process::id()));
        let result = (|| {
            let mut file = File::create(&temp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            fs::rename(&temp, &target)?;
            File::open(dir)?.sync_all()
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(storage)
    }

    fn list(&self, prefix: &str) -> PortResult<Vec<BlobPath>> {
        let mut all = Vec::new();
        self.collect(&self.root, "", &mut all)?;
        all.retain(|p| p.starts_with(prefix));
        all.sort();
        Ok(all)
    }

    fn delete(&self, path: &BlobPath) -> PortResult<()> {
        match fs::remove_file(self.full_path(path)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(storage(e)),
        }
    }
}

fn storage(e: std::io::Error) -> PortError {
    PortError::Storage(e.kind().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> BlobPath {
        BlobPath::new(s).unwrap()
    }

    /// The contract every `BlobStore` must satisfy; run against both doubles.
    fn contract(store: &dyn BlobStore) {
        assert_eq!(store.read(&p("vault.hdr")).unwrap(), None);

        store
            .write_atomic(&p("vault.hdr"), b"v1", FileProtection::Complete)
            .unwrap();
        store
            .write_atomic(&p("vault.hdr"), b"v2", FileProtection::Complete)
            .unwrap();
        assert_eq!(store.read(&p("vault.hdr")).unwrap(), Some(b"v2".to_vec()));

        for id in ["b", "a"] {
            store
                .write_atomic(
                    &p(&format!("records/{id}.rec")),
                    id.as_bytes(),
                    FileProtection::Complete,
                )
                .unwrap();
        }
        store
            .write_atomic(
                &p("dbar.state"),
                b"s",
                FileProtection::UntilFirstUserAuthentication,
            )
            .unwrap();
        assert_eq!(
            store.list("records/").unwrap(),
            vec![p("records/a.rec"), p("records/b.rec")]
        );
        assert_eq!(store.list("").unwrap().len(), 4);

        store.delete(&p("records/a.rec")).unwrap();
        store.delete(&p("records/a.rec")).unwrap();
        assert_eq!(store.list("records/").unwrap(), vec![p("records/b.rec")]);
    }

    #[test]
    fn memory_store_meets_the_contract_and_records_protection() {
        let store = MemoryBlobStore::new();
        contract(&store);
        assert_eq!(
            store.protection(&p("dbar.state")),
            Some(FileProtection::UntilFirstUserAuthentication)
        );
    }

    #[test]
    fn memory_store_can_roll_back_to_a_snapshot() {
        let store = MemoryBlobStore::new();
        store
            .write_atomic(&p("vault.hdr"), b"old", FileProtection::Complete)
            .unwrap();
        let old = store.snapshot();
        store
            .write_atomic(&p("vault.hdr"), b"new", FileProtection::Complete)
            .unwrap();
        store.restore(old);
        assert_eq!(store.read(&p("vault.hdr")).unwrap(), Some(b"old".to_vec()));
    }

    #[test]
    fn dir_store_meets_the_contract_and_leaves_no_temp_files() {
        let root =
            std::env::temp_dir().join(format!("ups-testkit-{}-{}", std::process::id(), line!()));
        let _ = fs::remove_dir_all(&root);
        let store = DirBlobStore::new(&root).unwrap();
        contract(&store);

        let leftovers: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .chain(fs::read_dir(root.join("records")).unwrap())
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().starts_with(TEMP_PREFIX))
            .collect();
        assert!(leftovers.is_empty());
        fs::remove_dir_all(&root).unwrap();
    }
}
