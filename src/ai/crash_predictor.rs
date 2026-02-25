/// Runtime crash risk level
#[derive(Debug, Clone)]
pub enum CrashRiskLevel {
    Low,
    Medium,
    High,
}

/// Runtime telemetry snapshot
#[derive(Clone)]
pub struct RuntimeSnapshot {
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub error_count: u32,
    pub log_entropy: f64,
}

/// Crash prediction result
pub struct CrashPrediction {
    pub risk: CrashRiskLevel,
    pub probability: f64,
    pub recommendation: String,
}

/// Crash Predictor AI (heuristic model)
pub struct CrashPredictorAI;

impl CrashPredictorAI {

    /// Predict crash probability
    pub fn predict(snapshot: &RuntimeSnapshot) -> CrashPrediction {

        let mut score =
            snapshot.cpu_usage * 0.4 +
                snapshot.memory_usage * 0.4 +
                (snapshot.error_count as f64) * 0.1 +
                snapshot.log_entropy * 0.1;

        if score > 1.0 {
            score = 1.0;
        }

        let risk = if score < 0.33 {
            CrashRiskLevel::Low
        } else if score < 0.66 {
            CrashRiskLevel::Medium
        } else {
            CrashRiskLevel::High
        };

        let recommendation = match risk {
            CrashRiskLevel::Low => "System stable".into(),
            CrashRiskLevel::Medium => "Reduce memory pressure".into(),
            CrashRiskLevel::High => "Restart runtime recommended".into(),
        };

        CrashPrediction {
            risk,
            probability: score,
            recommendation,
        }
    }
}