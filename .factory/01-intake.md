# Stage 1: Intake — `epigraph`

## Concept

**`epigraph`** is a procedural dead-civilization archaeology, historical linguistics (diachronic conlang), and archaeological taphonomy engine built as a zero-dependency pure-Rust CLI.

Given any `u64` seed, `epigraph` synthesizes an entire vanished civilization from scratch:
1. **Proto-language & articulatory phonology**: generates a phoneme inventory grounded in articulatory features (place, manner, voicing, vowel height/backness/roundness), phonotactic syllable rules, a positional base-12/base-20 numeral system, and a core lexicon of 48 semantic concepts.
2. **Diachronic sound-shift engine**: evolves the proto-language across three historical epochs (`Early -> Middle -> Late`) and splits it into two daughter dialects (`Coastal` and `Highland`) via ordered phonological rules (intervocalic lenition, vowel raising, palatalization, final-consonant erosion, nasal assimilation, metathesis) plus controlled semantic drift.
3. **Civilization timeline & stratigraphy**: simulates 600–1,000 years across six stratigraphic layers (deepest = oldest), generating rulers named in the epoch-appropriate language, dynasties, droughts, harvests, schisms, treaties, and solar eclipses computed from a deterministic synodic/saros cycle.
4. **Inscribed artifacts & physical taphonomy**: produces weathered inscriptions (`Stele`, `Ledger`, `Almanac`, `Lament`, and bilingual `Colophon` boundary stones) subjected to scribal copying errors (typos, haplography, dittography) and deterministic physical damage (erosion bands, limestone spalling, soot char, corner fractures) with tracked damage ratios and preserved ground truth.
5. **Featural glyph script & SVG/ASCII rendering**: renders each phoneme as a geometric articulatory glyph in terminal Unicode plates and exports standalone chiseled vector SVG museum plates (`export-svg`).
6. **Cryptolinguistic cognate miner & decipherment grader**: mines likely cognates using phonological feature-weighted edit distance (without peeking at ground truth), infers candidate sound-correspondence rules, runs an automated comparative reconstruction solver (`decode --auto`), and grades human-submitted hypotheses (`--rule "p>b"`, `--proto "sun=form"`) against the buried truth.

## Why This Concept

- Completely absent from all 36 existing repositories on `MiguelGonzalezAlvarez` (no clichés: not a todo app, dashboard, chatbot, CRUD app, or generic game).
- Blends historical linguistics, computational archaeology, procedural world-building, taphonomy simulation, featural typography, and cryptanalysis into a cohesive, genuinely original CLI tool.
- Every subsystem has crisp, deterministic, mathematically testable invariants.

## Chosen Language & Rationale

- **Language**: **Rust** (strictly pure `std`, zero external crates, `#![forbid(unsafe_code)]`).
- **Why not Blood**: `blood-lang.org` could not be resolved from this container's DNS, so the Blood toolchain could not be installed here.
- **Why Rust over Java for Run #1**: Algebraic data types (`enum`) and exhaustive pattern matching model articulatory phonemes, sound-shift rules, stratigraphic events, and artifact damage cleanly; `cargo` + `clippy` + `rustfmt` + `cargo test` provide strict automated verification with zero network fetches. The ledger will explicitly recommend rotating to **Java** (or **Blood** if reachable) on Run #2.

## Constraints

- Exclusively Rust (`std` only; zero third-party crate dependencies; no Python/JS/shell runtime scripts).
- `#![forbid(unsafe_code)]` at crate root.
- 100% deterministic for a given `(seed, years, damage)` tuple across runs.
- Zero network calls; offline-first execution.
- Clean formatting (`cargo fmt --check`), zero Clippy warnings (`cargo clippy --all-targets -- -D warnings`), zero compiler warnings, 100% passing unit & integration tests.

## Acceptance Criteria

- [ ] **AC-1 (Strict Language & Zero Dependencies)**: Entire codebase is pure Rust (`std` only, empty `[dependencies]` in `Cargo.toml`, `#![forbid(unsafe_code)]`), with zero source files in other programming languages.
- [ ] **AC-2 (Deterministic World & Phonology Generation)**: Same `--seed`, `--years`, and `--damage` always produce byte-for-byte identical output in both text and JSON modes; distinct seeds produce distinct proto-languages, civilizations, and artifacts.
- [ ] **AC-3 (Diachronic Sound Shifts & Dialects)**: Proto-language evolves across `Early`, `Middle`, and `Late` epochs into divergent `Coastal` and `Highland` dialects using documented ordered phonological rules (at least lenition, vowel shift, palatalization, and final erosion) plus semantic drift; rule chains are auditable via `inspect --reveal` and JSON output.
- [ ] **AC-4 (Stratigraphy & Artifacts)**: `excavate` produces 6 ordered stratigraphic layers (deepest = oldest) spanning the configured years, containing at least all 5 artifact types (`Stele`, `Ledger`, `Almanac`, `Lament`, and bilingual `Colophon`) with non-empty numeral tallies and eclipse cycle records.
- [ ] **AC-5 (Scribal Errors & Taphonomy)**: Artifacts undergo deterministic scribal copying perturbations and physical taphonomic damage honoring the configured `--damage` fraction (with `damage=0.0` yielding intact inscriptions and higher damage increasing lacuna fraction monotonically within tolerance), while preserving ground-truth text for `--reveal` and grading.
- [ ] **AC-6 (No-Peek Cognate Mining & Reconstruction)**: `cognates` and `decode --auto` operate strictly on *damaged surface inscriptions and bilingual colophons* (never reading the hidden ground-truth sound-shift list or proto-lexicon) using phonological feature-weighted edit distance, producing ranked cognate pairs, correspondence counts, and accuracy metrics against truth only during final scoring.
- [ ] **AC-7 (Interactive Hypothesis Grading)**: `decode` accepts user-supplied `--rule "src>dst"` and `--proto "concept=form"` hypotheses, rejects malformed arguments with non-zero exit codes and actionable stderr messages, and reports precision, recall, F1/similarity, and a decipherment rank.
- [ ] **AC-8 (Terminal Plates & SVG Museum Export)**: `inspect` renders a weathered Unicode tablet plate with featural glyph representations, carbon-14 band, and stratum metadata; `export-svg` writes a valid, well-formed standalone SVG file (proper XML escaping, chiseled tablet geometry, cracks, and featural glyphs) with zero unescaped user/glyph characters.
- [ ] **AC-9 (CLI Ergonomics & Error Handling)**: All subcommands (`excavate`, `inspect`, `cognates`, `decode`, `export-svg`, `help`, `--version`) work cleanly; invalid flags, unknown shards, out-of-range damage/years, and malformed rules return clear error messages on `stderr` and non-zero exit codes without panicking.
- [ ] **AC-10 (Documentation & Verification)**: Comprehensive `README.md` (concept, architecture, build/run/test commands, verbatim sample output, factory lifecycle links), all `.factory/` artifacts populated, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release` all pass with exit code 0.
