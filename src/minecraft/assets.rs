use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use reqwest::blocking::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AssetIndexJson {
    objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Deserialize)]
struct AssetObject {
    hash: String,
    size: u64,
}

pub struct AssetResolver {
    client: Client,
    assets_dir: PathBuf,
}

impl AssetResolver {

    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            client: Client::new(),
            assets_dir: base_dir.as_ref().join("assets"),
        }
    }

    /// Resolve and download asset index
    pub fn resolve_assets(
        &self,
        asset_index_url: &str,
    ) -> Result<(), String> {

        let response = self.client
            .get(asset_index_url)
            .send()
            .map_err(|e| e.to_string())?;

        let index: AssetIndexJson = response
            .json()
            .map_err(|e| e.to_string())?;

        for (name, object) in index.objects {

            let sub_path = &object.hash[0..2];

            let target_path = self.assets_dir
                .join("objects")
                .join(sub_path)
                .join(&object.hash);

            if target_path.exists() {
                continue;
            }

            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }

            let url = format!(
                "https://resources.download.minecraft.net/{}/{}",
                sub_path,
                object.hash
            );

            let bytes = self.client
                .get(&url)
                .send()
                .map_err(|e| e.to_string())?
                .bytes()
                .map_err(|e| e.to_string())?;

            fs::write(&target_path, bytes).map_err(|e| e.to_string())?;
        }

        Ok(())
    }
}