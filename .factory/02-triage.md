# Stage 2: Triage — `epigraph`

## Classification & Scope

- **Type**: Greenfield feature build (Run #1 of AI Imagination Factory)
- **Complexity**: Medium-High (6 cohesive domain subsystems, zero external dependencies)
- **Target Issue**: `#1` (`Intake: Build epigraph — Procedural Dead-Civilization Archaeology & Diachronic Conlang Engine`)
- **Language**: Pure Rust (`std` only, Edition 2021, `#![forbid(unsafe_code)]`)

## Toolchain Verification (Cloud Container)

Verified on Linux container prior to implementation:
- `rustc 1.100.0` (0ef1bc386 2026-11-09)
- `cargo 1.100.0` (3acc79c0c 2026-11-05)
- `clippy 0.1.100` (0ef1bc3860 2026-11-09)
- `rustfmt 1.11.0-stable` (0ef1bc3860 2026-11-09)
- Blood (`blood-lang.org`): DNS unreachable (`curl: (6) Could not resolve host: blood-lang.org`) — documented for future runs.
- Java (`openjdk 21.0.13.0.3`, `javac 21.0.13.0.3`): available and recommended for Run #2 rotation.
- Zero external crates required — immune to offline/registry restrictions and reproducible forever.

## Architectural Approaches Considered

1. **Monolithic single-file CLI (`src/main.rs`)**:
   - Rejected: makes independent unit testing of phonology, taphonomy, SVG escaping, and cognate mining tangled and harder to audit during PR review.
2. **External-crate ecosystem (`clap`, `serde`, `rand`, `svg`)**:
   - Rejected: violates strict offline/zero-dependency reproducibility, slows cold builds, and introduces unnecessary supply-chain surface for a self-contained CLI.
3. **Pure-`std` modular library + thin CLI binary (`src/lib.rs` + domain modules + `src/main.rs`)** *(Selected)*:
   - Clean separation of concerns: `rng`, `phonology`, `history`, `artifacts`, `script`, `decoder`, `json`, `cli`.
   - Allows comprehensive unit tests inside modules, integration tests exercising the compiled binary and public API, and `#![forbid(unsafe_code)]`.

## Technical Risks & Mitigations

1. **Risk: UTF-8 multi-byte panics when indexing phonemes or applying sound shifts**
   - *Mitigation*: Represent words internally as `Vec<PhonemeId>` (typed token indices into the language's `PhonemeInventory`) rather than raw `String`s! Surface orthography (`String` in ASCII-safe transliteration + IPA display) is rendered only on output. This eliminates multi-byte bugs AND makes phoneme-level feature distance, sound shifts, scribal errors, and glyph mapping exact and bug-free.
2. **Risk: Taphonomy monotonicity & intact boundary (`damage = 0.0`)**
   - *Mitigation*: Compute per-glyph erosion deterministically from a pre-assigned uniform score `u in [0.0, 1.0)` drawn from a dedicated artifact taphonomy PRNG stream (derived purely from `(seed, shard_id)`). A glyph is damaged iff `u < threshold`. This mathematically guarantees:
     - `damage == 0.0` => zero physical lacunae (`0.0` observed damage).
     - `damage_a < damage_b` => the set of damaged glyphs at `damage_a` is a strict superset-free subset of those at `damage_b` (perfect monotonicity!).
     - Note: keep scribal copying errors distinct from physical taphonomy (and controlled clearly so `damage=0.0` leaves the stone physically intact, with metadata clearly reporting both `scribal_edits` and `lacuna_ratio`).
3. **Risk: Ground-truth leakage in `cognates` and `decode --auto`**
   - *Mitigation*: Enforce architectural isolation! `decoder::mine_cognates` and `decoder::auto_reconstruct` take **only** `&[SurfaceArtifact]` (a stripped view struct containing shard ID, epoch label, dialect, damaged token lines, and bilingual colophon gloss pairs — **zero** reference to `ProtoLanguage`, `SoundShift`, or `ground_truth_lines`). Ground truth is passed exclusively to `decoder::grade_hypotheses` after reconstruction finishes.
4. **Risk: Phonological feature-weighted edit distance edge cases**
   - *Mitigation*: Handle empty strings, lacuna wildcard tokens (`None` / `[?]`), identical tokens (cost `0.0`), and distinct classes (consonant-vowel substitution high penalty vs. voicing/place change small penalty). Normalize similarity into `[0.0, 1.0]`.
5. **Risk: SVG injection / malformed XML**
   - *Mitigation*: Route all text elements, titles, legends, and attributes through `xml_escape(&str)`. Include a unit test feeding `<>&"'` characters and asserting well-formed output. Ensure deterministic finite coordinates (no `NaN`/`inf`).
6. **Risk: CLI edge-case inputs (`NaN`, negative damage, damage > 1.0, years < 200 or > 5000, malformed rules like `"a>>b"` or `">b"`, unknown flags, unknown shard IDs)**
   - *Mitigation*: Explicit validation in `cli.rs` returning `Result<Command, CliError>` with descriptive stderr output and exit code `2` for usage errors (exit code `1` for runtime/IO errors). Never `.unwrap()` on user input.
7. **Risk: Non-deterministic iteration order (`HashMap`)**
   - *Mitigation*: Use `BTreeMap` / `BTreeSet` / `Vec` everywhere in domain logic and serialization. Zero `HashMap` / `HashSet` usage in deterministic pipelines.

## Edge Cases Pinpointed

- `seed = 0` and `seed = u64::MAX` (SplitMix64 handles all 64-bit seeds identically with no stuck-zero state).
- `damage = 0.0`, `damage = 0.35`, `damage = 1.0` (even at `1.0`, monument header metadata remains inspectable without division-by-zero).
- `years = 200` (minimum) and `years = 5000` (maximum), verifying 6 non-overlapping strata still cover the full span.
- Single-phoneme words and empty glosses in `decode --proto`.
- Bilingual `Colophon` stones where partial taphonomy obscures one side of a pair (skipped cleanly by no-peek solver without panicking).
- Duplicate `--rule` entries passed by a user during grading (deduplicated cleanly so precision/recall cannot exceed `1.0`).
- JSON escaping of quotes, backslashes, control characters, and Unicode glyphs in `src/json.rs`.

## Ready for Stage 3 (Planning)

No blocking ambiguities remain. Proceeding to concrete file-level implementation plan in `.factory/03-plan.md`.
