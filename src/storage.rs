use anyhow::{Ok, Result};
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
            .ok_or_else(|| anyhow::anyhow!("Counld not find home directory"))?;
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

        let content = fs::read_to_string(&path)?;
        let data: AppData = serde_json::from_str(&content).unwrap_or_default();
        Ok(data)
    }

    pub fn save(&self, data: &AppData) -> Result<()> {
        let path = self.data_file_path();
        let content = serde_json::to_string_pretty(data)?;
        fs::write(&path, content)?;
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

    // pub fn data_dir(&self) -> &PathBuf {
    //     &self.data_dir
    // }
}
