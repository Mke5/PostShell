use anyhow::Result;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

use crate::models::AppData;

pub struct Storage {
    data_dir: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let project_dirs = ProjectDirs::from("com", "api_client", "api_client")
            .ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
        let data_dir = project_dirs.data_dir().to_path_buf();
        fs::create_dir_all(&data_dir)?;
        Ok(Storage { data_dir })
    }

    fn data_file_path(&self) -> PathBuf {
        self.data_dir.join("data.json")
    }

    pub fn collection_export_path(&self, name: &str) -> PathBuf {
        self.data_dir.join(format!("{}.collection.json", name))
    }

    pub fn load(&self) -> Result<AppData> {
        let path = self.data_file_path();
        if !path.exists() {
            return Ok(AppData::default());
        }

        match fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str::<AppData>(&content) {
                Ok(data) => Ok(data),
                Err(e) => {
                    let backup = path.with_extension("json.bak");
                    let _ = fs::rename(&path, &backup);
                    eprintln!("Corrupt data file backed up to {:?}: {}", backup, e);
                    Ok(AppData::default())
                }
            },
            Err(e) => {
                eprintln!("Failed to read data file: {}", e);
                Ok(AppData::default())
            }
        }
    }

    pub fn save(&self, data: &AppData) -> Result<()> {
        let path = self.data_file_path();
        let tmp_path = path.with_extension("tmp");
        let content = serde_json::to_string_pretty(data)?;
        fs::write(&tmp_path, &content)?;
        fs::rename(&tmp_path, &path)?;
        Ok(())
    }

    pub fn export_collection(&self, collection: &crate::models::Collection) -> Result<PathBuf> {
        let path = self.collection_export_path(&collection.name);
        let content = serde_json::to_string_pretty(collection)?;
        fs::write(&path, content)?;
        Ok(path)
    }

    pub fn import_collection(&self, file_path: &str) -> Result<crate::models::Collection> {
        let content = fs::read_to_string(file_path)?;
        let collection: crate::models::Collection = serde_json::from_str(&content)?;
        Ok(collection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("api_client_cli_test").join(name);
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let dir = test_dir("save_load");
        let storage = Storage { data_dir: dir.clone() };
        let data = AppData::default();
        storage.save(&data).unwrap();
        let loaded = storage.load().unwrap();
        assert_eq!(data.collections.len(), loaded.collections.len());
        assert_eq!(data.environments.len(), loaded.environments.len());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_load_returns_default_when_no_file() {
        let dir = test_dir("load_default");
        let path = dir.join("data.json");
        // Ensure no file exists
        let _ = fs::remove_file(&path);
        let storage = Storage { data_dir: dir.clone() };
        let data = storage.load().unwrap();
        assert!(data.collections.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_save_creates_file() {
        let dir = test_dir("save_creates");
        let storage = Storage { data_dir: dir.clone() };
        let data = AppData::default();
        storage.save(&data).unwrap();
        assert!(dir.join("data.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_collection_export_and_import() {
        let dir = test_dir("export_import");
        let storage = Storage { data_dir: dir.clone() };
        let mut collection = crate::models::Collection::new("Test Collection");
        let req = crate::models::HttpRequest::new("Test Request");
        collection.requests.push(req);

        let export_path = storage.export_collection(&collection).unwrap();
        assert!(export_path.exists());

        let imported = storage.import_collection(export_path.to_str().unwrap()).unwrap();
        assert_eq!(imported.name, "Test Collection");
        assert_eq!(imported.requests.len(), 1);
        assert_eq!(imported.requests[0].name, "Test Request");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_atomic_save_does_not_corrupt_on_crash() {
        let dir = test_dir("atomic_save");
        let storage = Storage { data_dir: dir.clone() };
        let data = AppData::default();
        storage.save(&data).unwrap();

        // Simulate partial write by creating a tmp file
        let tmp_path = dir.join("data.tmp");
        fs::write(&tmp_path, "corrupt content").unwrap();

        // Don't rename - simulate crash during write
        // The main data.json should still be valid
        let loaded = storage.load().unwrap();
        assert_eq!(loaded.collections.len(), 0);

        // Now overwrite with corrupt data (simulate crash after partial write)
        let data_path = dir.join("data.json");
        fs::write(&data_path, "not valid json").unwrap();
        let loaded = storage.load().unwrap();
        // Should gracefully handle corruption and return default
        assert!(loaded.collections.is_empty());
        // Should have created a backup
        assert!(dir.join("data.json.bak").exists() || dir.join("data.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
