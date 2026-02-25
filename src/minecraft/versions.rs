use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize};
use reqwest::blocking::Client;

const MANIFEST_URL: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest.json";

#[derive(Debug, Clone)]
pub enum ModLoader {
    Vanilla,
    Forge,
    Fabric,
    NeoForge,
}

#[derive(Debug, Deserialize)]
struct VersionManifest {
    versions: Vec<VersionEntry>,
}

#[derive(Debug, Deserialize)]
struct VersionEntry {
    id: String,
    url: String,
}

#[derive(Debug, Deserialize)]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "mainClass")]
    pub main_class: String,
    pub libraries: Vec<Library>,
    pub assets: String,
}

#[derive(Debug, Deserialize)]
pub struct Library {
    pub name: String,
    pub downloads: LibraryDownloads,
}

#[derive(Debug, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<Artifact>,
}

#[derive(Debug, Deserialize)]
pub struct Artifact {
    pub path: String,
    pub url: String,
}

pub struct VersionResolver {
    client: Client,
    base_dir: PathBuf,
}

impl VersionResolver {

    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            client: Client::new(),
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    pub fn resolve(&self, version: &str) -> Result<VersionJson, String> {
        let manifest = self.fetch_manifest()?;

        let entry = manifest
            .versions
            .into_iter()
            .find(|v| v.id == version)
            .ok_or("Version not found in manifest")?;

        let response = self.client
            .get(&entry.url)
            .send()
            .map_err(|e| e.to_string())?;

        let version_json: VersionJson = response
            .json()
            .map_err(|e| e.to_string())?;

        Ok(version_json)
    }

    fn fetch_manifest(&self) -> Result<VersionManifest, String> {
        let response = self.client
            .get(MANIFEST_URL)
            .send()
            .map_err(|e| e.to_string())?;

        let manifest: VersionManifest = response
            .json()
            .map_err(|e| e.to_string())?;

        Ok(manifest)
    }

    pub fn download_libraries(&self, version_json: &VersionJson) -> Result<(), String> {

        for lib in &version_json.libraries {

            if let Some(artifact) = &lib.downloads.artifact {

                let target_path = self.base_dir.join(&artifact.path);

                if target_path.exists() {
                    continue;
                }

                if let Some(parent) = target_path.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }

                let bytes = self.client
                    .get(&artifact.url)
                    .send()
                    .map_err(|e| e.to_string())?
                    .bytes()
                    .map_err(|e| e.to_string())?;

                fs::write(target_path, bytes).map_err(|e| e.to_string())?;
            }
        }

        Ok(())
    }

    pub fn build_classpath(&self, version_json: &VersionJson) -> String {
        let mut entries = Vec::new();

        for lib in &version_json.libraries {
            if let Some(artifact) = &lib.downloads.artifact {
                let path = self.base_dir.join(&artifact.path);
                entries.push(path.to_string_lossy().to_string());
            }
        }

        entries.join(if cfg!(windows) { ";" } else { ":" })
    }
}