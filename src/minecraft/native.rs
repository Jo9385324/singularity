use std::fs;
use std::path::{Path, PathBuf};
use std::collections::HashSet;

use zip::ZipArchive;
use std::fs::File;

/// Native Runtime Extractor
pub struct NativeExtractor {
    natives_dir: PathBuf,
    cache: HashSet<String>,
}

impl NativeExtractor {

    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            natives_dir: base_dir.as_ref().join("natives"),
            cache: HashSet::new(),
        }
    }

    /// Extract native jar archive
    pub fn extract_natives(&mut self, archive_path: &Path) -> Result<(), String> {

        let archive_file = File::open(archive_path)
            .map_err(|e| e.to_string())?;

        let mut archive = ZipArchive::new(archive_file)
            .map_err(|e| e.to_string())?;

        fs::create_dir_all(&self.natives_dir)
            .map_err(|e| e.to_string())?;

        for i in 0..archive.len() {

            let mut file = archive.by_index(i)
                .map_err(|e| e.to_string())?;

            let name = file.name().to_string();

            if !self.is_native_file(&name) {
                continue;
            }

            if self.cache.contains(&name) {
                continue;
            }

            let target_path = self.natives_dir.join(&name);

            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| e.to_string())?;
            }

            let mut output = File::create(&target_path)
                .map_err(|e| e.to_string())?;

            std::io::copy(&mut file, &mut output)
                .map_err(|e| e.to_string())?;

            self.cache.insert(name);
        }

        Ok(())
    }

    fn is_native_file(&self, path: &str) -> bool {
        path.contains("native") ||
            path.contains("natives") ||
            path.ends_with(".dll") ||
            path.ends_with(".so") ||
            path.ends_with(".dylib")
    }
}