# Stage 5: Independent PR Review — `epigraph` PR #2

**Repository**: `MiguelGonzalezAlvarez/epigraph`  
**PR**: `#2` (`feat/initial-prototype` -> `main`, `4ecf872`)  
**Intake Issue**: `#1` (`.factory/01-intake.md`)  
**Reviewer**: Independent fresh-context read-only auditor (conversation `873005e5dd185e50d24956c3d18291ec`)

## Verdict: `REQUEST_CHANGES`

The architecture is clean: zero third-party crates, `#![forbid(unsafe_code)]`, zero `HashMap`/`HashSet`, zero panics across tested inputs, byte-deterministic outputs, valid XML and JSON, and compile-time no-peek isolation via `SurfaceArtifact`. However, the audit found **5 `MAJOR` defects**, **6 `MINOR` issues**, and **5 `NIT`s**:

### MAJOR
1. **Digraph collision breaks exact ground-truth `--proto` scoring** (`src/phonology.rs`, `src/decoder.rs`): `parse_ascii_word` greedily eats `sh`/`ng`/`dh`/`gh`/`ch` even across adjacent proto consonants (`s`+`h`, `n`+`g`, `d`+`h`), so exact revealed words like `gate=hoshemka` (seed 0) score `0.909`, `law=fugangi` (seed 7) scores `0.886`, and `river=heodhe` (seed 29) scores `0.818`.
2. **`c14_bce_center` and span end year clamp to `0 BCE` at large `--years`** (`src/history.rs`, `src/artifacts.rs`, `src/script.rs`): `founding_bce` in `1800..=3200` with `--years 5000` saturates to `0 BCE`.
3. **Lacuna wildcard scoring rewards erosion & `infer_correspondences` skips `FinalErosion`** (`src/decoder.rs`): `(None, None) => 0.0` and `(None, Some(_)) => 0.25` rank `????n ⇔ ????n` at `sim=1.000` and `bo?????? ⇔ ??tn????` at `sim=0.875`; gap skipping permanently blinds `auto_reconstruct` to `FinalErosion` (`t>0`/`k>0`).
4. **`AC-3` gaps** (`src/cli.rs`, `src/script.rs`, `src/phonology.rs`): `inspect --reveal` (text and JSON) omits sound-shift rule chains; `Metathesis` displays as `r > Ø / V+r` instead of `Vr > rV / V+r`; `semantic_shifts` is generated but never displayed anywhere.
5. **SVG plate overflow & identical `d`/`r`/`l` glyphs** (`src/script.rs`, `assets/ep-005-colophon.svg`): `EP-005` header overflows `x=838` and `920px` width; `EP-003` footer overflows `920px` in 49/50 seeds; seed `29` `EP-003` `L3` overflows `slab_bot`; `d`, `r`, and `l` render as identical vector paths.

### MINOR
6. `apply_scribal_copying` mutates `ground_truth_lines` in place (`src/artifacts.rs`): keep canonical uncorrupted dialect words separate from post-copy pre-burial text.
7. Middle-epoch colophons carry `Epoch::Late` forms, and `EP-007`/`EP-010` overlap on 3 concepts (`src/artifacts.rs`, `src/decoder.rs`).
8. `grade_hypotheses` denominator includes unreachable/shared `Early Proto` rules; `sun=pata` scores `0.536` (`Epigrapher`) with 0 rules; duplicate `--proto` concepts silently drop the second; `(dup ...)` prints under `Matches:`.
9. `(Epoch::Late, Dialect::Proto)` reuses `middle_coastal` (`src/phonology.rs`).
10. Strata table truncates second shard IDs and ruler names; `render_tablet_ascii` omits closing right `┃` border (`src/script.rs`).
11. CLI edge cases: `--damage -0.0` prints `-0%` / `-0.000000`; `export-svg --out ""` exits `1` instead of `2`; `help`/`--version` ignore trailing args (`src/cli.rs`, `src/json.rs`).

### NIT
- Extract shared DP matrix helper in `src/decoder.rs`.
- Align `EclipseRecord` doc comment (`58..=100`, `54..=63` yrs) in `src/history.rs`.
- Use `PhonemeInventory::render_ipa` / `Phoneme::ipa` in `inspect --reveal` or remove dead notice.
- Check uniqueness on `make_word` fallback in `src/phonology.rs`.
- Keep `README.md` `excavate` sample honest and consistent with CLI output.

### Acceptance Criteria Matrix (Pre-Fix)
- **AC-1**: PASS
- **AC-2**: PASS
- **AC-3**: PARTIAL (MAJOR #4, MINOR #9)
- **AC-4**: PARTIAL (MAJOR #2)
- **AC-5**: PARTIAL (MINOR #6, #7)
- **AC-6**: PARTIAL (MAJOR #3, MINOR #7)
- **AC-7**: PARTIAL (MAJOR #1, MINOR #8)
- **AC-8**: PARTIAL (MAJOR #5, MINOR #10)
- **AC-9**: PASS (minor edges in MINOR #11)
- **AC-10**: PASS (minor README sync)

---

## Re-Review After Fix Commit `9720217`

**Verdict**: **`APPROVE`**  
**Reviewer**: Independent fresh-context read-only auditor (conversation `873005e5dd185e50d24956c3d18291ec`)

All **5 `MAJOR`**, **6 `MINOR`**, and **5 `NIT`** findings were independently verified resolved with zero regressions:
- **Checks**: `cargo fmt --check` (`0`), `cargo clippy --all-targets -- -D warnings` (`0`), `cargo test` (`26/26` unit + `4/4` integration = `30/30`), `cargo build --release --offline` (`0`).
- **Digraph collisions**: `0/100` seeds; all 5 previously failing seeds now return `proto_similarity = 1.0` (`Champollion`).
- **BCE dates**: `--years 5000` produces `6129 BCE → 1129 BCE` with zero `0 BCE` clamping.
- **No-peek decoder**: `damage=0.8` drops top colophon similarity from `1.000` to `0.613`; `FinalErosion` (`t>0`) detected at `damage=0.0` (e.g., seed `9`: `P=1.000, R=0.714`); disjoint 8-concept colophons verified.
- **SVG & terminal plates**: `0` XML/overflow/overlap issues across `300` SVGs (`50 seeds × 6 shards`); `d`/`r`/`l` glyphs distinct; uniform closed Unicode boxes (`92`-char `excavate`, `94`-char `inspect`).
- **CLI edges**: `--damage -0.0` normalized, `--out ""` exits `2`, trailing args on `help`/`--version` exit `2`, duplicate `--proto` exits `2`, `sun=pata` calibrated to `0.393` (`Cataloger`), reverse duplicates separated into `Duplicates:`.

### Acceptance Criteria Matrix (Post-Fix)
- **AC-1 through AC-10**: **ALL `PASS`** (10/10).
