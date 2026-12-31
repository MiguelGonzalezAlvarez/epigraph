//! Articulatory phonology, proto-language generation, numeral systems,
//! and diachronic sound-shift evolution across epochs and dialects.

use std::collections::BTreeMap;
use std::fmt;

use crate::rng::Rng;

/// Typed index into a [`PhonemeInventory`], eliminating fragile UTF-8 slicing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhonemeId(pub u8);

/// Place of articulation for consonants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Bilabial (`p`, `b`, `m`).
    Bilabial,
    /// Labiodental (`f`, `v`).
    Labiodental,
    /// Dental (`dh`).
    Dental,
    /// Alveolar (`t`, `d`, `s`, `z`, `n`, `r`, `l`).
    Alveolar,
    /// Postalveolar (`sh`, `ch`).
    Postalveolar,
    /// Velar (`k`, `g`, `gh`, `ng`).
    Velar,
    /// Glottal (`h`).
    Glottal,
}

/// Manner of articulation for consonants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Manner {
    /// Oral stop / plosive.
    Stop,
    /// Affricate (`ch`).
    Affricate,
    /// Fricative.
    Fricative,
    /// Nasal.
    Nasal,
    /// Rhotic / tap.
    Rhotic,
    /// Lateral approximant.
    Lateral,
}

/// Vowel tongue height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VowelHeight {
    /// High / close (`i`, `u`).
    High,
    /// Mid (`e`, `o`).
    Mid,
    /// Low / open (`a`).
    Low,
}

/// Vowel tongue backness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VowelBackness {
    /// Front (`i`, `e`).
    Front,
    /// Central (`a`).
    Central,
    /// Back (`o`, `u`).
    Back,
}

/// Articulatory classification of a phoneme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Articulation {
    /// Consonant defined by place, manner, and voicing.
    Consonant {
        /// Place of articulation.
        place: Place,
        /// Manner of articulation.
        manner: Manner,
        /// Whether the vocal folds vibrate.
        voiced: bool,
    },
    /// Vowel defined by height, backness, and lip rounding.
    Vowel {
        /// Tongue height.
        height: VowelHeight,
        /// Tongue backness.
        backness: VowelBackness,
        /// Lip rounding.
        rounded: bool,
    },
}

/// A single phoneme entry in the inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phoneme {
    /// Inventory ID.
    pub id: PhonemeId,
    /// Unambiguous ASCII transliteration token (used in CLI and rules).
    pub ascii: &'static str,
    /// IPA symbol for scholarly display.
    pub ipa: &'static str,
    /// Articulatory features.
    pub art: Articulation,
}

impl Phoneme {
    /// Returns `true` if this phoneme is a vowel.
    pub fn is_vowel(&self) -> bool {
        matches!(self.art, Articulation::Vowel { .. })
    }

    /// Returns `true` if this phoneme is a consonant.
    pub fn is_consonant(&self) -> bool {
        matches!(self.art, Articulation::Consonant { .. })
    }

    /// Returns `true` if this phoneme is voiced.
    pub fn is_voiced(&self) -> bool {
        match self.art {
            Articulation::Consonant { voiced, .. } => voiced,
            Articulation::Vowel { .. } => true,
        }
    }
}

/// Ordered catalog of all phonemes used across proto, archaic, and daughter dialects.
#[derive(Debug, Clone)]
pub struct PhonemeInventory {
    items: Vec<Phoneme>,
    by_ascii: BTreeMap<String, PhonemeId>,
}

impl PhonemeInventory {
    /// Builds the standard 25-phoneme articulatory inventory.
    pub fn standard() -> Self {
        use Articulation::{Consonant, Vowel};
        use Manner::{Affricate, Fricative, Lateral, Nasal, Rhotic, Stop};
        use Place::{Alveolar, Bilabial, Dental, Glottal, Labiodental, Postalveolar, Velar};
        use VowelBackness::{Back, Central, Front};
        use VowelHeight::{High, Low, Mid};

        let defs: [(&'static str, &'static str, Articulation); 25] = [
            (
                "p",
                "p",
                Consonant {
                    place: Bilabial,
                    manner: Stop,
                    voiced: false,
                },
            ),
            (
                "t",
                "t",
                Consonant {
                    place: Alveolar,
                    manner: Stop,
                    voiced: false,
                },
            ),
            (
                "k",
                "k",
                Consonant {
                    place: Velar,
                    manner: Stop,
                    voiced: false,
                },
            ),
            (
                "b",
                "b",
                Consonant {
                    place: Bilabial,
                    manner: Stop,
                    voiced: true,
                },
            ),
            (
                "d",
                "d",
                Consonant {
                    place: Alveolar,
                    manner: Stop,
                    voiced: true,
                },
            ),
            (
                "g",
                "ɡ",
                Consonant {
                    place: Velar,
                    manner: Stop,
                    voiced: true,
                },
            ),
            (
                "f",
                "f",
                Consonant {
                    place: Labiodental,
                    manner: Fricative,
                    voiced: false,
                },
            ),
            (
                "s",
                "s",
                Consonant {
                    place: Alveolar,
                    manner: Fricative,
                    voiced: false,
                },
            ),
            (
                "sh",
                "ʃ",
                Consonant {
                    place: Postalveolar,
                    manner: Fricative,
                    voiced: false,
                },
            ),
            (
                "h",
                "h",
                Consonant {
                    place: Glottal,
                    manner: Fricative,
                    voiced: false,
                },
            ),
            (
                "v",
                "v",
                Consonant {
                    place: Labiodental,
                    manner: Fricative,
                    voiced: true,
                },
            ),
            (
                "z",
                "z",
                Consonant {
                    place: Alveolar,
                    manner: Fricative,
                    voiced: true,
                },
            ),
            (
                "dh",
                "ð",
                Consonant {
                    place: Dental,
                    manner: Fricative,
                    voiced: true,
                },
            ),
            (
                "gh",
                "ɣ",
                Consonant {
                    place: Velar,
                    manner: Fricative,
                    voiced: true,
                },
            ),
            (
                "ch",
                "tʃ",
                Consonant {
                    place: Postalveolar,
                    manner: Affricate,
                    voiced: false,
                },
            ),
            (
                "m",
                "m",
                Consonant {
                    place: Bilabial,
                    manner: Nasal,
                    voiced: true,
                },
            ),
            (
                "n",
                "n",
                Consonant {
                    place: Alveolar,
                    manner: Nasal,
                    voiced: true,
                },
            ),
            (
                "ng",
                "ŋ",
                Consonant {
                    place: Velar,
                    manner: Nasal,
                    voiced: true,
                },
            ),
            (
                "r",
                "r",
                Consonant {
                    place: Alveolar,
                    manner: Rhotic,
                    voiced: true,
                },
            ),
            (
                "l",
                "l",
                Consonant {
                    place: Alveolar,
                    manner: Lateral,
                    voiced: true,
                },
            ),
            (
                "a",
                "a",
                Vowel {
                    height: Low,
                    backness: Central,
                    rounded: false,
                },
            ),
            (
                "e",
                "e",
                Vowel {
                    height: Mid,
                    backness: Front,
                    rounded: false,
                },
            ),
            (
                "i",
                "i",
                Vowel {
                    height: High,
                    backness: Front,
                    rounded: false,
                },
            ),
            (
                "o",
                "o",
                Vowel {
                    height: Mid,
                    backness: Back,
                    rounded: true,
                },
            ),
            (
                "u",
                "u",
                Vowel {
                    height: High,
                    backness: Back,
                    rounded: true,
                },
            ),
        ];

        let mut items = Vec::with_capacity(defs.len());
        let mut by_ascii = BTreeMap::new();
        for (idx, (ascii, ipa, art)) in defs.into_iter().enumerate() {
            let id = PhonemeId(idx as u8);
            by_ascii.insert(ascii.to_string(), id);
            items.push(Phoneme {
                id,
                ascii,
                ipa,
                art,
            });
        }
        Self { items, by_ascii }
    }

    /// Returns all phonemes in canonical order.
    pub fn all(&self) -> &[Phoneme] {
        &self.items
    }

    /// Looks up a phoneme by ID.
    pub fn get(&self, id: PhonemeId) -> &Phoneme {
        &self.items[id.0 as usize]
    }

    /// Looks up a phoneme ID by its ASCII transliteration (case-insensitive).
    pub fn by_ascii(&self, token: &str) -> Option<PhonemeId> {
        self.by_ascii.get(&token.to_ascii_lowercase()).copied()
    }

    /// Looks up a phoneme ID, panicking only on internal compile-time constants.
    pub(crate) fn id(&self, token: &str) -> PhonemeId {
        self.by_ascii(token)
            .unwrap_or_else(|| panic!("unknown built-in phoneme token: {token}"))
    }

    /// Renders a phoneme sequence as an ASCII transliteration string.
    pub fn render_ascii(&self, word: &[PhonemeId]) -> String {
        let mut out = String::new();
        for &pid in word {
            out.push_str(self.get(pid).ascii);
        }
        out
    }

    /// Renders a phoneme sequence in IPA notation.
    pub fn render_ipa(&self, word: &[PhonemeId]) -> String {
        let mut out = String::new();
        for &pid in word {
            out.push_str(self.get(pid).ipa);
        }
        out
    }

    /// Tokenizes a transliteration string greedily into phoneme IDs (longest digraph first).
    pub fn parse_ascii_word(&self, input: &str) -> Option<Vec<PhonemeId>> {
        let lower = input.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        let bytes = lower.as_bytes();
        let mut i = 0;
        let mut out = Vec::new();
        while i < bytes.len() {
            if i + 2 <= bytes.len() {
                if let Ok(digraph) = std::str::from_utf8(&bytes[i..i + 2]) {
                    if let Some(pid) = self.by_ascii(digraph) {
                        out.push(pid);
                        i += 2;
                        continue;
                    }
                }
            }
            let single = std::str::from_utf8(&bytes[i..i + 1]).ok()?;
            let pid = self.by_ascii(single)?;
            out.push(pid);
            i += 1;
        }
        Some(out)
    }
}

/// Computes a symmetric normalized phonological distance in `[0.0, 1.0]` between two phonemes.
pub fn feature_distance(a: &Phoneme, b: &Phoneme) -> f64 {
    if a.id == b.id {
        return 0.0;
    }
    match (a.art, b.art) {
        (
            Articulation::Consonant {
                place: pa,
                manner: ma,
                voiced: va,
            },
            Articulation::Consonant {
                place: pb,
                manner: mb,
                voiced: vb,
            },
        ) => {
            let place_diff = ((place_rank(pa) - place_rank(pb)).abs() / 6.0) * 0.45;
            let manner_diff = if ma == mb {
                0.0
            } else if is_obstruent(ma) == is_obstruent(mb) {
                0.22
            } else {
                0.35
            };
            let voice_diff = if va == vb { 0.0 } else { 0.14 };
            (place_diff + manner_diff + voice_diff).min(1.0)
        }
        (
            Articulation::Vowel {
                height: ha,
                backness: ba,
                rounded: ra,
            },
            Articulation::Vowel {
                height: hb,
                backness: bb,
                rounded: rb,
            },
        ) => {
            let h_diff = ((height_rank(ha) - height_rank(hb)).abs() / 2.0) * 0.36;
            let b_diff = ((back_rank(ba) - back_rank(bb)).abs() / 2.0) * 0.34;
            let r_diff = if ra == rb { 0.0 } else { 0.12 };
            (h_diff + b_diff + r_diff).min(1.0)
        }
        _ => 1.0,
    }
}

fn place_rank(place: Place) -> f64 {
    match place {
        Place::Bilabial => 0.0,
        Place::Labiodental => 1.0,
        Place::Dental => 2.0,
        Place::Alveolar => 3.0,
        Place::Postalveolar => 4.0,
        Place::Velar => 5.0,
        Place::Glottal => 6.0,
    }
}

fn is_obstruent(manner: Manner) -> bool {
    matches!(manner, Manner::Stop | Manner::Affricate | Manner::Fricative)
}

fn height_rank(h: VowelHeight) -> f64 {
    match h {
        VowelHeight::Low => 0.0,
        VowelHeight::Mid => 1.0,
        VowelHeight::High => 2.0,
    }
}

fn back_rank(b: VowelBackness) -> f64 {
    match b {
        VowelBackness::Front => 0.0,
        VowelBackness::Central => 1.0,
        VowelBackness::Back => 2.0,
    }
}

/// Historical epoch stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Epoch {
    /// Early foundation period (pre-schism).
    Early,
    /// Middle classical period (dialects diverge).
    Middle,
    /// Late decadent/archival period before burial.
    Late,
}

impl Epoch {
    /// Short human-readable label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Early => "Early",
            Self::Middle => "Middle",
            Self::Late => "Late",
        }
    }
}

impl fmt::Display for Epoch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Speech community lineage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dialect {
    /// Unsplit ancestral language.
    Proto,
    /// Maritime/estuary daughter dialect.
    Coastal,
    /// Mountain/plateau daughter dialect.
    Highland,
}

impl Dialect {
    /// Short label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proto => "Proto",
            Self::Coastal => "Coastal",
            Self::Highland => "Highland",
        }
    }
}

impl fmt::Display for Dialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Linguistic category of a diachronic sound shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuleKind {
    /// Voiceless stops weaken between vowels (`p > b / V_V`).
    Lenition,
    /// Vowel chain raising/lowering (`a > e`, `o > u`).
    VowelShift,
    /// Stops/fricatives palatalize before front vowels (`k > ch / _[e,i]`).
    Palatalization,
    /// Weak final obstruents drop (`t > Ø / _#`).
    FinalErosion,
    /// Nasal assimilates to following stop place (`n > m / _[p,b]`, `n > ng / _[k,g]`).
    NasalAssimilation,
    /// Adjacent liquid/vowel pair flips order (`V r > r V` / `l V > V l`).
    Metathesis,
}

impl RuleKind {
    /// Human-readable rule family name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lenition => "Lenition",
            Self::VowelShift => "VowelShift",
            Self::Palatalization => "Palatalization",
            Self::FinalErosion => "FinalErosion",
            Self::NasalAssimilation => "NasalAssimilation",
            Self::Metathesis => "Metathesis",
        }
    }
}

/// Conditioning phonological environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Between two vowels (`V_V`).
    Intervocalic,
    /// Before a front vowel `e` or `i` (`_[e,i]`).
    BeforeFrontVowel,
    /// Word-finally (`_#`).
    WordFinal,
    /// Before a bilabial stop `p`/`b` (`_[p,b]`).
    BeforeBilabial,
    /// Before a velar stop `k`/`g` (`_[k,g]`).
    BeforeVelar,
    /// Unconditional (`*`).
    Unconditional,
    /// Medial `V + r` swap inside word (`Vr_`).
    LiquidCluster,
}

impl Environment {
    /// Symbolic notation for display.
    pub fn notation(self) -> &'static str {
        match self {
            Self::Intervocalic => "V_V",
            Self::BeforeFrontVowel => "_[e,i]",
            Self::WordFinal => "_#",
            Self::BeforeBilabial => "_[p,b]",
            Self::BeforeVelar => "_[k,g]",
            Self::Unconditional => "*",
            Self::LiquidCluster => "V+r",
        }
    }
}

/// An ordered diachronic sound-shift rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundShiftRule {
    /// Rule family classification.
    pub kind: RuleKind,
    /// Epoch when the rule became active.
    pub epoch: Epoch,
    /// Dialect lineage affected (`Proto` applies to both branches prior to schism).
    pub dialect: Dialect,
    /// Source phoneme ID.
    pub source: PhonemeId,
    /// Target phoneme ID (`None` means deletion / zero).
    pub target: Option<PhonemeId>,
    /// Conditioning environment.
    pub env: Environment,
}

impl SoundShiftRule {
    /// Canonical `src>dst` matching key used for hypothesis grading (zero is `0`).
    pub fn core_key(&self, inv: &PhonemeInventory) -> String {
        if self.kind == RuleKind::Metathesis {
            return format!(
                "V{}>{}V",
                inv.get(self.source).ascii,
                inv.get(self.source).ascii
            );
        }
        let src = inv.get(self.source).ascii;
        let dst = self.target.map_or("0", |id| inv.get(id).ascii);
        format!("{src}>{dst}")
    }

    /// Full scholarly description (`p > b / V_V`, or `Vr > rV / V+r` for metathesis).
    pub fn describe(&self, inv: &PhonemeInventory) -> String {
        if self.kind == RuleKind::Metathesis {
            let liquid = inv.get(self.source).ascii;
            return format!(
                "[{} {}] {} (V{liquid} > {liquid}V / {})",
                self.epoch,
                self.dialect,
                self.kind.as_str(),
                self.env.notation()
            );
        }
        let src = inv.get(self.source).ascii;
        let dst = self.target.map_or("Ø", |id| inv.get(id).ascii);
        format!(
            "[{} {}] {} ({} > {} / {})",
            self.epoch,
            self.dialect,
            self.kind.as_str(),
            src,
            dst,
            self.env.notation()
        )
    }

    /// Applies this rule sequentially across a word (left-to-right), preserving length >= 1.
    pub fn apply(&self, word: &[PhonemeId], inv: &PhonemeInventory) -> Vec<PhonemeId> {
        if self.kind == RuleKind::Metathesis {
            let mut out = word.to_vec();
            let mut i = 0;
            while i + 1 < out.len() {
                if inv.get(out[i]).is_vowel() && out[i + 1] == self.source && i > 0 {
                    out.swap(i, i + 1);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            return out;
        }

        let mut out = Vec::with_capacity(word.len());
        for (i, &pid) in word.iter().enumerate() {
            let matches_src = pid == self.source;
            let matches_env = match self.env {
                Environment::Intervocalic => {
                    i > 0
                        && i + 1 < word.len()
                        && inv.get(word[i - 1]).is_vowel()
                        && inv.get(word[i + 1]).is_vowel()
                }
                Environment::BeforeFrontVowel => {
                    i + 1 < word.len()
                        && matches!(
                            inv.get(word[i + 1]).art,
                            Articulation::Vowel {
                                backness: VowelBackness::Front,
                                ..
                            }
                        )
                }
                Environment::WordFinal => i + 1 == word.len() && word.len() > 2,
                Environment::BeforeBilabial => {
                    i + 1 < word.len()
                        && matches!(
                            inv.get(word[i + 1]).art,
                            Articulation::Consonant {
                                place: Place::Bilabial,
                                manner: Manner::Stop,
                                ..
                            }
                        )
                }
                Environment::BeforeVelar => {
                    i + 1 < word.len()
                        && matches!(
                            inv.get(word[i + 1]).art,
                            Articulation::Consonant {
                                place: Place::Velar,
                                manner: Manner::Stop,
                                ..
                            }
                        )
                }
                Environment::Unconditional => true,
                Environment::LiquidCluster => false,
            };

            if matches_src && matches_env {
                if let Some(t) = self.target {
                    out.push(t);
                }
            } else {
                out.push(pid);
            }
        }
        if out.is_empty() {
            word.to_vec()
        } else {
            out
        }
    }
}

/// Core semantic glosses making up the 48-word ancestral lexicon.
pub const CORE_CONCEPTS: [&str; 48] = [
    "sun", "moon", "star", "eclipse", "river", "sea", "mountain", "stone", "ash", "fire", "rain",
    "drought", "wind", "salt", "barley", "grain", "bread", "bronze", "gold", "clay", "reed",
    "king", "queen", "scribe", "priest", "soldier", "merchant", "temple", "gate", "wall", "ship",
    "city", "oath", "tribute", "debt", "law", "peace", "war", "border", "shadow", "blood", "bone",
    "voice", "dream", "year", "harvest", "winter", "flood",
];

/// Controlled semantic drift recorded in a daughter dialect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticShift {
    /// Dialect in which the shift occurred.
    pub dialect: Dialect,
    /// Original proto-language meaning.
    pub concept: &'static str,
    /// Drifted late meaning.
    pub new_meaning: &'static str,
}

/// Positional numeral system base used on tribute ledgers and eclipse almanacs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumeralBase {
    /// Duodecimal (base-12).
    Base12,
    /// Vigesimal (base-20).
    Base20,
}

impl NumeralBase {
    /// Numeric radix.
    pub fn radix(self) -> u32 {
        match self {
            Self::Base12 => 12,
            Self::Base20 => 20,
        }
    }

    /// Label string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Base12 => "base-12 (duodecimal)",
            Self::Base20 => "base-20 (vigesimal)",
        }
    }
}

/// Positional numeral system with generated digit roots and glyph symbols.
#[derive(Debug, Clone)]
pub struct NumeralSystem {
    /// Base (12 or 20).
    pub base: NumeralBase,
    /// Spoken proto-forms for digits `0..radix`.
    pub digit_words: Vec<Vec<PhonemeId>>,
}

impl NumeralSystem {
    /// Formats a non-negative integer into positional digit tokens joined by `-`.
    pub fn format_positional(&self, mut value: u32, inv: &PhonemeInventory) -> String {
        let radix = self.base.radix();
        if value == 0 {
            return inv.render_ascii(&self.digit_words[0]);
        }
        let mut digits = Vec::new();
        while value > 0 {
            let d = (value % radix) as usize;
            digits.push(inv.render_ascii(&self.digit_words[d]));
            value /= radix;
        }
        digits.reverse();
        digits.join("-")
    }
}

/// Generated ancestral proto-language.
#[derive(Debug, Clone)]
pub struct ProtoLanguage {
    /// Procedural civilization / language name (rendered ASCII).
    pub name: String,
    /// Active consonant IDs in the proto-language.
    pub consonants: Vec<PhonemeId>,
    /// Active vowel IDs in the proto-language.
    pub vowels: Vec<PhonemeId>,
    /// Core 48-concept lexicon mapping concept -> phoneme sequence.
    pub lexicon: BTreeMap<&'static str, Vec<PhonemeId>>,
    /// Positional numeral system.
    pub numerals: NumeralSystem,
}

/// Complete ground-truth diachronic evolution (kept hidden from the no-peek decoder).
#[derive(Debug, Clone)]
pub struct LanguageEvolution {
    /// Shared articulatory inventory.
    pub inventory: PhonemeInventory,
    /// Reconstructed ancestral proto-language.
    pub proto: ProtoLanguage,
    /// Ordered diachronic sound-shift rules.
    pub rules: Vec<SoundShiftRule>,
    /// Controlled semantic drifts in daughter lineages.
    pub semantic_shifts: Vec<SemanticShift>,
    /// Evolved lexicons keyed by `(Epoch, Dialect)`.
    pub lexicons: BTreeMap<(Epoch, Dialect), BTreeMap<&'static str, Vec<PhonemeId>>>,
    /// Name of the Coastal daughter dialect.
    pub coastal_name: String,
    /// Name of the Highland daughter dialect.
    pub highland_name: String,
}

impl LanguageEvolution {
    /// Retrieves the evolved word for `concept` at `(epoch, dialect)`.
    pub fn word(&self, epoch: Epoch, dialect: Dialect, concept: &str) -> &[PhonemeId] {
        self.lexicons
            .get(&(epoch, dialect))
            .and_then(|lex| lex.get(concept))
            .map(Vec::as_slice)
            .or_else(|| self.proto.lexicon.get(concept).map(Vec::as_slice))
            .unwrap_or(&[])
    }

    /// Generates an authentic ruler/scribe name using epoch-appropriate words.
    pub fn generate_person_name(&self, rng: &mut Rng, epoch: Epoch, dialect: Dialect) -> String {
        let prefixes = [
            "sun", "star", "river", "bronze", "stone", "oath", "ash", "wind",
        ];
        let suffixes = [
            "king", "queen", "voice", "salt", "bone", "gate", "sea", "fire",
        ];
        let p = prefixes[rng.range_usize(prefixes.len())];
        let s = suffixes[rng.range_usize(suffixes.len())];
        let w1 = self.inventory.render_ascii(self.word(epoch, dialect, p));
        let w2 = self.inventory.render_ascii(self.word(epoch, dialect, s));
        format!("{}-{}", capitalize(&w1), capitalize(&w2))
    }

    /// Returns ordered sound-shift rules active up through `(epoch, dialect)`.
    pub fn rules_for(&self, epoch: Epoch, dialect: Dialect) -> Vec<&SoundShiftRule> {
        self.rules
            .iter()
            .filter(|r| {
                let epoch_ok = r.epoch <= epoch;
                let dialect_ok = match dialect {
                    Dialect::Proto => r.dialect == Dialect::Proto,
                    Dialect::Coastal => matches!(r.dialect, Dialect::Proto | Dialect::Coastal),
                    Dialect::Highland => matches!(r.dialect, Dialect::Proto | Dialect::Highland),
                };
                epoch_ok && dialect_ok
            })
            .collect()
    }

    /// Returns single-segment, dialect-divergent rules that actually alter at least one word.
    /// Shared `Proto` rules (which affect Coastal and Highland equally) and vacuous rules are excluded.
    pub fn active_divergent_rules(&self) -> Vec<&SoundShiftRule> {
        let inv = &self.inventory;
        let base_lex = &self.proto.lexicon;
        let early_shared: Vec<&SoundShiftRule> = self
            .rules
            .iter()
            .filter(|r| r.epoch == Epoch::Early && r.dialect == Dialect::Proto)
            .collect();
        let early_lex = apply_rule_chain(base_lex, &early_shared, inv);

        let mut active = Vec::new();
        for dialect in [Dialect::Coastal, Dialect::Highland] {
            let mut current = early_lex.clone();
            for epoch in [Epoch::Middle, Epoch::Late] {
                for rule in self
                    .rules
                    .iter()
                    .filter(|r| r.epoch == epoch && r.dialect == dialect)
                {
                    let changed = current.values().any(|w| rule.apply(w, inv) != *w);
                    current = apply_rule_chain(&current, &[rule], inv);
                    if changed && rule.kind != RuleKind::Metathesis {
                        active.push(rule);
                    }
                }
            }
        }
        active
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
    }
}

/// Returns `true` if `prev` followed by `next` would merge visually into a digraph token
/// (`sh`, `ng`, `dh`, `gh`, `ch`) during greedy ASCII parsing.
fn forms_forbidden_digraph(prev: PhonemeId, next: PhonemeId, inv: &PhonemeInventory) -> bool {
    matches!(
        (inv.get(prev).ascii, inv.get(next).ascii),
        ("s", "h") | ("n", "g") | ("d", "h") | ("g", "h") | ("c", "h")
    )
}

/// Generates a complete proto-language and diachronic sound-shift evolution.
pub fn generate_evolution(rng: &mut Rng) -> LanguageEvolution {
    let inv = PhonemeInventory::standard();
    let proto_consonants = ["p", "t", "k", "m", "n", "s", "r", "l", "h"];
    let mut consonants: Vec<PhonemeId> = proto_consonants.iter().map(|t| inv.id(t)).collect();
    // Optional seed-selected extra stops/fricatives to vary feel across civilizations.
    let extras = ["b", "d", "g", "f"];
    for &extra in &extras {
        if rng.chance(0.55) {
            consonants.push(inv.id(extra));
        }
    }
    let vowels: Vec<PhonemeId> = ["a", "e", "i", "o", "u"]
        .iter()
        .map(|t| inv.id(t))
        .collect();
    let codas: Vec<PhonemeId> = ["n", "m", "r", "l", "t", "k", "s"]
        .iter()
        .map(|t| inv.id(t))
        .collect();

    let mut used_words: Vec<Vec<PhonemeId>> = Vec::new();
    let mut make_word = |rng: &mut Rng, max_syl: usize| -> Vec<PhonemeId> {
        for _ in 0..64 {
            let syls = if max_syl <= 1 {
                1
            } else {
                1 + rng.range_usize(max_syl)
            };
            let mut w = Vec::new();
            for s_idx in 0..syls {
                if s_idx > 0 || rng.chance(0.92) {
                    let mut onset = consonants[rng.range_usize(consonants.len())];
                    if let Some(&prev) = w.last() {
                        if forms_forbidden_digraph(prev, onset, &inv) {
                            onset = inv.id("t");
                        }
                    }
                    w.push(onset);
                }
                w.push(vowels[rng.range_usize(vowels.len())]);
                if rng.chance(0.38) {
                    w.push(codas[rng.range_usize(codas.len())]);
                }
            }
            if !used_words.contains(&w) {
                used_words.push(w.clone());
                return w;
            }
        }
        // Deterministic unique fallback if random sampling hits collisions.
        for &c1 in &consonants {
            for &v1 in &vowels {
                for &c2 in &codas {
                    let cand = vec![c1, v1, c2];
                    if !used_words.contains(&cand) {
                        used_words.push(cand.clone());
                        return cand;
                    }
                }
            }
        }
        vec![consonants[0], vowels[0], codas[0]]
    };

    let mut lexicon = BTreeMap::new();
    for &concept in &CORE_CONCEPTS {
        let word = make_word(rng, 3);
        lexicon.insert(concept, word);
    }

    let base = if rng.chance(0.5) {
        NumeralBase::Base12
    } else {
        NumeralBase::Base20
    };
    let mut digit_words = Vec::with_capacity(base.radix() as usize);
    for _ in 0..base.radix() {
        digit_words.push(make_word(rng, 2));
    }
    let numerals = NumeralSystem { base, digit_words };

    let civ_stem = inv.render_ascii(&make_word(rng, 2));
    let coast_tag = inv.render_ascii(&make_word(rng, 2));
    let high_tag = inv.render_ascii(&make_word(rng, 2));
    let proto_name = format!("Old {}", capitalize(&civ_stem));
    let coastal_name = format!("{} (Coastal)", capitalize(&coast_tag));
    let highland_name = format!("{} (Highland)", capitalize(&high_tag));

    let proto = ProtoLanguage {
        name: proto_name,
        consonants,
        vowels,
        lexicon: lexicon.clone(),
        numerals,
    };

    let rules = build_sound_shifts(rng, &inv);
    let semantic_shifts = build_semantic_shifts(rng);

    let mut lexicons = BTreeMap::new();
    lexicons.insert((Epoch::Early, Dialect::Proto), lexicon.clone());

    // Early -> Middle shared proto changes, then split into Coastal and Highland.
    let early_shared: Vec<&SoundShiftRule> = rules
        .iter()
        .filter(|r| r.epoch == Epoch::Early && r.dialect == Dialect::Proto)
        .collect();
    let early_evolved = apply_rule_chain(&lexicon, &early_shared, &inv);
    lexicons.insert((Epoch::Early, Dialect::Coastal), early_evolved.clone());
    lexicons.insert((Epoch::Early, Dialect::Highland), early_evolved.clone());

    let middle_coastal_rules: Vec<&SoundShiftRule> = rules
        .iter()
        .filter(|r| {
            r.epoch == Epoch::Middle && matches!(r.dialect, Dialect::Proto | Dialect::Coastal)
        })
        .collect();
    let middle_highland_rules: Vec<&SoundShiftRule> = rules
        .iter()
        .filter(|r| {
            r.epoch == Epoch::Middle && matches!(r.dialect, Dialect::Proto | Dialect::Highland)
        })
        .collect();

    let middle_coastal = apply_rule_chain(&early_evolved, &middle_coastal_rules, &inv);
    let middle_highland = apply_rule_chain(&early_evolved, &middle_highland_rules, &inv);
    lexicons.insert((Epoch::Middle, Dialect::Coastal), middle_coastal.clone());
    lexicons.insert((Epoch::Middle, Dialect::Highland), middle_highland.clone());
    lexicons.insert((Epoch::Middle, Dialect::Proto), early_evolved.clone());

    let late_coastal_rules: Vec<&SoundShiftRule> = rules
        .iter()
        .filter(|r| {
            r.epoch == Epoch::Late && matches!(r.dialect, Dialect::Proto | Dialect::Coastal)
        })
        .collect();
    let late_highland_rules: Vec<&SoundShiftRule> = rules
        .iter()
        .filter(|r| {
            r.epoch == Epoch::Late && matches!(r.dialect, Dialect::Proto | Dialect::Highland)
        })
        .collect();

    let late_coastal = apply_rule_chain(&middle_coastal, &late_coastal_rules, &inv);
    let late_highland = apply_rule_chain(&middle_highland, &late_highland_rules, &inv);
    lexicons.insert((Epoch::Late, Dialect::Coastal), late_coastal);
    lexicons.insert((Epoch::Late, Dialect::Highland), late_highland);
    lexicons.insert((Epoch::Late, Dialect::Proto), early_evolved);

    LanguageEvolution {
        inventory: inv,
        proto,
        rules,
        semantic_shifts,
        lexicons,
        coastal_name,
        highland_name,
    }
}

fn build_sound_shifts(rng: &mut Rng, inv: &PhonemeInventory) -> Vec<SoundShiftRule> {
    let mut rules = Vec::new();

    // Early shared rule: nasal assimilation.
    let nasal_src = inv.id("n");
    if rng.chance(0.5) {
        rules.push(SoundShiftRule {
            kind: RuleKind::NasalAssimilation,
            epoch: Epoch::Early,
            dialect: Dialect::Proto,
            source: nasal_src,
            target: Some(inv.id("m")),
            env: Environment::BeforeBilabial,
        });
    } else {
        rules.push(SoundShiftRule {
            kind: RuleKind::NasalAssimilation,
            epoch: Epoch::Early,
            dialect: Dialect::Proto,
            source: nasal_src,
            target: Some(inv.id("ng")),
            env: Environment::BeforeVelar,
        });
    }

    // Middle Coastal: intervocalic lenition of stops.
    let lenition_pairs = if rng.chance(0.5) {
        [("p", "b"), ("t", "d")]
    } else {
        [("t", "d"), ("k", "g")]
    };
    for (s, t) in lenition_pairs {
        rules.push(SoundShiftRule {
            kind: RuleKind::Lenition,
            epoch: Epoch::Middle,
            dialect: Dialect::Coastal,
            source: inv.id(s),
            target: Some(inv.id(t)),
            env: Environment::Intervocalic,
        });
    }

    // Middle Highland: palatalization + vowel raising shift.
    let pal_pair = if rng.chance(0.5) {
        ("k", "ch")
    } else {
        ("s", "sh")
    };
    rules.push(SoundShiftRule {
        kind: RuleKind::Palatalization,
        epoch: Epoch::Middle,
        dialect: Dialect::Highland,
        source: inv.id(pal_pair.0),
        target: Some(inv.id(pal_pair.1)),
        env: Environment::BeforeFrontVowel,
    });
    let vowel_pair = match rng.range_usize(3) {
        0 => ("a", "e"),
        1 => ("e", "i"),
        _ => ("o", "u"),
    };
    rules.push(SoundShiftRule {
        kind: RuleKind::VowelShift,
        epoch: Epoch::Middle,
        dialect: Dialect::Highland,
        source: inv.id(vowel_pair.0),
        target: Some(inv.id(vowel_pair.1)),
        env: Environment::Unconditional,
    });

    // Late Coastal: spirantization/second lenition + word-final erosion.
    let second_lenition = match rng.range_usize(3) {
        0 => ("b", "v"),
        1 => ("d", "dh"),
        _ => ("g", "gh"),
    };
    rules.push(SoundShiftRule {
        kind: RuleKind::Lenition,
        epoch: Epoch::Late,
        dialect: Dialect::Coastal,
        source: inv.id(second_lenition.0),
        target: Some(inv.id(second_lenition.1)),
        env: Environment::Intervocalic,
    });
    let drop_coda = if rng.chance(0.5) { "t" } else { "k" };
    rules.push(SoundShiftRule {
        kind: RuleKind::FinalErosion,
        epoch: Epoch::Late,
        dialect: Dialect::Coastal,
        source: inv.id(drop_coda),
        target: None,
        env: Environment::WordFinal,
    });

    // Late Highland: liquid metathesis + vowel shift.
    rules.push(SoundShiftRule {
        kind: RuleKind::Metathesis,
        epoch: Epoch::Late,
        dialect: Dialect::Highland,
        source: inv.id("r"),
        target: None,
        env: Environment::LiquidCluster,
    });
    let high_vowel = if vowel_pair.0 == "o" {
        ("a", "o")
    } else {
        ("o", "u")
    };
    rules.push(SoundShiftRule {
        kind: RuleKind::VowelShift,
        epoch: Epoch::Late,
        dialect: Dialect::Highland,
        source: inv.id(high_vowel.0),
        target: Some(inv.id(high_vowel.1)),
        env: Environment::Unconditional,
    });

    rules
}

fn build_semantic_shifts(rng: &mut Rng) -> Vec<SemanticShift> {
    let candidates: [(&'static str, &'static str); 6] = [
        ("river", "border"),
        ("ash", "winter"),
        ("oath", "debt"),
        ("star", "omen"),
        ("bread", "wages"),
        ("shadow", "ancestor"),
    ];
    let mut indices: Vec<usize> = (0..candidates.len()).collect();
    rng.shuffle(&mut indices);
    vec![
        SemanticShift {
            dialect: Dialect::Coastal,
            concept: candidates[indices[0]].0,
            new_meaning: candidates[indices[0]].1,
        },
        SemanticShift {
            dialect: Dialect::Highland,
            concept: candidates[indices[1]].0,
            new_meaning: candidates[indices[1]].1,
        },
    ]
}

fn apply_rule_chain(
    lexicon: &BTreeMap<&'static str, Vec<PhonemeId>>,
    rules: &[&SoundShiftRule],
    inv: &PhonemeInventory,
) -> BTreeMap<&'static str, Vec<PhonemeId>> {
    let mut next = BTreeMap::new();
    for (&concept, word) in lexicon {
        let mut current = word.clone();
        for rule in rules {
            current = rule.apply(&current, inv);
        }
        next.insert(concept, current);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_has_unique_ascii_tokens_and_round_trips_words() {
        let inv = PhonemeInventory::standard();
        assert_eq!(inv.all().len(), 25);
        let mut seen = BTreeMap::new();
        for p in inv.all() {
            assert!(
                seen.insert(p.ascii, p.id).is_none(),
                "duplicate {}",
                p.ascii
            );
        }
        let parsed = inv.parse_ascii_word("shatung").expect("valid word");
        assert_eq!(inv.render_ascii(&parsed), "shatung");
        assert_eq!(parsed.len(), 5); // sh, a, t, u, ng
        assert!(inv.parse_ascii_word("qxy").is_none());
        assert!(inv.parse_ascii_word("").is_none());
    }

    #[test]
    fn feature_distance_is_symmetric_and_phonologically_ordered() {
        let inv = PhonemeInventory::standard();
        let p = inv.get(inv.id("p"));
        let b = inv.get(inv.id("b"));
        let k = inv.get(inv.id("k"));
        let a = inv.get(inv.id("a"));
        assert_eq!(feature_distance(p, p), 0.0);
        assert!((feature_distance(p, b) - feature_distance(b, p)).abs() < 1e-12);
        assert!(feature_distance(p, b) < feature_distance(p, k));
        assert!(feature_distance(p, k) < feature_distance(p, a));
        assert_eq!(feature_distance(p, a), 1.0);
    }

    #[test]
    fn evolution_contains_all_rule_families_and_diverges_dialects() {
        let mut rng = Rng::new(2026);
        let evo = generate_evolution(&mut rng);
        let has_kind = |k: RuleKind| evo.rules.iter().any(|r| r.kind == k);
        assert!(has_kind(RuleKind::Lenition));
        assert!(has_kind(RuleKind::VowelShift));
        assert!(has_kind(RuleKind::Palatalization));
        assert!(has_kind(RuleKind::FinalErosion));
        assert!(has_kind(RuleKind::NasalAssimilation));
        assert!(has_kind(RuleKind::Metathesis));
        assert_eq!(evo.proto.lexicon.len(), CORE_CONCEPTS.len());
        assert_eq!(evo.semantic_shifts.len(), 2);

        let coastal = evo.lexicons.get(&(Epoch::Late, Dialect::Coastal)).unwrap();
        let highland = evo.lexicons.get(&(Epoch::Late, Dialect::Highland)).unwrap();
        let diffs = CORE_CONCEPTS
            .iter()
            .filter(|&&c| coastal.get(c) != highland.get(c))
            .count();
        assert!(diffs > 10, "expected dialect divergence, got {diffs} diffs");
    }

    #[test]
    fn numeral_formatter_handles_zero_and_multi_digit_values() {
        let mut rng = Rng::new(77);
        let evo = generate_evolution(&mut rng);
        let zero = evo.proto.numerals.format_positional(0, &evo.inventory);
        assert!(!zero.is_empty());
        let big = evo.proto.numerals.format_positional(145, &evo.inventory);
        assert!(big.contains('-'));
    }
}
