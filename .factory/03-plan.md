# Stage 3: Implementation Plan — `epigraph`

> **For agentic workers:** Pure-`std` Rust prototype implementing all Acceptance Criteria (AC-1 through AC-10) from `.factory/01-intake.md` with TDD verification and strict isolation between surface artifacts and ground truth.

**Goal:** Build `epigraph`, a zero-dependency pure-Rust CLI that procedurally simulates a vanished civilization, evolves a diachronic conlang across epochs and dialects, inscribes and weathers archaeological tablets, exports Unicode and chiseled SVG museum plates, mines cognates without peeking at ground truth, and grades user decipherment hypotheses.

**Architecture:** Modular Rust library (`src/lib.rs`) exposing focused pure-`std` domain modules (`rng`, `phonology`, `history`, `artifacts`, `script`, `decoder`, `json`, `cli`) with a thin `src/main.rs` entrypoint and integration test suite under `tests/cli_integration.rs`. Internal linguistic units are typed `PhonemeId` indices (`u8`) rather than raw UTF-8 strings; surface-only `SurfaceArtifact` structs prevent ground-truth leakage into cognate mining and auto-reconstruction.

**Tech Stack:** Rust 2021 edition, `rustc 1.100.0`, `cargo 1.100.0`, `clippy`, `rustfmt`, `std` only (zero external crates).

**Spec:** `.factory/01-intake.md` (Issue `#1`) and `.factory/02-triage.md`.

## Global Constraints

- Exclusively Rust (`std` only; empty `[dependencies]` in `Cargo.toml`; zero runtime scripts in other languages).
- `#![forbid(unsafe_code)]` in `src/lib.rs` and `src/main.rs`.
- Zero `HashMap` / `HashSet` in domain state or serialization (`BTreeMap` / `BTreeSet` / `Vec` only).
- 100% deterministic for any `(seed: u64, years: u32, damage: f64)` tuple.
- Zero network calls; offline-first execution.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release` must all exit 0.

## Review Focus

1. `seed = 0` and `seed = u64::MAX` must not degenerate, panic, or collide (`rng` + full `excavate` test).
2. `damage = 0.0` produces zero physical lacunae and `damage_a < damage_b` preserves strict monotonic lacuna subsets (`artifacts` test).
3. `decoder::mine_cognates` and `decoder::auto_reconstruct` cannot accept ground truth types at compile time, and must handle heavily eroded colophons gracefully without panicking (`decoder` test).
4. `script::xml_escape` escapes `<`, `>`, `&`, `"`, and `'` cleanly, and `export-svg` outputs balanced well-formed SVG with finite coordinates (`script` test).
5. Malformed CLI arguments (`--damage NaN`, `--damage 1.5`, `--years 50`, `--rule "a>>b"`, `--rule ">b"`, `--proto "=abc"`, unknown shard IDs, duplicate `--rule` flags) return non-zero exit codes with actionable `stderr` messages and never panic (`cli` + integration tests).

## File Structure

- `Cargo.toml` — package metadata (`epigraph` v0.1.0, edition 2021, empty `[dependencies]`, strict lints).
- `src/lib.rs` — `#![forbid(unsafe_code)]`, module declarations, top-level `SiteConfig` / `ExcavationSite` orchestration (`excavate(config) -> ExcavationSite`).
- `src/rng.rs` — `Rng` (deterministic `SplitMix64` PRNG with stream derivation `derive(&self, salt: u64) -> Rng`, `next_u64`, `next_f64`, `range_usize`, `range_u32`, `choose`, `shuffle`).
- `src/phonology.rs` — Articulatory features (`Place`, `Manner`, `VowelHeight`, `VowelBackness`), `Phoneme`, `PhonemeId`, `PhonemeInventory`, `RuleKind` (`Lenition`, `VowelShift`, `Palatalization`, `FinalErosion`, `NasalAssimilation`, `Metathesis`), `SoundShiftRule`, `Environment`, `Dialect` (`Proto`, `Coastal`, `Highland`), `Epoch` (`Early`, `Middle`, `Late`), `NumeralSystem` (Base-12 / Base-20), `SemanticConcept` (48 core concepts), `SemanticShift`, `Lexicon`, `ProtoLanguage`, `LanguageEvolution`, and `feature_distance(a, b) -> f64`.
- `src/history.rs` — `Stratum` (6 layers deepest = oldest), `HistoricalEvent`, `Ruler`, `EclipseRecord` (deterministic synodic/saros-inspired cycle), `CivilizationHistory`, `simulate_history(rng, years, evolution) -> CivilizationHistory`.
- `src/artifacts.rs` — `ArtifactKind` (`Stele`, `Ledger`, `Almanac`, `Lament`, `Colophon`), `ScribalEdit`, `DamageKind` (`Erosion`, `Spalling`, `Char`, `Fracture`), `GlyphSlot` (`Intact(PhonemeId)` / `Lacuna(DamageKind)`), `SurfaceWord`, `ColophonPair`, `Artifact` (full record including ground truth), `SurfaceArtifact` (strict no-peek surface view), `generate_artifacts(rng, damage, evolution, history) -> Vec<Artifact>`, `to_surface(&Artifact) -> SurfaceArtifact`.
- `src/script.rs` — `glyph_char(&Phoneme) -> char` (articulatory geometric Unicode mapping), `render_tablet_ascii(&Artifact, reveal: bool) -> String`, `render_strata_ascii(&ExcavationSite) -> String`, `render_tablet_svg(&Artifact) -> String`, `xml_escape(&str) -> String`.
- `src/decoder.rs` — `CognatePair`, `Correspondence`, `RuleHypothesis`, `ProtoHypothesis`, `HypothesisScore`, `AutoReconstruction`, `DeciphermentRank`, `parse_rule_hypothesis(&str) -> Result<RuleHypothesis, String>`, `parse_proto_hypothesis(&str) -> Result<ProtoHypothesis, String>`, `weighted_edit_distance(&[Option<PhonemeId>], &[Option<PhonemeId>], &PhonemeInventory) -> f64`, `mine_cognates(&[SurfaceArtifact], &PhonemeInventory, limit: usize) -> Vec<CognatePair>`, `infer_correspondences(&[SurfaceArtifact], &PhonemeInventory) -> Vec<Correspondence>`, `auto_reconstruct(&[SurfaceArtifact], &PhonemeInventory) -> AutoReconstruction`, `grade_hypotheses(&[RuleHypothesis], &[ProtoHypothesis], &LanguageEvolution) -> HypothesisScore`.
- `src/json.rs` — Pure-`std` deterministic JSON value builder/serializer (`JsonValue`, `escape_json_string`, `to_json_string`, `site_summary_json`, `artifact_json`, `cognates_json`, `score_json`).
- `src/cli.rs` — `Command` enum (`Excavate`, `Inspect`, `Cognates`, `Decode`, `ExportSvg`, `Help`, `Version`), `CliError`, `OutputFormat`, `parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Command, CliError>`, `run_command(cmd: Command) -> Result<String, CliError>` (writing SVG file on `ExportSvg`), plus `format_help()`.
- `src/main.rs` — `#![forbid(unsafe_code)]`, delegates `std::env::args().skip(1)` to `cli::parse_args` + `cli::run_command`, exits `0` on success, `2` on usage errors, `1` on IO/runtime errors.
- `tests/cli_integration.rs` — End-to-end tests invoking the compiled `epigraph` binary across every subcommand, determinism checks, JSON sanity, SVG generation + XML balance validation, no-peek solver sanity, and error exit codes.
- `README.md` — Concept, architecture, sound-shift model, CLI command guide, verbatim sample output, SVG preview notes, build/test instructions, and factory lifecycle links.

## Execution Tasks

### Task 1: Scaffold `Cargo.toml`, `src/rng.rs`, and `src/json.rs`
- **Produces:** `Rng` with `SplitMix64` and stream derivation; `JsonValue` deterministic serializer (`BTreeMap`-backed).
- **Tests:** `seed = 0` and `u64::MAX` distinctness, stream independence, range bounds, JSON string escaping of `"`, `\`, control chars (`\n`, `\t`, `\x08`), and Unicode.

### Task 2: Phonology & Diachronic Sound-Shift Engine (`src/phonology.rs`)
- **Consumes:** `Rng`.
- **Produces:** `PhonemeInventory` (20+ phonemes covering stops, fricatives, nasals, liquids, vowels with place/manner/voicing/height/backness), `ProtoLanguage` (48 concepts, base-12/base-20 `NumeralSystem`), `LanguageEvolution` (ordered rules across `Early -> Middle -> Late` producing `Coastal` and `Highland` dialects + `SemanticShift`s), `feature_distance`.
- **Tests:** Inventory invariants (all ASCII transliterations unique), determinism, all 4+ required rule families (`Lenition`, `VowelShift`, `Palatalization`, `FinalErosion`, `NasalAssimilation`, `Metathesis`) present and firing on word sets, dialect divergence (`Coastal != Highland` on core lexicon), `feature_distance` metric properties (identity = 0, symmetry, voicing closeness < consonant-vowel distance), numeral formatting round-trip.

### Task 3: Civilization History & Stratigraphy (`src/history.rs`)
- **Consumes:** `Rng`, `LanguageEvolution`.
- **Produces:** `CivilizationHistory` with exactly 6 `Stratum` records (stratum 0 = deepest/oldest, stratum 5 = shallowest/youngest) covering `[0, years]`, epoch-named rulers, historical events, and synodic/saros `EclipseRecord`s.
- **Tests:** 6 contiguous strata covering `years = 200`, `800`, and `5000`; chronological ordering; ruler names derived from matching epoch dialect; non-empty eclipse cycle records with monotonic year indices.

### Task 4: Artifacts, Scribal Copying & Monotonic Taphonomy (`src/artifacts.rs`)
- **Consumes:** `Rng`, `LanguageEvolution`, `CivilizationHistory`.
- **Produces:** `Artifact` records (all 5 kinds: `Stele`, `Ledger`, `Almanac`, `Lament`, bilingual `Colophon`), `SurfaceArtifact` projection stripping ground truth, scribal copy chain perturbations, and per-glyph physical erosion masks.
- **Tests:** All 5 artifact kinds present; `damage = 0.0` yields `0` physical lacunae; `damage = 1.0` yields all text slots damaged while header stays intact; monotonicity (`damaged_set(0.2) ⊆ damaged_set(0.5) ⊆ damaged_set(0.8)`); `Colophon` contains bilingual `(Coastal, Highland)` pairs; `SurfaceArtifact` omits hidden fields by type design.

### Task 5: Articulatory Glyph Script & ASCII/SVG Renderer (`src/script.rs`)
- **Consumes:** `ExcavationSite`, `Artifact`, `PhonemeInventory`.
- **Produces:** `glyph_char`, `render_strata_ascii`, `render_tablet_ascii(artifact, reveal)`, `render_tablet_svg(artifact)`, `xml_escape`.
- **Tests:** Every phoneme maps to a non-control printable geometric Unicode glyph; `render_tablet_ascii` shows lacuna markers when damaged and ground truth only when `reveal = true`; `xml_escape` handles `<>&"'`; `render_tablet_svg` begins with `<?xml` / `<svg`, ends with `</svg>`, contains no `NaN`/`inf`, and balances XML tags cleanly.

### Task 6: No-Peek Cognate Miner, Auto-Solver & Grader (`src/decoder.rs`)
- **Consumes:** `&[SurfaceArtifact]`, `&PhonemeInventory`, `LanguageEvolution` (ONLY in `grade_hypotheses`).
- **Produces:** `weighted_edit_distance`, `mine_cognates`, `infer_correspondences`, `auto_reconstruct`, `parse_rule_hypothesis`, `parse_proto_hypothesis`, `grade_hypotheses`, `DeciphermentRank`.
- **Tests:** Feature-weighted distance ranks voicing pair closer than stop-vowel pair; `mine_cognates` handles empty slices and heavily damaged artifacts; `auto_reconstruct` runs purely on `SurfaceArtifact`s and yields valid rules/correspondences with non-zero precision/similarity on low damage; `grade_hypotheses` deduplicates duplicate rules (no precision/recall > 1.0); malformed rule/proto syntax returns `Err`; `DeciphermentRank` thresholds verified.

### Task 7: Library Orchestration, CLI, Integration Tests & Documentation (`src/lib.rs`, `src/cli.rs`, `src/main.rs`, `tests/cli_integration.rs`, `README.md`)
- **Consumes:** All domain modules.
- **Produces:** Complete CLI binary (`excavate`, `inspect`, `cognates`, `decode`, `export-svg`, `help`, `--version`), comprehensive integration tests, and rich `README.md` with verbatim output.
- **Tests:** Full CLI integration suite verifying determinism across runs, different seeds producing distinct output, JSON structure, SVG file creation + escaping, invalid CLI flags/values exiting non-zero cleanly without panics.

### Task 8: Verification & PR Creation
- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release`.
- Run sample CLI commands (`excavate`, `inspect`, `inspect --reveal`, `cognates`, `decode --auto`, `export-svg`) and verify outputs verbatim.
- Record exact outputs in `.factory/04-build-evidence.md`.
- Commit, push `feat/initial-prototype`, and open PR referencing `Closes #1`.
