use std::collections::{HashMap, HashSet};

/// Mod dependency descriptor
#[derive(Clone)]
pub struct ModDescriptor {
    pub name: String,
    pub version: String,
    pub dependencies: Vec<String>,
    pub libraries: Vec<String>,
}

/// Conflict analysis result
pub struct ConflictReport {
    pub conflicts: Vec<String>,
    pub warnings: Vec<String>,
    pub safe: bool,
}

/// AI Mod Conflict Analyzer
pub struct ModConflictAnalyzer;

impl ModConflictAnalyzer {

    /// Detect dependency conflicts
    pub fn analyze(mods: &[ModDescriptor]) -> ConflictReport {

        let mut name_set: HashSet<String> = HashSet::new();
        let mut library_map: HashMap<String, usize> = HashMap::new();

        let mut conflicts = Vec::new();
        let mut warnings = Vec::new();

        for m in mods {

            // Duplicate mod detection
            if !name_set.insert(m.name.clone()) {
                conflicts.push(format!("Duplicate mod detected: {}", m.name));
            }

            // Library collision detection
            for lib in &m.libraries {
                let count = library_map.entry(lib.clone()).or_insert(0);
                *count += 1;

                if *count > 1 {
                    warnings.push(format!("Library conflict risk: {}", lib));
                }
            }
        }

        ConflictReport {
            safe: conflicts.is_empty(),
            conflicts,
            warnings,
        }
    }
}