//! `epigraph`: procedural dead-civilization archaeology, diachronic conlang,
//! and weathered tablet reconstruction engine in pure Rust.

#![forbid(unsafe_code)]

pub mod artifacts;
pub mod cli;
pub mod decoder;
pub mod history;
pub mod json;
pub mod phonology;
pub mod rng;
pub mod script;

use artifacts::{generate_artifacts, to_surface, Artifact, SurfaceArtifact};
use history::{simulate_history, CivilizationHistory};
use phonology::{generate_evolution, LanguageEvolution};
use rng::Rng;

/// Default simulated civilization span in years.
pub const DEFAULT_YEARS: u32 = 800;
/// Default physical taphonomic damage fraction (`0.0..=1.0`).
pub const DEFAULT_DAMAGE: f64 = 0.25;
/// Minimum supported civilization span in years.
pub const MIN_YEARS: u32 = 200;
/// Maximum supported civilization span in years.
pub const MAX_YEARS: u32 = 5000;

/// Parameters controlling procedural excavation generation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteConfig {
    /// Deterministic 64-bit world seed.
    pub seed: u64,
    /// Civilization duration in years (`200..=5000`).
    pub years: u32,
    /// Physical erosion/damage fraction (`0.0..=1.0`).
    pub damage: f64,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            seed: 2026,
            years: DEFAULT_YEARS,
            damage: DEFAULT_DAMAGE,
        }
    }
}

/// Complete procedurally generated archaeological excavation site.
#[derive(Debug, Clone)]
pub struct ExcavationSite {
    /// Generation configuration.
    pub config: SiteConfig,
    /// Ground-truth diachronic language evolution (hidden from no-peek solver).
    pub evolution: LanguageEvolution,
    /// Six-stratum civilization history and eclipse record.
    pub history: CivilizationHistory,
    /// Excavated artifacts across all six strata.
    pub artifacts: Vec<Artifact>,
}

impl ExcavationSite {
    /// Looks up an artifact by shard ID (case-insensitive, e.g., `EP-005`).
    pub fn find_artifact(&self, shard_id: &str) -> Option<&Artifact> {
        let needle = shard_id.trim().to_ascii_uppercase();
        self.artifacts.iter().find(|a| a.id == needle)
    }

    /// Returns strictly stripped surface-only projections for no-peek analysis.
    pub fn surface_artifacts(&self) -> Vec<SurfaceArtifact> {
        self.artifacts.iter().map(to_surface).collect()
    }
}

/// Deterministically synthesizes an entire vanished civilization and its excavated tablets.
pub fn excavate(config: SiteConfig) -> ExcavationSite {
    let clamped_years = config.years.clamp(MIN_YEARS, MAX_YEARS);
    let clamped_damage = if config.damage.is_finite() {
        config.damage.clamp(0.0, 1.0)
    } else {
        DEFAULT_DAMAGE
    };
    let clean_config = SiteConfig {
        seed: config.seed,
        years: clamped_years,
        damage: clamped_damage,
    };

    let root = Rng::new(clean_config.seed);
    let mut lang_rng = root.derive(0x4C41_4E47);
    let evolution = generate_evolution(&mut lang_rng);

    let mut hist_rng = root.derive(0x4849_5354);
    let history = simulate_history(&mut hist_rng, clean_config.years, &evolution);

    let mut art_rng = root.derive(0x4152_5449);
    let artifacts = generate_artifacts(
        clean_config.seed,
        &mut art_rng,
        clean_config.damage,
        &evolution,
        &history,
    );

    ExcavationSite {
        config: clean_config,
        evolution,
        history,
        artifacts,
    }
}
