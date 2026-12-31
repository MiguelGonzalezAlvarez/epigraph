//! Inscribed archaeological artifacts, scribal copy chains, and monotonic physical taphonomy.

use crate::history::{CivilizationHistory, EclipseRecord};
use crate::phonology::{Dialect, Epoch, LanguageEvolution, PhonemeId, CORE_CONCEPTS};
use crate::rng::Rng;

/// Artifact inscription category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArtifactKind {
    /// Royal monument or treaty decree.
    Stele,
    /// Tribute / commodity tally using positional numerals.
    Ledger,
    /// Solar eclipse and seasonal harvest omen tablet.
    Almanac,
    /// Poetic verse, hymn, or ancestral proverb.
    Lament,
    /// Bilingual boundary stone pairing Coastal & Highland cognate forms.
    Colophon,
}

impl ArtifactKind {
    /// Human-readable label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stele => "Stele",
            Self::Ledger => "Ledger",
            Self::Almanac => "Almanac",
            Self::Lament => "Lament",
            Self::Colophon => "Colophon",
        }
    }

    /// Single-character stratigraphic map marker.
    pub fn marker(self) -> char {
        match self {
            Self::Stele => '◆',
            Self::Ledger => '▤',
            Self::Almanac => '◉',
            Self::Lament => '≋',
            Self::Colophon => '◫',
        }
    }
}

/// Physical stone or clay medium.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    /// Dark carved volcanic stone.
    Basalt,
    /// Pale sedimentary slab.
    Limestone,
    /// Kiln-baked reddish clay tablet.
    Terracotta,
    /// Warm layered river sandstone.
    Sandstone,
}

impl Material {
    /// Human-readable label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Basalt => "Basalt",
            Self::Limestone => "Limestone",
            Self::Terracotta => "Terracotta",
            Self::Sandstone => "Sandstone",
        }
    }
}

/// Physical damage mechanism affecting an inscribed glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    /// Gradual wind/water abrasion.
    Erosion,
    /// Flaked limestone/clay surface chip.
    Spalling,
    /// Soot and kiln fire blackening.
    Char,
    /// Structural crack splitting the tablet.
    Fracture,
}

impl DamageKind {
    /// Human-readable label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Erosion => "erosion",
            Self::Spalling => "spalling",
            Self::Char => "char",
            Self::Fracture => "fracture",
        }
    }

    /// Single-cell terminal lacuna symbol.
    pub fn glyph(self) -> char {
        match self {
            Self::Erosion => '░',
            Self::Spalling => '▒',
            Self::Char => '▓',
            Self::Fracture => '╳',
        }
    }
}

/// Record of an ancient scribal copying perturbation (prior to burial).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScribalEdit {
    /// Copy generation index (`1..=generations`).
    pub generation: u32,
    /// Category of copying mistake.
    pub kind: &'static str,
    /// Short scholarly description.
    pub detail: String,
}

/// A single phoneme position on a weathered stone surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphSlot {
    /// Legible preserved phoneme.
    Intact(PhonemeId),
    /// Illegible damaged position.
    Lacuna(DamageKind),
}

impl GlyphSlot {
    /// Returns `Some(id)` when legible or `None` when eroded.
    pub fn phoneme(self) -> Option<PhonemeId> {
        match self {
            Self::Intact(id) => Some(id),
            Self::Lacuna(_) => None,
        }
    }
}

/// One inscribed word after ancient scribal copying and modern taphonomy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceWord {
    /// Phoneme slots in reading order.
    pub slots: Vec<GlyphSlot>,
}

impl SurfaceWord {
    /// Renders an ASCII transliteration using `[?]` for each damaged slot.
    pub fn render_ascii(&self, inv: &crate::phonology::PhonemeInventory) -> String {
        let mut out = String::new();
        for slot in &self.slots {
            match slot {
                GlyphSlot::Intact(id) => out.push_str(inv.get(*id).ascii),
                GlyphSlot::Lacuna(_) => out.push('?'),
            }
        }
        out
    }
}

/// A weathered bilingual pair found on a `Colophon` boundary stone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColophonPair {
    /// Surface Coastal form (may contain lacunae).
    pub coastal: SurfaceWord,
    /// Surface Highland form (may contain lacunae).
    pub highland: SurfaceWord,
}

/// Full excavated artifact record (includes hidden ground truth for `--reveal` and grading).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// Stable excavation identifier (e.g., `EP-001`).
    pub id: String,
    /// Artifact genre.
    pub kind: ArtifactKind,
    /// Material medium.
    pub material: Material,
    /// Stratum index (`0` = deepest/oldest).
    pub stratum_index: usize,
    /// Roman-numeral stratum label.
    pub stratum_label: &'static str,
    /// Dominant linguistic epoch.
    pub epoch: Epoch,
    /// Primary dialect inscribed on the stone.
    pub dialect: Dialect,
    /// Local civilization year when originally drafted.
    pub year: u32,
    /// Calibrated carbon-14 BCE center date.
    pub c14_bce_center: u32,
    /// Carbon-14 uncertainty window (`±` years).
    pub c14_sigma_years: u32,
    /// Short scholarly catalog title.
    pub title: String,
    /// Auxiliary factual annotation (tribute tally or eclipse cycle note).
    pub marginalia: String,
    /// Number of ancient scribal copying generations before burial.
    pub copy_generations: u32,
    /// Recorded ancient scribal copy edits.
    pub scribal_edits: Vec<ScribalEdit>,
    /// Uncorrupted canonical dialect words prior to scribal copying.
    pub canonical_lines: Vec<Vec<Vec<PhonemeId>>>,
    /// Post-copy pre-burial words actually carved onto the monument (hidden unless `--reveal`).
    pub ground_truth_lines: Vec<Vec<Vec<PhonemeId>>>,
    /// Semantic glosses corresponding to `ground_truth_lines` (hidden unless `--reveal`).
    pub ground_truth_glosses: Vec<Vec<&'static str>>,
    /// Weathered surface lines visible on excavation.
    pub surface_lines: Vec<Vec<SurfaceWord>>,
    /// Weathered bilingual Coastal/Highland pairs (populated on `Colophon` stones).
    pub colophon_pairs: Vec<ColophonPair>,
    /// Total glyph slots across surface text and colophon pairs.
    pub total_slots: usize,
    /// Count of damaged (`Lacuna`) slots.
    pub damaged_slots: usize,
    /// Physical fracture seed used by SVG renderer for reproducible crack polylines.
    pub crack_seed: u64,
}

impl Artifact {
    /// Observed physical lacuna ratio in `[0.0, 1.0]`.
    pub fn lacuna_ratio(&self) -> f64 {
        if self.total_slots == 0 {
            0.0
        } else {
            (self.damaged_slots as f64) / (self.total_slots as f64)
        }
    }
}

/// Strictly stripped surface-only view passed to no-peek cognate mining and reconstruction.
///
/// By construction this struct holds **no** ground-truth text, **no** semantic glosses,
/// **no** scribal edit log, and **no** sound-shift rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceArtifact {
    /// Excavation shard ID.
    pub id: String,
    /// Artifact genre.
    pub kind: ArtifactKind,
    /// Stratum label.
    pub stratum_label: &'static str,
    /// Epoch estimate from stratigraphy.
    pub epoch: Epoch,
    /// Primary dialect assignment from provenance/script style.
    pub dialect: Dialect,
    /// Weathered lines visible on the stone.
    pub surface_lines: Vec<Vec<SurfaceWord>>,
    /// Weathered bilingual pairs visible on `Colophon` stones.
    pub colophon_pairs: Vec<ColophonPair>,
}

/// Projects an [`Artifact`] onto its strictly public, no-peek [`SurfaceArtifact`] view.
pub fn to_surface(artifact: &Artifact) -> SurfaceArtifact {
    SurfaceArtifact {
        id: artifact.id.clone(),
        kind: artifact.kind,
        stratum_label: artifact.stratum_label,
        epoch: artifact.epoch,
        dialect: artifact.dialect,
        surface_lines: artifact.surface_lines.clone(),
        colophon_pairs: artifact.colophon_pairs.clone(),
    }
}

/// Generates 12 weathered artifacts (2 per stratum) covering all 5 genres.
pub fn generate_artifacts(
    root_seed: u64,
    rng: &mut Rng,
    damage: f64,
    evolution: &LanguageEvolution,
    history: &CivilizationHistory,
) -> Vec<Artifact> {
    let clamped_damage = damage.clamp(0.0, 1.0);
    // Two artifacts per stratum (12 total), guaranteeing all 5 genres including multiple bilingual Colophons.
    let plan: [(usize, ArtifactKind, Dialect, Material); 12] = [
        (0, ArtifactKind::Stele, Dialect::Proto, Material::Basalt),
        (0, ArtifactKind::Lament, Dialect::Proto, Material::Sandstone),
        (
            1,
            ArtifactKind::Ledger,
            Dialect::Coastal,
            Material::Terracotta,
        ),
        (
            1,
            ArtifactKind::Almanac,
            Dialect::Highland,
            Material::Limestone,
        ),
        (
            2,
            ArtifactKind::Colophon,
            Dialect::Coastal,
            Material::Basalt,
        ),
        (
            2,
            ArtifactKind::Stele,
            Dialect::Highland,
            Material::Limestone,
        ),
        (
            3,
            ArtifactKind::Colophon,
            Dialect::Highland,
            Material::Limestone,
        ),
        (
            3,
            ArtifactKind::Ledger,
            Dialect::Coastal,
            Material::Terracotta,
        ),
        (
            4,
            ArtifactKind::Almanac,
            Dialect::Coastal,
            Material::Terracotta,
        ),
        (
            4,
            ArtifactKind::Colophon,
            Dialect::Coastal,
            Material::Sandstone,
        ),
        (
            5,
            ArtifactKind::Lament,
            Dialect::Highland,
            Material::Sandstone,
        ),
        (
            5,
            ArtifactKind::Colophon,
            Dialect::Highland,
            Material::Basalt,
        ),
    ];

    let mut artifacts = Vec::with_capacity(plan.len());
    let mut colophon_ordinal = 0usize;
    for (idx, (stratum_idx, kind, dialect, material)) in plan.into_iter().enumerate() {
        let shard_num = (idx + 1) as u64;
        let id = format!("EP-{shard_num:03}");
        let stratum = &history.strata[stratum_idx];
        let year = if stratum.end_year <= stratum.start_year {
            stratum.start_year
        } else {
            rng.range_u32(stratum.start_year, stratum.end_year)
        };
        let year_offset = year.saturating_sub(stratum.start_year);
        let c14_bce_center = history
            .founding_bce
            .saturating_sub(stratum.start_year + year_offset);

        let cur_colophon_ord = if kind == ArtifactKind::Colophon {
            let ord = colophon_ordinal;
            colophon_ordinal += 1;
            ord
        } else {
            0
        };
        let (title, marginalia, raw_glosses, raw_colophon_concepts) = compose_inscription(
            rng,
            kind,
            dialect,
            evolution,
            &history.eclipses,
            idx,
            cur_colophon_ord,
        );

        let canonical_lines: Vec<Vec<Vec<PhonemeId>>> = raw_glosses
            .iter()
            .map(|line| {
                line.iter()
                    .map(|&c| evolution.word(stratum.epoch, dialect, c).to_vec())
                    .collect()
            })
            .collect();
        let mut truth_lines = canonical_lines.clone();

        // Ancient scribal copying perturbation (independent of modern physical damage).
        let copy_generations = rng.range_u32(1, 3);
        let mut copy_rng = Rng::new(root_seed).derive(0x5C1B_0000 + shard_num);
        let scribal_edits = apply_scribal_copying(
            &mut copy_rng,
            copy_generations,
            &mut truth_lines,
            &evolution.inventory,
        );

        // Dedicated per-artifact taphonomy stream guarantees strict monotonicity across damage levels.
        let mut taph_rng = Rng::new(root_seed).derive(0x7A94_0000 + shard_num);
        let mut total_slots = 0usize;
        let mut damaged_slots = 0usize;

        let surface_lines: Vec<Vec<SurfaceWord>> = truth_lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|word| {
                        let word_surface = erode_word(&mut taph_rng, word, clamped_damage);
                        total_slots += word_surface.slots.len();
                        damaged_slots += word_surface
                            .slots
                            .iter()
                            .filter(|s| matches!(s, GlyphSlot::Lacuna(_)))
                            .count();
                        word_surface
                    })
                    .collect()
            })
            .collect();

        let colophon_pairs: Vec<ColophonPair> = raw_colophon_concepts
            .iter()
            .map(|&concept| {
                let c_word = evolution.word(stratum.epoch, Dialect::Coastal, concept);
                let h_word = evolution.word(stratum.epoch, Dialect::Highland, concept);
                let coastal = erode_word(&mut taph_rng, c_word, clamped_damage);
                let highland = erode_word(&mut taph_rng, h_word, clamped_damage);
                total_slots += coastal.slots.len() + highland.slots.len();
                damaged_slots += coastal
                    .slots
                    .iter()
                    .chain(highland.slots.iter())
                    .filter(|s| matches!(s, GlyphSlot::Lacuna(_)))
                    .count();
                ColophonPair { coastal, highland }
            })
            .collect();

        let crack_seed = Rng::new(root_seed)
            .derive(0xC8AC_0000 + shard_num)
            .next_u64();

        artifacts.push(Artifact {
            id,
            kind,
            material,
            stratum_index: stratum_idx,
            stratum_label: stratum.label,
            epoch: stratum.epoch,
            dialect,
            year,
            c14_bce_center,
            c14_sigma_years: stratum.c14_sigma_years,
            title,
            marginalia,
            copy_generations,
            scribal_edits,
            canonical_lines,
            ground_truth_lines: truth_lines,
            ground_truth_glosses: raw_glosses,
            surface_lines,
            colophon_pairs,
            total_slots,
            damaged_slots,
            crack_seed,
        });
    }

    artifacts
}

fn compose_inscription(
    rng: &mut Rng,
    kind: ArtifactKind,
    dialect: Dialect,
    evolution: &LanguageEvolution,
    eclipses: &[EclipseRecord],
    idx: usize,
    colophon_ordinal: usize,
) -> (String, String, Vec<Vec<&'static str>>, Vec<&'static str>) {
    match kind {
        ArtifactKind::Stele => {
            let lines = vec![
                vec!["king", "oath", "law", "city"],
                vec!["river", "gate", "wall", "peace"],
                vec!["sun", "star", "temple", "bronze"],
            ];
            let title = format!("{dialect} Royal Boundary Stele");
            let marginalia = "Monumental decree cut in recessed register bands.".to_string();
            (title, marginalia, lines, Vec::new())
        }
        ArtifactKind::Ledger => {
            let barley = 40 + rng.range_u32(15, 220);
            let salt = 12 + rng.range_u32(5, 90);
            let bronze = 3 + rng.range_u32(1, 24);
            let lines = vec![
                vec!["tribute", "barley", "grain", "salt"],
                vec!["merchant", "ship", "bronze", "gold"],
                vec!["debt", "oath", "scribe", "city"],
            ];
            let num = &evolution.proto.numerals;
            let marginalia = format!(
                "Tallies [{}]: barley={} ({}), salt={} ({}), bronze={} ({})",
                num.base.as_str(),
                barley,
                num.format_positional(barley, &evolution.inventory),
                salt,
                num.format_positional(salt, &evolution.inventory),
                bronze,
                num.format_positional(bronze, &evolution.inventory),
            );
            (
                format!("{dialect} Granary Tribute Ledger"),
                marginalia,
                lines,
                Vec::new(),
            )
        }
        ArtifactKind::Almanac => {
            let ec = &eclipses[idx % eclipses.len()];
            let lines = vec![
                vec!["moon", "sun", "eclipse", "shadow"],
                vec!["rain", "drought", "flood", "harvest"],
                vec!["priest", "star", "year", "winter"],
            ];
            let marginalia = format!(
                "Saros #{} at yr {} ({}% totality): \"{}\"",
                ec.cycle_index, ec.year, ec.magnitude_pct, ec.omen
            );
            (
                format!("{dialect} Eclipse Almanac"),
                marginalia,
                lines,
                Vec::new(),
            )
        }
        ArtifactKind::Lament => {
            let lines = vec![
                vec!["ash", "fire", "wind", "stone"],
                vec!["blood", "bone", "voice", "dream"],
                vec!["mountain", "sea", "war", "winter"],
            ];
            let title = format!("{dialect} Reed-House Lament");
            let marginalia = "Ritual stanza arranged in triadic verse cadence.".to_string();
            (title, marginalia, lines, Vec::new())
        }
        ArtifactKind::Colophon => {
            // Disjoint 8-concept windows across the 48-word lexicon prevent double-counting.
            let start = (colophon_ordinal * 12) % CORE_CONCEPTS.len();
            let pairs: Vec<&'static str> = (0..8)
                .map(|offset| CORE_CONCEPTS[(start + offset) % CORE_CONCEPTS.len()])
                .collect();
            let lines = vec![
                vec!["border", "oath"],
                vec!["scribe", "clay", "reed", "law"],
            ];
            let title = format!("Bilingual {dialect} Boundary Colophon");
            let marginalia = format!(
                "Parallel {} / {} lexical key ({} paired glosses).",
                evolution.coastal_name,
                evolution.highland_name,
                pairs.len()
            );
            (title, marginalia, lines, pairs)
        }
    }
}

fn apply_scribal_copying(
    rng: &mut Rng,
    generations: u32,
    lines: &mut [Vec<Vec<PhonemeId>>],
    inv: &crate::phonology::PhonemeInventory,
) -> Vec<ScribalEdit> {
    let mut edits = Vec::new();
    for gen in 1..=generations {
        if !rng.chance(0.42) || lines.is_empty() {
            continue;
        }
        let l_idx = rng.range_usize(lines.len());
        if lines[l_idx].is_empty() {
            continue;
        }
        let w_idx = rng.range_usize(lines[l_idx].len());
        let word = &mut lines[l_idx][w_idx];
        if word.len() < 3 {
            continue;
        }
        match rng.range_usize(3) {
            0 => {
                // Dittography: duplicate a medial glyph.
                let pos = 1 + rng.range_usize(word.len() - 2);
                let g = word[pos];
                word.insert(pos, g);
                edits.push(ScribalEdit {
                    generation: gen,
                    kind: "dittography",
                    detail: format!(
                        "repeated '{}' in L{}W{}",
                        inv.get(g).ascii,
                        l_idx + 1,
                        w_idx + 1
                    ),
                });
            }
            1 => {
                // Haplography: drop one medial glyph.
                let pos = 1 + rng.range_usize(word.len() - 2);
                let dropped = word.remove(pos);
                edits.push(ScribalEdit {
                    generation: gen,
                    kind: "haplography",
                    detail: format!(
                        "omitted '{}' in L{}W{}",
                        inv.get(dropped).ascii,
                        l_idx + 1,
                        w_idx + 1
                    ),
                });
            }
            _ => {
                // Hypercorrection: swap two adjacent glyphs.
                let pos = rng.range_usize(word.len() - 1);
                let a = word[pos];
                let b = word[pos + 1];
                word.swap(pos, pos + 1);
                edits.push(ScribalEdit {
                    generation: gen,
                    kind: "transposition",
                    detail: format!(
                        "transposed '{}'/'{}' in L{}W{}",
                        inv.get(a).ascii,
                        inv.get(b).ascii,
                        l_idx + 1,
                        w_idx + 1
                    ),
                });
            }
        }
    }
    edits
}

fn erode_word(rng: &mut Rng, word: &[PhonemeId], damage: f64) -> SurfaceWord {
    let kinds = [
        DamageKind::Erosion,
        DamageKind::Spalling,
        DamageKind::Char,
        DamageKind::Fracture,
    ];
    let slots = word
        .iter()
        .map(|&pid| {
            // Draw both uniform threshold and damage kind unconditionally so the
            // damaged set is strictly monotonic with respect to `damage`.
            let roll = rng.next_f64();
            let kind = kinds[rng.range_usize(kinds.len())];
            if damage >= 1.0 || (damage > 0.0 && roll < damage) {
                GlyphSlot::Lacuna(kind)
            } else {
                GlyphSlot::Intact(pid)
            }
        })
        .collect();
    SurfaceWord { slots }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::simulate_history;
    use crate::phonology::generate_evolution;

    fn sample_site(damage: f64) -> Vec<Artifact> {
        let mut rng = Rng::new(777);
        let evo = generate_evolution(&mut rng);
        let hist = simulate_history(&mut rng, 800, &evo);
        generate_artifacts(777, &mut rng, damage, &evo, &hist)
    }

    #[test]
    fn generates_all_five_artifact_kinds() {
        let artifacts = sample_site(0.25);
        assert_eq!(artifacts.len(), 12);
        for kind in [
            ArtifactKind::Stele,
            ArtifactKind::Ledger,
            ArtifactKind::Almanac,
            ArtifactKind::Lament,
            ArtifactKind::Colophon,
        ] {
            assert!(
                artifacts.iter().any(|a| a.kind == kind),
                "missing kind {kind:?}"
            );
        }
        assert!(artifacts
            .iter()
            .filter(|a| a.kind == ArtifactKind::Colophon)
            .all(|a| !a.colophon_pairs.is_empty()));
    }

    #[test]
    fn taphonomy_is_intact_at_zero_full_at_one_and_strictly_monotonic() {
        let low = sample_site(0.0);
        let mid = sample_site(0.35);
        let high = sample_site(0.75);
        let full = sample_site(1.0);

        for a in &low {
            assert_eq!(a.damaged_slots, 0, "expected 0 lacunae at damage=0.0");
            assert_eq!(a.lacuna_ratio(), 0.0);
        }
        for a in &full {
            assert_eq!(a.damaged_slots, a.total_slots);
            assert_eq!(a.lacuna_ratio(), 1.0);
            assert!(!a.title.is_empty());
        }
        for ((a_mid, a_high), a_low) in mid.iter().zip(high.iter()).zip(low.iter()) {
            assert!(a_low.damaged_slots <= a_mid.damaged_slots);
            assert!(a_mid.damaged_slots <= a_high.damaged_slots);
            for (l_mid, l_high) in a_mid.surface_lines.iter().zip(a_high.surface_lines.iter()) {
                for (w_mid, w_high) in l_mid.iter().zip(l_high.iter()) {
                    for (s_mid, s_high) in w_mid.slots.iter().zip(w_high.slots.iter()) {
                        if matches!(s_mid, GlyphSlot::Lacuna(_)) {
                            assert!(matches!(s_high, GlyphSlot::Lacuna(_)));
                        }
                    }
                }
            }
        }
    }
}
