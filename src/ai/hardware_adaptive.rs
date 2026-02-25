/// Hardware capability class
#[derive(Debug, Clone)]
pub enum HardwareClass {
    LowEnd,
    MidRange,
    HighEnd,
    Unknown,
}

/// Runtime tuning suggestion
#[derive(Debug, Clone)]
pub struct HardwarePolicy {
    pub recommended_memory_mb: u32,
    pub thread_multiplier: f64,
    pub gc_tuning_hint: String,
}

/// Hardware telemetry snapshot
pub struct HardwareSnapshot {
    pub cpu_cores: u32,
    pub total_memory_mb: u32,
    pub gpu_vram_mb: Option<u32>,
    pub cpu_usage: f64,
    pub memory_usage: f64,
}

pub struct HardwareAdaptiveEngine;

impl HardwareAdaptiveEngine {

    pub fn classify(snapshot: &HardwareSnapshot) -> HardwareClass {

        if snapshot.total_memory_mb < 4096 {
            return HardwareClass::LowEnd;
        }

        if snapshot.total_memory_mb < 8192 {
            return HardwareClass::MidRange;
        }

        HardwareClass::HighEnd
    }

    pub fn generate_policy(snapshot: &HardwareSnapshot) -> HardwarePolicy {

        let hw_class = Self::classify(snapshot);

        match hw_class {

            HardwareClass::LowEnd => HardwarePolicy {
                recommended_memory_mb: 1024,
                thread_multiplier: 0.75,
                gc_tuning_hint: "-XX:+UseSerialGC".into(),
            },

            HardwareClass::MidRange => HardwarePolicy {
                recommended_memory_mb: 2048,
                thread_multiplier: 1.0,
                gc_tuning_hint: "-XX:+UseG1GC".into(),
            },

            HardwareClass::HighEnd => HardwarePolicy {
                recommended_memory_mb: 4096,
                thread_multiplier: 1.5,
                gc_tuning_hint: "-XX:+UseZGC".into(),
            },

            HardwareClass::Unknown => HardwarePolicy {
                recommended_memory_mb: 2048,
                thread_multiplier: 1.0,
                gc_tuning_hint: "-XX:+UseG1GC".into(),
            },
        }
    }
}