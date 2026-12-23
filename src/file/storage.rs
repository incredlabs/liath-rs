use std::path::{Path, PathBuf};
use std::fs;
use anyhow::Result;
use uuid::Uuid;

pub struct FileStorage {
    base_path: PathBuf,
}

impl FileStorage {
    pub fn new<P: AsRef<Path>>(base_path: P) -> Result<Self> {
        let base_path = base_path.as_ref().to_path_buf();
        fs::create_dir_all(&base_path)?;
        Ok(Self { base_path })
    }

    pub fn store(&self, content: &[u8]) -> Result<String> {
        let file_id = Uuid::new_v4().to_string();
        let file_path = self.base_path.join(&file_id);
        fs::write(file_path, content)?;
        Ok(file_id)
    }

    pub fn retrieve(&self, file_id: &str) -> Result<Vec<u8>> {
        let file_path = self.path_for(file_id)?;
        Ok(fs::read(file_path)?)
    }

    pub fn delete(&self, file_id: &str) -> Result<()> {
        let file_path = self.path_for(file_id)?;
        fs::remove_file(file_path)?;
        Ok(())
    }

    /// Map a file id to its path. Ids are the UUIDs `store` hands out; anything
    /// else is rejected so the path always stays inside `base_path`.
    fn path_for(&self, file_id: &str) -> Result<PathBuf> {
        let id = Uuid::try_parse(file_id)
            .map_err(|_| anyhow::anyhow!("Invalid file id"))?;
        Ok(self.base_path.join(id.hyphenated().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn store_retrieve_delete_round_trip() {
        let dir = TempDir::new().unwrap();
        let storage = FileStorage::new(dir.path()).unwrap();
        let id = storage.store(b"hello").unwrap();
        assert_eq!(storage.retrieve(&id).unwrap(), b"hello");
        storage.delete(&id).unwrap();
        assert!(storage.retrieve(&id).is_err());
    }

    #[test]
    fn rejects_ids_that_are_not_uuids() {
        let dir = TempDir::new().unwrap();
        let base = dir.path().join("files");
        let storage = FileStorage::new(&base).unwrap();
        fs::write(dir.path().join("outside.txt"), b"x").unwrap();
        for id in ["../outside.txt", "/etc/hostname", "", "a/b", ".."] {
            assert!(storage.retrieve(id).is_err(), "{id:?} should be rejected");
            assert!(storage.delete(id).is_err(), "{id:?} should be rejected");
        }
        assert!(dir.path().join("outside.txt").exists());
    }
}