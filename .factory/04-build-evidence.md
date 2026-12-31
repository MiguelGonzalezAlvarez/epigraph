# Stage 4: Build & Verification Evidence — `epigraph`

Updated after resolving all Stage 5 independent PR review findings on branch `feat/initial-prototype`.

## Language & Dependency Verification

```text
rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
cargo: cargo 1.100.0 (3acc79c0c 2026-11-05)
clippy: clippy 0.1.100 (0ef1bc3860 2026-11-09)
rustfmt: rustfmt 1.11.0-stable (0ef1bc3860 2026-11-09)
source files:
src/artifacts.rs
src/cli.rs
src/decoder.rs
src/history.rs
src/json.rs
src/lib.rs
src/main.rs
src/phonology.rs
src/rng.rs
src/script.rs
tests/cli_integration.rs
```

## cargo fmt --check & cargo clippy --all-targets -- -D warnings

```text
cargo fmt --check: EXIT 0 (clean)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
cargo clippy --all-targets -- -D warnings: EXIT 0 (0 warnings)
```

## cargo test

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
     Running unittests src/lib.rs (target/debug/build/epigraph/0e8cc0f58fe6076c/out/epigraph-0e8cc0f58fe6076c)

running 26 tests
test cli::tests::rejects_invalid_flags_and_out_of_range_parameters ... ok
test cli::tests::parses_all_subcommands_cleanly ... ok
test artifacts::tests::generates_all_five_artifact_kinds ... ok
test decoder::tests::parses_valid_and_rejects_malformed_hypotheses ... ok
test decoder::tests::weighted_edit_distance_respects_phonological_features_and_lacunae ... ok
test decoder::tests::duplicate_rule_submissions_are_deduplicated ... ok
test history::tests::strata_cover_all_epochs_and_name_rulers ... ok
test json::tests::escapes_quotes_backslashes_and_control_characters ... ok
test json::tests::object_keys_are_sorted_deterministically ... ok
test json::tests::pretty_output_is_indented_and_balanced ... ok
test history::tests::simulates_six_contiguous_strata_for_min_default_and_max_years ... ok
test phonology::tests::feature_distance_is_symmetric_and_phonologically_ordered ... ok
test phonology::tests::inventory_has_unique_ascii_tokens_and_round_trips_words ... ok
test artifacts::tests::taphonomy_is_intact_at_zero_full_at_one_and_strictly_monotonic ... ok
test rng::tests::derive_streams_are_deterministic_and_independent ... ok
test rng::tests::seed_zero_and_max_are_distinct_and_non_degenerate ... ok
test phonology::tests::numeral_formatter_handles_zero_and_multi_digit_values ... ok
test phonology::tests::evolution_contains_all_rule_families_and_diverges_dialects ... ok
test rng::tests::shuffle_preserves_elements ... ok
test script::tests::every_phoneme_maps_to_non_control_printable_glyph ... ok
test rng::tests::unit_floats_and_ranges_stay_in_bounds ... ok
test script::tests::svg_glyphs_differentiate_d_r_and_l ... ok
test script::tests::xml_escape_handles_all_reserved_characters ... ok
test script::tests::ascii_tablet_hides_ground_truth_unless_reveal_is_true ... ok
test script::tests::svg_export_is_well_formed_and_contains_no_nan_or_inf ... ok
test decoder::tests::no_peek_auto_reconstruction_runs_on_surface_and_handles_full_damage ... ok

test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running unittests src/main.rs (target/debug/build/epigraph/ea1c3cdb8a8fdd84/out/epigraph-ea1c3cdb8a8fdd84)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/cli_integration.rs (target/debug/build/epigraph/95b3af5050098b11/out/cli_integration-95b3af5050098b11)

running 4 tests
test excavate_is_byte_deterministic_and_distinct_across_seeds ... ok
test extreme_seeds_and_invalid_inputs_never_panic ... ok
test inspect_cognates_decode_and_svg_export_work_end_to_end ... ok
test review_regressions_are_permanently_pinned ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

   Doc-tests epigraph

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## cargo build --release

```text
    Finished `release` profile [optimized] target(s) in 0.01s
```

## End-to-End CLI Output Checks

### excavate --seed 2026 --damage 0.25

```text
╔══════════════════════════════════════════════════════════════════════════════════════════╗
║  SITE: Old Rohil                                 SEED: 2026                              ║
║  SPAN: 800 yrs (2429 BCE → 1629 BCE)  DAMAGE:   25%  NUMERALS: base-20                   ║
╠══════════════════════════════════════════════════════════════════════════════════════════╣
║  15-104cm │ Stratum I   [Late  ] │ C14: 1696±44 BCE │ Ruler: Boshehis-Po                 ║
║           │ soil: dark alluvial topsoil                                                  ║
║           │ finds: ≋ EP-011 (Lament)   ◫ EP-012 (Colophon)                               ║
║           │   yr  723: Great Drought (Highland)                                          ║
║           │   yr  800: Final Burial (Proto)                                              ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 104-207cm │ Stratum II  [Late  ] │ C14: 1830±34 BCE │ Ruler: Raretri-Nimtolne            ║
║           │ soil: wind-blown terracotta loam                                             ║
║           │ finds: ◉ EP-009 (Almanac)   ◫ EP-010 (Colophon)                              ║
║           │   yr  543: Archive Fire (Coastal)                                            ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 207-310cm │ Stratum III [Middle] │ C14: 1963±45 BCE │ Ruler: Raretri-Pa                  ║
║           │ soil: calcareous limestone fill                                              ║
║           │ finds: ◫ EP-007 (Colophon)   ▤ EP-008 (Ledger)                               ║
║           │   yr  403: Trade Surplus (Highland)                                          ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 310-413cm │ Stratum IV  [Middle] │ C14: 2096±47 BCE │ Ruler: Bi-Nimtolne                 ║
║           │ soil: ash-laced mudbrick rubble                                              ║
║           │ finds: ◫ EP-005 (Colophon)   ◆ EP-006 (Stele)                                ║
║           │   yr  310: Dialect Schism (Highland)                                         ║
║           │   yr  350: Boundary Treaty (Coastal)                                         ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 413-516cm │ Stratum V   [Early ] │ C14: 2230±33 BCE │ Ruler: Esus-Pa                     ║
║           │ soil: compacted ochre clay                                                   ║
║           │ finds: ▤ EP-003 (Ledger)   ◉ EP-004 (Almanac)                                ║
║           │   yr  221: Trade Surplus (Coastal)                                           ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 516-619cm │ Stratum VI  [Early ] │ C14: 2363±34 BCE │ Ruler: Otan-Nimtolne               ║
║           │ soil: riverine silt & obsidian gravel                                        ║
║           │ finds: ◆ EP-001 (Stele)   ≋ EP-002 (Lament)                                  ║
║           │   yr    0: Founding (Proto)                                                  ║
║           │   yr   63: Temple Dedication (Proto)                                         ║
╚══════════════════════════════════════════════════════════════════════════════════════════╝
Markers: ◆ Stele   ▤ Ledger   ◉ Almanac   ≋ Lament   ◫ Colophon

DIALECT LINEAGE
  Old Rohil → Neril (Coastal)  |  Luli (Highland)
  Numeral System: base-20 (vigesimal)
  Eclipses Recorded: 14 (first: yr 18, 75% totality)
  Semantic Drift: [Coastal] river→border  |  [Highland] shadow→ancestor

ARTIFACT CATALOG (12 recovered shards)
  EP-001 ◆ Stele    Stratum VI Proto    Basalt     dmg= 27.8%  Proto Royal Boundary Stele
  EP-002 ≋ Lament   Stratum VI Proto    Sandstone  dmg= 18.3%  Proto Reed-House Lament
  EP-003 ▤ Ledger   Stratum V  Coastal  Terracotta dmg= 15.2%  Coastal Granary Tribute Ledger
  EP-004 ◉ Almanac  Stratum V  Highland Limestone  dmg= 20.4%  Highland Eclipse Almanac
  EP-005 ◫ Colophon Stratum IV Coastal  Basalt     dmg= 26.9%  Bilingual Coastal Boundary Colophon
  EP-006 ◆ Stele    Stratum IV Highland Limestone  dmg= 30.9%  Highland Royal Boundary Stele
  EP-007 ◫ Colophon Stratum III Highland Limestone  dmg= 23.7%  Bilingual Highland Boundary Colophon
  EP-008 ▤ Ledger   Stratum III Coastal  Terracotta dmg= 22.7%  Coastal Granary Tribute Ledger
  EP-009 ◉ Almanac  Stratum II Coastal  Terracotta dmg= 24.1%  Coastal Eclipse Almanac
  EP-010 ◫ Colophon Stratum II Coastal  Sandstone  dmg= 24.7%  Bilingual Coastal Boundary Colophon
  EP-011 ≋ Lament   Stratum I  Highland Sandstone  dmg= 23.7%  Highland Reed-House Lament
  EP-012 ◫ Colophon Stratum I  Highland Basalt     dmg= 20.0%  Bilingual Highland Boundary Colophon

Inspect any monument with: epigraph inspect --seed 2026 --shard EP-005
```

### inspect --seed 2026 --shard EP-005 --damage 0.25 --reveal

```text
┏━━ EP-005  ◫  [Basalt] ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃ Title:   Bilingual Coastal Boundary Colophon                                               ┃
┃ Horizon: Stratum IV (Middle / Coastal)  ·  Year 364  ·  C14: 2065±47 BCE                   ┃
┃ Damage:  25/93 slots illegible (26.9%)  ·  Copy gen: 1                                     ┃
┣━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┫
┃ INSCRIBED SURFACE (featural glyphs / transliteration):                                     ┃
┃  L1  ▓∙⧖ · ∿▒◇╳⊤╳∙                                                                         ┃
┃      [?il r?e?t?i]                                                                         ┃
┃  L2  ▓◎⊓◎⊔△ · ⧖◇⩅○ · ⍉░▓∙ · ⌤∙⊤⧖╳                                                          ┃
┃      [?upuba leno g??i kitl?]                                                              ┃
┃                                                                                            ┃
┃ BILINGUAL COLOPHON REGISTER (Middle Coastal ⇔ Highland):                                   ┃
┃  P01  ⩀◎⩀△ (muma)  ⇔  ▓◎⩀▓ (?um?)                                                          ┃
┃  P02  ▒◇ (?e)  ⇔  ∿◇ (re)                                                                  ┃
┃  P03  ◇⋉◎╳ (esu?)  ⇔  ▒╳╳▒ (????)                                                          ┃
┃  P04  ⊢○░ (fo?)  ⇔  ⊢◎∿ (fur)                                                              ┃
┃  P05  ▒⊥△⩅ (?dan)  ⇔  ◎⊤△⩅ (utan)                                                          ┃
┃  P06  ⊓▓ (p?)  ⇔  ⊓△ (pa)                                                                  ┃
┃  P07  ⊤∙∿⧖▒▓░ (tirl???)  ⇔  ⊤∙░⧖∙⋈∙ (ti?lishi)                                             ┃
┃  P08  ⊢◇╳░⊓○ (fe??po)  ⇔  ⊢◇⊢∙⊓◎ (fefipu)                                                  ┃
┃                                                                                            ┃
┃ Note: Parallel Neril (Coastal) / Luli (Highland) lexical key (8 paired glosses).           ┃
┣━━ REVEALED GROUND TRUTH (hidden from solver) ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┫
┃ Post-copy pre-burial text (with IPA):                                                      ┃
┃  L1  til /til/ (border)  raertri /raertri/ (oath)                                          ┃
┃  L2  tupuba /tupuba/ (scribe)  leno /leno/ (clay)  gedi /ɡedi/ (reed)  kitle /kitle/ (law) ┃
┃ Canonical dialect forms (prior to scribal copying):                                        ┃
┃  L1  til (border)  raretri (oath)                                                          ┃
┃  L2  tupuba (scribe)  leno (clay)  gedi (reed)  kitle (law)                                ┃
┃ Scribal gen 1: transposition — transposed 'r'/'e' in L1W2                                  ┃
┃ Active diachronic rules up to this horizon:                                                ┃
┃  · [Early Proto] NasalAssimilation (n > ng / _[k,g])                                       ┃
┃  · [Middle Coastal] Lenition (t > d / V_V)                                                 ┃
┃  · [Middle Coastal] Lenition (k > g / V_V)                                                 ┃
┃ Recorded semantic drift:                                                                   ┃
┃  · [Coastal] river → border                                                                ┃
┃  · [Highland] shadow → ancestor                                                            ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

### decode --seed 2026 --damage 0.25 --auto

```text
DECIPHERMENT REPORT — AUTO COMPARATIVE RECONSTRUCTION (no-peek)  (seed=2026, damage=25%)
=======================================================================
Observed Surface Correspondences (top 10):
  o>u    count=9  conf=1.00  sources=[EP-005, EP-007, EP-010, EP-012]
  d>t    count=2  conf=1.00  sources=[EP-005, EP-012]
  gh>g   count=1  conf=1.00  sources=[EP-012]
  r>o    count=1  conf=0.25  sources=[EP-012]
  a>o    count=1  conf=0.20  sources=[EP-012]

Rules:      2/6 matched (2 submitted)  |  P=1.000  R=0.333  F1=0.500
Score:      0.500  →  Rank: Epigrapher
Matches:    d>t (≈ t>d), o>u
```

### decode --seed 2026 --rule a>o --rule o>u --rule t>d

```text
DECIPHERMENT REPORT — HYPOTHESIS EVALUATION  (seed=2026, damage=25%)
=======================================================================
Rules:      3/6 matched (3 submitted)  |  P=1.000  R=0.500  F1=0.667
Score:      0.667  →  Rank: Epigrapher
Matches:    a>o, o>u, t>d
```

### excavate --seed 2026 --years 5000 (no 0 BCE clamping)

```text
╔══════════════════════════════════════════════════════════════════════════════════════════╗
║  SITE: Old Rohil                                 SEED: 2026                              ║
║  SPAN: 5000 yrs (6129 BCE → 1129 BCE)  DAMAGE:   25%  NUMERALS: base-20                  ║
╠══════════════════════════════════════════════════════════════════════════════════════════╣
║  15-104cm │ Stratum I   [Late  ] │ C14: 1546±44 BCE │ Ruler: Boshehis-Po                 ║
║           │ soil: dark alluvial topsoil                                                  ║
║           │ finds: ≋ EP-011 (Lament)   ◫ EP-012 (Colophon)                               ║
║           │   yr 4988: Great Drought (Highland)                                          ║
║           │   yr 5000: Final Burial (Proto)                                              ║
╟───────────┴──────────────────────────────────────────────────────────────────────────────╢
║ 104-207cm │ Stratum II  [Late  ] │ C14: 2380±34 BCE │ Ruler: Raretri-Nimtolne            ║
║           │ soil: wind-blown terracotta loam                                             ║
```
