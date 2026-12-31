//! No-peek cognate mining, sound-correspondence inference, auto-reconstruction,
//! and decipherment hypothesis grading.
//!
//! All discovery functions accept strictly `&[SurfaceArtifact]`—they have no
//! compile-time access to ground-truth sound shifts, glosses, or proto-words.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::artifacts::SurfaceArtifact;
use crate::phonology::{
    feature_distance, Dialect, Epoch, LanguageEvolution, PhonemeId, PhonemeInventory, CORE_CONCEPTS,
};

/// A ranked candidate cognate pair mined from weathered surface inscriptions.
#[derive(Debug, Clone, PartialEq)]
pub struct CognatePair {
    /// First shard ID.
    pub shard_a: String,
    /// First dialect.
    pub dialect_a: Dialect,
    /// First word (surface ASCII with `?` for lacunae).
    pub form_a: String,
    /// Second shard ID.
    pub shard_b: String,
    /// Second dialect.
    pub dialect_b: Dialect,
    /// Second word (surface ASCII with `?` for lacunae).
    pub form_b: String,
    /// Normalized phonological similarity in `[0.0, 1.0]`.
    pub similarity: f64,
    /// Source of pair (`colophon` or `surface-mine`).
    pub source: &'static str,
}

/// Empirical phoneme correspondence discovered from aligned bilingual/cognate pairs.
#[derive(Debug, Clone, PartialEq)]
pub struct Correspondence {
    /// Source phoneme ASCII (Coastal or earlier form).
    pub source: String,
    /// Target phoneme ASCII (`0` denotes deletion).
    pub target: String,
    /// Number of aligned occurrences observed across surface artifacts.
    pub count: usize,
    /// Proportion of observations for `source` exhibiting this shift (`0.0..=1.0`).
    pub confidence: f64,
    /// Citations of shard IDs supporting this correspondence.
    pub citations: Vec<String>,
}

impl Correspondence {
    /// Canonical `src>dst` rule key.
    pub fn key(&self) -> String {
        format!("{}>{}", self.source, self.target)
    }
}

/// User- or solver-proposed sound-shift rule (`src>dst`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RuleHypothesis {
    /// Source phoneme ASCII.
    pub source: String,
    /// Target phoneme ASCII (`"0"` denotes deletion).
    pub target: String,
}

impl RuleHypothesis {
    /// Canonical `src>dst` key.
    pub fn key(&self) -> String {
        format!("{}>{}", self.source, self.target)
    }
}

/// User-proposed proto-language lexical reconstruction (`concept=form`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProtoHypothesis {
    /// Core concept gloss.
    pub concept: String,
    /// Reconstructed ASCII phoneme sequence.
    pub form: String,
}

/// Archaeological decipherment rank awarded after scoring hypotheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeciphermentRank {
    /// Entry level (`score < 0.25`).
    Initiate,
    /// Developing (`0.25 <= score < 0.50`).
    Cataloger,
    /// Strong comparative grasp (`0.50 <= score < 0.75`).
    Epigrapher,
    /// Master reconstruction (`score >= 0.75`).
    Champollion,
}

impl DeciphermentRank {
    /// Human-readable title.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initiate => "Initiate",
            Self::Cataloger => "Cataloger",
            Self::Epigrapher => "Epigrapher",
            Self::Champollion => "Champollion",
        }
    }

    /// Computes rank from an overall score in `[0.0, 1.0]`.
    pub fn from_score(score: f64) -> Self {
        if score >= 0.75 {
            Self::Champollion
        } else if score >= 0.50 {
            Self::Epigrapher
        } else if score >= 0.25 {
            Self::Cataloger
        } else {
            Self::Initiate
        }
    }
}

impl fmt::Display for DeciphermentRank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Complete grading report comparing hypotheses against hidden ground truth.
#[derive(Debug, Clone, PartialEq)]
pub struct HypothesisScore {
    /// Deduplicated rule hypotheses submitted.
    pub submitted_rules: usize,
    /// Number of submitted rules matching either exact or inverted ground-truth shifts.
    pub matched_rules: usize,
    /// Total distinct ground-truth rule keys.
    pub truth_rules: usize,
    /// Rule precision in `[0.0, 1.0]`.
    pub precision: f64,
    /// Rule recall in `[0.0, 1.0]`.
    pub recall: f64,
    /// Harmonic mean F1 score in `[0.0, 1.0]`.
    pub f1: f64,
    /// Number of proto-word hypotheses evaluated.
    pub proto_evaluated: usize,
    /// Mean normalized phonological similarity of submitted proto-words against truth.
    pub proto_similarity: f64,
    /// Composite decipherment score in `[0.0, 1.0]`.
    pub overall_score: f64,
    /// Assigned rank.
    pub rank: DeciphermentRank,
    /// Detailed matched rule keys.
    pub matches: Vec<String>,
    /// Redundant reverse-pair submissions referencing an already matched rule.
    pub duplicates: Vec<String>,
    /// Detailed unmatched submitted rule keys.
    pub misses: Vec<String>,
}

/// Result of running automated no-peek comparative reconstruction.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoReconstruction {
    /// Top mined cognate pairs.
    pub cognates: Vec<CognatePair>,
    /// Ranked empirical correspondences.
    pub correspondences: Vec<Correspondence>,
    /// Candidate rule hypotheses derived purely from surface observations.
    pub proposed_rules: Vec<RuleHypothesis>,
}

/// Parses a `--rule "src>dst"` specification strictly.
pub fn parse_rule_hypothesis(raw: &str, inv: &PhonemeInventory) -> Result<RuleHypothesis, String> {
    let parts: Vec<&str> = raw.split('>').collect();
    if parts.len() != 2 {
        return Err(format!(
            "invalid rule '{raw}': expected exact format 'src>dst' (e.g. 'p>b' or 't>0')"
        ));
    }
    let src = parts[0].trim().to_ascii_lowercase();
    let dst_raw = parts[1].trim();
    if src.is_empty() || dst_raw.is_empty() {
        return Err(format!(
            "invalid rule '{raw}': both source and target phonemes are required"
        ));
    }
    if inv.by_ascii(&src).is_none() {
        return Err(format!(
            "invalid rule '{raw}': unknown source phoneme '{src}'"
        ));
    }
    let dst = match dst_raw {
        "0" | "Ø" | "ø" | "_" => "0".to_string(),
        other => {
            let lower = other.to_ascii_lowercase();
            if inv.by_ascii(&lower).is_none() {
                return Err(format!(
                    "invalid rule '{raw}': unknown target phoneme '{lower}'"
                ));
            }
            lower
        }
    };
    if src == dst {
        return Err(format!(
            "invalid rule '{raw}': identity mapping '{src}>{dst}' is not a sound shift"
        ));
    }
    Ok(RuleHypothesis {
        source: src,
        target: dst,
    })
}

/// Parses a `--proto "concept=form"` specification strictly.
pub fn parse_proto_hypothesis(
    raw: &str,
    inv: &PhonemeInventory,
) -> Result<ProtoHypothesis, String> {
    let parts: Vec<&str> = raw.split('=').collect();
    if parts.len() != 2 {
        return Err(format!(
            "invalid proto hypothesis '{raw}': expected format 'concept=form' (e.g. 'sun=tara')"
        ));
    }
    let concept = parts[0].trim().to_ascii_lowercase();
    let form = parts[1].trim().to_ascii_lowercase();
    if concept.is_empty() || form.is_empty() {
        return Err(format!(
            "invalid proto hypothesis '{raw}': both concept and form must be non-empty"
        ));
    }
    if !CORE_CONCEPTS.contains(&concept.as_str()) {
        return Err(format!(
            "invalid proto hypothesis '{raw}': unknown core concept '{concept}'"
        ));
    }
    if inv.parse_ascii_word(&form).is_none() {
        return Err(format!(
            "invalid proto hypothesis '{raw}': form '{form}' contains unknown phoneme tokens"
        ));
    }
    Ok(ProtoHypothesis { concept, form })
}

const GAP_COST: f64 = 0.65;
const BOTH_LACUNA_COST: f64 = 0.50;
const SINGLE_LACUNA_COST: f64 = 0.55;

fn slot_sub_cost(a: Option<PhonemeId>, b: Option<PhonemeId>, inv: &PhonemeInventory) -> f64 {
    match (a, b) {
        (Some(pa), Some(pb)) => feature_distance(inv.get(pa), inv.get(pb)),
        (None, None) => BOTH_LACUNA_COST,
        _ => SINGLE_LACUNA_COST,
    }
}

fn compute_dp(
    a: &[Option<PhonemeId>],
    b: &[Option<PhonemeId>],
    inv: &PhonemeInventory,
) -> Vec<Vec<f64>> {
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0.0f64; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = (i as f64) * GAP_COST;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = (j as f64) * GAP_COST;
    }
    for i in 1..=m {
        for j in 1..=n {
            let sub = dp[i - 1][j - 1] + slot_sub_cost(a[i - 1], b[j - 1], inv);
            let del = dp[i - 1][j] + GAP_COST;
            let ins = dp[i][j - 1] + GAP_COST;
            dp[i][j] = del.min(ins).min(sub);
        }
    }
    dp
}

/// Dynamic-programming feature-weighted edit distance normalized by sequence length.
/// `None` represents a damaged lacuna slot penalized honestly (never rewarded as a free match).
pub fn weighted_edit_distance(
    a: &[Option<PhonemeId>],
    b: &[Option<PhonemeId>],
    inv: &PhonemeInventory,
) -> f64 {
    let m = a.len();
    let n = b.len();
    if m == 0 && n == 0 {
        return 0.0;
    }
    let dp = compute_dp(a, b, inv);
    dp[m][n] / (m.max(n) as f64)
}

#[derive(Debug, Clone, Copy)]
enum AlignmentStep {
    Sub(Option<PhonemeId>, Option<PhonemeId>),
    GapLeft(Option<PhonemeId>),
    GapRight(Option<PhonemeId>),
}

/// Aligns two weathered words and returns explicit substitution vs insertion/deletion steps.
fn align_pair(
    a: &[Option<PhonemeId>],
    b: &[Option<PhonemeId>],
    inv: &PhonemeInventory,
) -> Vec<AlignmentStep> {
    let m = a.len();
    let n = b.len();
    let dp = compute_dp(a, b, inv);

    let mut aligned = Vec::with_capacity(m.max(n));
    let (mut i, mut j) = (m, n);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 {
            let sub_cost = slot_sub_cost(a[i - 1], b[j - 1], inv);
            if (dp[i][j] - (dp[i - 1][j - 1] + sub_cost)).abs() < 1e-9 {
                aligned.push(AlignmentStep::Sub(a[i - 1], b[j - 1]));
                i -= 1;
                j -= 1;
                continue;
            }
        }
        if i > 0 && (dp[i][j] - (dp[i - 1][j] + GAP_COST)).abs() < 1e-9 {
            aligned.push(AlignmentStep::GapLeft(a[i - 1]));
            i -= 1;
        } else {
            aligned.push(AlignmentStep::GapRight(b[j - 1]));
            j -= 1;
        }
    }
    aligned.reverse();
    aligned
}

fn exact_edit_distance(a: &[PhonemeId], b: &[PhonemeId]) -> usize {
    let m = a.len();
    let n = b.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[m][n]
}

fn aligned_intact_matches(
    a: &[Option<PhonemeId>],
    b: &[Option<PhonemeId>],
    inv: &PhonemeInventory,
) -> usize {
    align_pair(a, b, inv)
        .into_iter()
        .filter(|step| matches!(step, AlignmentStep::Sub(Some(pa), Some(pb)) if pa == pb))
        .count()
}

/// Mines likely cognates strictly from weathered surface artifacts without ground-truth peeking.
pub fn mine_cognates(
    surfaces: &[SurfaceArtifact],
    inv: &PhonemeInventory,
    limit: usize,
) -> Vec<CognatePair> {
    if limit == 0 || surfaces.is_empty() {
        return Vec::new();
    }

    let mut pairs = Vec::new();
    let mut seen_keys = BTreeSet::new();

    // 1. Direct bilingual pairings from weathered Colophon boundary stones.
    for art in surfaces {
        for pair in &art.colophon_pairs {
            let sa: Vec<Option<PhonemeId>> =
                pair.coastal.slots.iter().map(|s| s.phoneme()).collect();
            let sb: Vec<Option<PhonemeId>> =
                pair.highland.slots.iter().map(|s| s.phoneme()).collect();
            if sa.iter().filter(|x| x.is_some()).count() < 1
                || sb.iter().filter(|x| x.is_some()).count() < 1
            {
                continue;
            }
            let fa = pair.coastal.render_ascii(inv);
            let fb = pair.highland.render_ascii(inv);
            let key = format!("col:{fa}:{fb}");
            if seen_keys.insert(key) {
                let dist = weighted_edit_distance(&sa, &sb, inv);
                let sim = (1.0 - dist).clamp(0.0, 1.0);
                pairs.push(CognatePair {
                    shard_a: art.id.clone(),
                    dialect_a: Dialect::Coastal,
                    form_a: fa,
                    shard_b: art.id.clone(),
                    dialect_b: Dialect::Highland,
                    form_b: fb,
                    similarity: sim,
                    source: "colophon",
                });
            }
        }
    }

    // 2. Cross-shard surface word comparisons across different dialects or epochs.
    struct IndexedWord<'a> {
        shard: &'a str,
        dialect: Dialect,
        epoch: Epoch,
        slots: Vec<Option<PhonemeId>>,
        rendered: String,
    }
    let mut words: Vec<IndexedWord<'_>> = Vec::new();
    for art in surfaces {
        for line in &art.surface_lines {
            for w in line {
                let slots: Vec<Option<PhonemeId>> = w.slots.iter().map(|s| s.phoneme()).collect();
                let intact_count = slots.iter().filter(|x| x.is_some()).count();
                if intact_count >= 2 {
                    words.push(IndexedWord {
                        shard: art.id.as_str(),
                        dialect: art.dialect,
                        epoch: art.epoch,
                        slots,
                        rendered: w.render_ascii(inv),
                    });
                }
            }
        }
    }

    for i in 0..words.len() {
        for j in (i + 1)..words.len() {
            if words[i].dialect == words[j].dialect && words[i].epoch == words[j].epoch {
                continue;
            }
            if words[i].rendered == words[j].rendered {
                continue;
            }
            let dist = weighted_edit_distance(&words[i].slots, &words[j].slots, inv);
            let sim = (1.0 - dist).clamp(0.0, 1.0);
            if sim >= 0.58 && aligned_intact_matches(&words[i].slots, &words[j].slots, inv) >= 2 {
                let (ka, kb) = if words[i].rendered <= words[j].rendered {
                    (&words[i].rendered, &words[j].rendered)
                } else {
                    (&words[j].rendered, &words[i].rendered)
                };
                if seen_keys.insert(format!("surf:{ka}:{kb}")) {
                    pairs.push(CognatePair {
                        shard_a: words[i].shard.to_string(),
                        dialect_a: words[i].dialect,
                        form_a: words[i].rendered.clone(),
                        shard_b: words[j].shard.to_string(),
                        dialect_b: words[j].dialect,
                        form_b: words[j].rendered.clone(),
                        similarity: sim,
                        source: "surface-mine",
                    });
                }
            }
        }
    }

    pairs.sort_by(|a, b| {
        let rank_a = usize::from(a.source != "colophon");
        let rank_b = usize::from(b.source != "colophon");
        rank_a
            .cmp(&rank_b)
            .then_with(|| b.similarity.total_cmp(&a.similarity))
            .then_with(|| a.form_a.cmp(&b.form_a))
            .then_with(|| a.form_b.cmp(&b.form_b))
    });
    pairs.truncate(limit);
    pairs
}

/// Infers empirical phoneme correspondences strictly from weathered colophon alignments.
pub fn infer_correspondences(
    surfaces: &[SurfaceArtifact],
    inv: &PhonemeInventory,
) -> Vec<Correspondence> {
    let mut counts: BTreeMap<(String, String), (usize, BTreeSet<String>)> = BTreeMap::new();
    let mut source_totals: BTreeMap<String, usize> = BTreeMap::new();

    for art in surfaces {
        for pair in &art.colophon_pairs {
            let ca: Vec<Option<PhonemeId>> =
                pair.coastal.slots.iter().map(|s| s.phoneme()).collect();
            let ha: Vec<Option<PhonemeId>> =
                pair.highland.slots.iter().map(|s| s.phoneme()).collect();
            if ca.iter().all(Option::is_none) || ha.iter().all(Option::is_none) {
                continue;
            }
            let steps = align_pair(&ca, &ha, inv);
            let last_idx = steps.len().saturating_sub(1);
            let intact_ends =
                ca.last().is_some_and(Option::is_some) && ha.last().is_some_and(Option::is_some);

            for (idx, step) in steps.into_iter().enumerate() {
                match step {
                    AlignmentStep::Sub(Some(pa), Some(pb)) => {
                        let sa = inv.get(pa).ascii.to_string();
                        let sb = inv.get(pb).ascii.to_string();
                        *source_totals.entry(sa.clone()).or_insert(0) += 1;
                        if sa != sb {
                            let entry = counts
                                .entry((sa, sb))
                                .or_insert_with(|| (0, BTreeSet::new()));
                            entry.0 += 1;
                            entry.1.insert(art.id.clone());
                        }
                    }
                    AlignmentStep::GapLeft(Some(pa)) if idx == last_idx && intact_ends => {
                        let sa = inv.get(pa).ascii.to_string();
                        *source_totals.entry(sa.clone()).or_insert(0) += 1;
                        let entry = counts
                            .entry((sa, "0".to_string()))
                            .or_insert_with(|| (0, BTreeSet::new()));
                        entry.0 += 1;
                        entry.1.insert(art.id.clone());
                    }
                    AlignmentStep::GapRight(Some(pb)) if idx == last_idx && intact_ends => {
                        let sb = inv.get(pb).ascii.to_string();
                        *source_totals.entry(sb.clone()).or_insert(0) += 1;
                        let entry = counts
                            .entry((sb, "0".to_string()))
                            .or_insert_with(|| (0, BTreeSet::new()));
                        entry.0 += 1;
                        entry.1.insert(art.id.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    let mut result: Vec<Correspondence> = counts
        .into_iter()
        .map(|((src, dst), (count, cites))| {
            let total = *source_totals.get(&src).unwrap_or(&count).max(&1);
            let confidence = (count as f64) / (total as f64);
            Correspondence {
                source: src,
                target: dst,
                count,
                confidence,
                citations: cites.into_iter().collect(),
            }
        })
        .collect();

    result.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| b.confidence.total_cmp(&a.confidence))
            .then_with(|| a.source.cmp(&b.source))
            .then_with(|| a.target.cmp(&b.target))
    });
    result
}

/// Executes automated no-peek comparative reconstruction across surface artifacts.
pub fn auto_reconstruct(
    surfaces: &[SurfaceArtifact],
    inv: &PhonemeInventory,
) -> AutoReconstruction {
    let cognates = mine_cognates(surfaces, inv, 16);
    let correspondences = infer_correspondences(surfaces, inv);
    // Select strong recurring divergences (including word-final deletion) as proposed rules.
    let proposed_rules: Vec<RuleHypothesis> = correspondences
        .iter()
        .filter(|c| {
            (c.count >= 2 && c.confidence >= 0.12) || (c.target == "0" && c.confidence >= 0.25)
        })
        .take(10)
        .map(|c| RuleHypothesis {
            source: c.source.clone(),
            target: c.target.clone(),
        })
        .collect();

    AutoReconstruction {
        cognates,
        correspondences,
        proposed_rules,
    }
}

/// Grades submitted sound-shift and proto-word hypotheses against hidden ground truth.
pub fn grade_hypotheses(
    rules: &[RuleHypothesis],
    protos: &[ProtoHypothesis],
    evolution: &LanguageEvolution,
) -> HypothesisScore {
    let inv = &evolution.inventory;

    // Evaluate against active, dialect-divergent single-segment rules (excluding shared
    // Proto rules and vacuous rules that never change any word in the lexicon).
    let mut truth_keys = BTreeSet::new();
    let mut reverse_to_canonical = BTreeMap::new();
    for rule in evolution.active_divergent_rules() {
        let key = rule.core_key(inv);
        truth_keys.insert(key.clone());
        let src = inv.get(rule.source).ascii;
        let dst = rule.target.map_or("0", |id| inv.get(id).ascii);
        if dst != "0" {
            reverse_to_canonical.insert(format!("{dst}>{src}"), key);
        }
    }

    // Deduplicate user submissions so precision/recall remain bounded in `[0.0, 1.0]`.
    let unique_submitted: BTreeSet<String> = rules.iter().map(RuleHypothesis::key).collect();
    let mut matched_truth = BTreeSet::new();
    let mut matches = Vec::new();
    let mut duplicates = Vec::new();
    let mut misses = Vec::new();

    for key in &unique_submitted {
        if truth_keys.contains(key) {
            if matched_truth.insert(key.clone()) {
                matches.push(key.clone());
            } else {
                duplicates.push(format!("{key} (dup)"));
            }
        } else if let Some(canon) = reverse_to_canonical.get(key) {
            if matched_truth.insert(canon.clone()) {
                matches.push(format!("{key} (≈ {canon})"));
            } else {
                duplicates.push(format!("{key} (dup {canon})"));
            }
        } else {
            misses.push(key.clone());
        }
    }

    let submitted_rules = unique_submitted.len();
    let matched_rules = matched_truth.len();
    let truth_count = truth_keys.len();

    let precision = if submitted_rules == 0 {
        0.0
    } else {
        (matched_rules as f64 / submitted_rules as f64).min(1.0)
    };
    let recall = if truth_count == 0 {
        0.0
    } else {
        (matched_rules as f64 / truth_count as f64).min(1.0)
    };
    let f1 = if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    };

    // Blend exact phoneme Levenshtein similarity and articulatory feature similarity
    // so unrelated guesses do not inflate into high decipherment ranks.
    let mut proto_sum = 0.0;
    let mut proto_evaluated = 0usize;
    let mut seen_concepts = BTreeSet::new();
    for ph in protos {
        if !seen_concepts.insert(ph.concept.as_str()) {
            continue;
        }
        if let Some(truth_word) = evolution.proto.lexicon.get(ph.concept.as_str()) {
            if let Some(guess_word) = inv.parse_ascii_word(&ph.form) {
                let ta: Vec<Option<PhonemeId>> = truth_word.iter().copied().map(Some).collect();
                let ga: Vec<Option<PhonemeId>> = guess_word.iter().copied().map(Some).collect();
                let feat_sim = (1.0 - weighted_edit_distance(&ta, &ga, inv)).clamp(0.0, 1.0);
                let max_len = truth_word.len().max(guess_word.len()).max(1) as f64;
                let exact_sim = (1.0
                    - (exact_edit_distance(truth_word, &guess_word) as f64 / max_len))
                    .clamp(0.0, 1.0);
                proto_sum += 0.5 * exact_sim + 0.5 * feat_sim;
                proto_evaluated += 1;
            }
        }
    }

    let proto_similarity = if proto_evaluated == 0 {
        0.0
    } else {
        proto_sum / (proto_evaluated as f64)
    };

    let overall_score = if proto_evaluated == 0 {
        f1
    } else if submitted_rules == 0 {
        proto_similarity
    } else {
        0.65 * f1 + 0.35 * proto_similarity
    };

    HypothesisScore {
        submitted_rules,
        matched_rules,
        truth_rules: truth_count,
        precision,
        recall,
        f1,
        proto_evaluated,
        proto_similarity,
        overall_score,
        rank: DeciphermentRank::from_score(overall_score),
        matches,
        duplicates,
        misses,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifacts::to_surface;
    use crate::excavate;
    use crate::SiteConfig;

    #[test]
    fn parses_valid_and_rejects_malformed_hypotheses() {
        let inv = PhonemeInventory::standard();
        let r = parse_rule_hypothesis("p>b", &inv).unwrap();
        assert_eq!(r.key(), "p>b");
        let del = parse_rule_hypothesis("t>0", &inv).unwrap();
        assert_eq!(del.key(), "t>0");
        assert!(parse_rule_hypothesis("a>>b", &inv).is_err());
        assert!(parse_rule_hypothesis(">b", &inv).is_err());
        assert!(parse_rule_hypothesis("p>p", &inv).is_err());
        assert!(parse_rule_hypothesis("q>b", &inv).is_err());

        let p = parse_proto_hypothesis("sun=tara", &inv).unwrap();
        assert_eq!(p.concept, "sun");
        assert!(parse_proto_hypothesis("=tara", &inv).is_err());
        assert!(parse_proto_hypothesis("sun=", &inv).is_err());
        assert!(parse_proto_hypothesis("spaceship=tara", &inv).is_err());
        assert!(parse_proto_hypothesis("sun=qxz", &inv).is_err());
    }

    #[test]
    fn weighted_edit_distance_respects_phonological_features_and_lacunae() {
        let inv = PhonemeInventory::standard();
        let w_pata = inv.parse_ascii_word("pata").unwrap();
        let w_bata = inv.parse_ascii_word("bata").unwrap();
        let w_uata = inv.parse_ascii_word("uata").unwrap();
        let wrap = |v: &[PhonemeId]| v.iter().copied().map(Some).collect::<Vec<_>>();
        assert_eq!(
            weighted_edit_distance(&wrap(&w_pata), &wrap(&w_pata), &inv),
            0.0
        );
        assert!(
            weighted_edit_distance(&wrap(&w_pata), &wrap(&w_bata), &inv)
                < weighted_edit_distance(&wrap(&w_pata), &wrap(&w_uata), &inv)
        );
        let mut with_lacuna = wrap(&w_pata);
        with_lacuna[0] = None;
        assert!(
            weighted_edit_distance(&with_lacuna, &wrap(&w_bata), &inv)
                < weighted_edit_distance(&wrap(&w_pata), &wrap(&w_uata), &inv)
        );
    }

    #[test]
    fn no_peek_auto_reconstruction_runs_on_surface_and_handles_full_damage() {
        let intact = excavate(SiteConfig {
            seed: 42,
            years: 800,
            damage: 0.0,
        });
        let surfaces: Vec<SurfaceArtifact> = intact.artifacts.iter().map(to_surface).collect();
        let auto = auto_reconstruct(&surfaces, &intact.evolution.inventory);
        assert!(!auto.cognates.is_empty());
        assert!(!auto.correspondences.is_empty());
        let score = grade_hypotheses(&auto.proposed_rules, &[], &intact.evolution);
        assert!(score.precision <= 1.0 && score.recall <= 1.0);
        assert!(
            score.matched_rules > 0,
            "expected no-peek solver on intact colophons to recover at least one rule"
        );

        let ruined = excavate(SiteConfig {
            seed: 42,
            years: 800,
            damage: 1.0,
        });
        let ruined_surfaces: Vec<SurfaceArtifact> =
            ruined.artifacts.iter().map(to_surface).collect();
        let ruined_auto = auto_reconstruct(&ruined_surfaces, &ruined.evolution.inventory);
        assert!(ruined_auto.correspondences.is_empty());
    }

    #[test]
    fn duplicate_rule_submissions_are_deduplicated() {
        let site = excavate(SiteConfig {
            seed: 42,
            years: 800,
            damage: 0.0,
        });
        let truth_rule = site.evolution.active_divergent_rules()[0];
        let key = truth_rule.core_key(&site.evolution.inventory);
        let parsed = parse_rule_hypothesis(&key, &site.evolution.inventory).unwrap();
        let score = grade_hypotheses(
            &[parsed.clone(), parsed.clone(), parsed],
            &[],
            &site.evolution,
        );
        assert_eq!(score.submitted_rules, 1);
        assert_eq!(score.matched_rules, 1);
        assert!((score.precision - 1.0).abs() < 1e-12);
        assert!(score.recall <= 1.0);
    }
}
