//! Pure-`std` command-line argument parser and subcommand dispatcher for `epigraph`.

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use crate::decoder::{
    auto_reconstruct, grade_hypotheses, mine_cognates, parse_proto_hypothesis,
    parse_rule_hypothesis, CognatePair, Correspondence, HypothesisScore,
};
use crate::json::JsonValue;
use crate::script::{render_strata_ascii, render_tablet_ascii, render_tablet_svg};
use crate::{
    excavate, ExcavationSite, SiteConfig, DEFAULT_DAMAGE, DEFAULT_YEARS, MAX_YEARS, MIN_YEARS,
};

/// Output rendering format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable Unicode terminal output.
    Text,
    /// Deterministic pretty-printed JSON.
    Json,
}

/// Structured CLI error distinguishing usage errors (exit code `2`) from runtime errors (`1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    /// Error category (`usage` vs `runtime`).
    pub is_usage: bool,
    /// Human-readable error message.
    pub message: String,
}

impl CliError {
    /// Creates a usage/argument validation error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            is_usage: true,
            message: message.into(),
        }
    }

    /// Creates a runtime/I/O error.
    pub fn runtime(message: impl Into<String>) -> Self {
        Self {
            is_usage: false,
            message: message.into(),
        }
    }

    /// Recommended process exit code.
    pub fn exit_code(&self) -> i32 {
        if self.is_usage {
            2
        } else {
            1
        }
    }
}

/// Parsed CLI command.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Excavate a civilization and print strata map, dialect overview, and artifact catalog.
    Excavate {
        /// Excavation configuration.
        config: SiteConfig,
        /// Output format.
        format: OutputFormat,
    },
    /// Inspect an individual artifact monument plate.
    Inspect {
        /// Excavation configuration.
        config: SiteConfig,
        /// Shard identifier (e.g., `EP-005`).
        shard: String,
        /// Whether to reveal ground truth and ancient scribal edits.
        reveal: bool,
        /// Output format.
        format: OutputFormat,
    },
    /// Mine candidate cognate pairs across weathered surface inscriptions.
    Cognates {
        /// Excavation configuration.
        config: SiteConfig,
        /// Maximum number of pairs to display.
        limit: usize,
        /// Output format.
        format: OutputFormat,
    },
    /// Evaluate decipherment hypotheses or run automated no-peek reconstruction.
    Decode {
        /// Excavation configuration.
        config: SiteConfig,
        /// Run no-peek comparative solver automatically.
        auto: bool,
        /// User-proposed sound-shift rule strings (`src>dst`).
        rules: Vec<String>,
        /// User-proposed proto-lexicon strings (`concept=form`).
        protos: Vec<String>,
        /// Output format.
        format: OutputFormat,
    },
    /// Export a chiseled vector SVG museum plate for a shard.
    ExportSvg {
        /// Excavation configuration.
        config: SiteConfig,
        /// Shard identifier.
        shard: String,
        /// Output `.svg` file path.
        out: PathBuf,
    },
    /// Print CLI usage manual.
    Help,
    /// Print package version.
    Version,
}

/// Returns the formatted CLI help text.
pub fn format_help() -> String {
    "\
epigraph 0.1.0 — Procedural dead-civilization archaeology & diachronic conlang engine

USAGE:
  epigraph <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  excavate     Excavate a procedural civilization, strata map, and artifact catalog
  inspect      Render a weathered Unicode monument plate (optional --reveal ground truth)
  cognates     Mine candidate cognate pairs strictly from damaged surface artifacts
  decode       Grade sound-shift / proto hypotheses or run --auto comparative reconstruction
  export-svg   Export a standalone chiseled vector SVG museum plate
  help         Show this help text

COMMON OPTIONS:
  --seed <u64>           World seed (default: 2026)
  --years <200..=5000>   Civilization duration in years (default: 800)
  --damage <0.0..=1.0>   Taphonomic erosion fraction (default: 0.25)
  --format <text|json>   Output format (default: text)

SUBCOMMAND OPTIONS:
  inspect:     --shard <EP-001> [--reveal]
  cognates:    [--limit <N>] (default: 12)
  decode:      [--auto] [--rule \"src>dst\"]... [--proto \"concept=form\"]...
  export-svg:  --shard <EP-001> --out <plate.svg>

FLAGS:
  -h, --help             Show this help text
  -V, --version          Show version
"
    .to_string()
}

/// Parses CLI arguments (excluding argv[0]).
pub fn parse_args<I, S>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let tokens: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    if tokens.is_empty() {
        return Ok(Command::Help);
    }

    let first = tokens[0].as_str();
    match first {
        "help" | "-h" | "--help" => {
            if tokens.len() > 1 {
                return Err(CliError::usage(format!(
                    "unexpected argument '{}' after '{first}'",
                    tokens[1]
                )));
            }
            return Ok(Command::Help);
        }
        "-V" | "--version" | "version" => {
            if tokens.len() > 1 {
                return Err(CliError::usage(format!(
                    "unexpected argument '{}' after '{first}'",
                    tokens[1]
                )));
            }
            return Ok(Command::Version);
        }
        _ => {}
    }

    let mut config = SiteConfig {
        seed: 2026,
        years: DEFAULT_YEARS,
        damage: DEFAULT_DAMAGE,
    };
    let mut format = OutputFormat::Text;
    let mut shard: Option<String> = None;
    let mut reveal = false;
    let mut limit = 12usize;
    let mut auto = false;
    let mut rules = Vec::new();
    let mut protos = Vec::new();
    let mut out: Option<PathBuf> = None;

    let mut i = 1usize;
    while i < tokens.len() {
        let flag = tokens[i].as_str();
        let next_val = |idx: &mut usize, name: &str| -> Result<String, CliError> {
            *idx += 1;
            tokens
                .get(*idx)
                .cloned()
                .ok_or_else(|| CliError::usage(format!("missing value for {name}")))
        };

        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--seed" => {
                let raw = next_val(&mut i, "--seed")?;
                config.seed = raw.parse::<u64>().map_err(|_| {
                    CliError::usage(format!("invalid --seed '{raw}': expected u64"))
                })?;
            }
            "--years" => {
                let raw = next_val(&mut i, "--years")?;
                let years = raw.parse::<u32>().map_err(|_| {
                    CliError::usage(format!(
                        "invalid --years '{raw}': expected integer in {MIN_YEARS}..={MAX_YEARS}"
                    ))
                })?;
                if !(MIN_YEARS..=MAX_YEARS).contains(&years) {
                    return Err(CliError::usage(format!(
                        "--years {years} out of range: must be between {MIN_YEARS} and {MAX_YEARS}"
                    )));
                }
                config.years = years;
            }
            "--damage" => {
                let raw = next_val(&mut i, "--damage")?;
                let dmg = raw.parse::<f64>().map_err(|_| {
                    CliError::usage(format!(
                        "invalid --damage '{raw}': expected float in 0.0..=1.0"
                    ))
                })?;
                if !dmg.is_finite() || !(0.0..=1.0).contains(&dmg) {
                    return Err(CliError::usage(format!(
                        "--damage {raw} out of range: must be a finite float in 0.0..=1.0"
                    )));
                }
                config.damage = if dmg == 0.0 { 0.0 } else { dmg };
            }
            "--format" => {
                let raw = next_val(&mut i, "--format")?;
                format = match raw.as_str() {
                    "text" => OutputFormat::Text,
                    "json" => OutputFormat::Json,
                    other => {
                        return Err(CliError::usage(format!(
                            "invalid --format '{other}': expected 'text' or 'json'"
                        )))
                    }
                };
            }
            "--shard" if matches!(first, "inspect" | "export-svg") => {
                shard = Some(next_val(&mut i, "--shard")?);
            }
            "--reveal" if first == "inspect" => {
                reveal = true;
            }
            "--limit" if first == "cognates" => {
                let raw = next_val(&mut i, "--limit")?;
                limit = raw.parse::<usize>().map_err(|_| {
                    CliError::usage(format!(
                        "invalid --limit '{raw}': expected positive integer"
                    ))
                })?;
                if limit == 0 {
                    return Err(CliError::usage("--limit must be at least 1"));
                }
            }
            "--auto" if first == "decode" => {
                auto = true;
            }
            "--rule" if first == "decode" => {
                rules.push(next_val(&mut i, "--rule")?);
            }
            "--proto" if first == "decode" => {
                protos.push(next_val(&mut i, "--proto")?);
            }
            "--out" if first == "export-svg" => {
                let raw = next_val(&mut i, "--out")?;
                if raw.trim().is_empty() {
                    return Err(CliError::usage("--out path must not be empty"));
                }
                out = Some(PathBuf::from(raw));
            }
            unknown => {
                return Err(CliError::usage(format!(
                    "unknown or unsupported argument '{unknown}' for subcommand '{first}' (run 'epigraph help')"
                )));
            }
        }
        i += 1;
    }

    match first {
        "excavate" => Ok(Command::Excavate { config, format }),
        "inspect" => {
            let shard = shard
                .ok_or_else(|| CliError::usage("subcommand 'inspect' requires --shard <EP-001>"))?;
            Ok(Command::Inspect {
                config,
                shard,
                reveal,
                format,
            })
        }
        "cognates" => Ok(Command::Cognates {
            config,
            limit,
            format,
        }),
        "decode" => {
            if !auto && rules.is_empty() && protos.is_empty() {
                return Err(CliError::usage(
                    "subcommand 'decode' requires --auto or at least one --rule / --proto hypothesis",
                ));
            }
            Ok(Command::Decode {
                config,
                auto,
                rules,
                protos,
                format,
            })
        }
        "export-svg" => {
            let shard = shard.ok_or_else(|| {
                CliError::usage("subcommand 'export-svg' requires --shard <EP-001>")
            })?;
            let out = out.ok_or_else(|| {
                CliError::usage("subcommand 'export-svg' requires --out <plate.svg>")
            })?;
            Ok(Command::ExportSvg { config, shard, out })
        }
        other => Err(CliError::usage(format!(
            "unknown subcommand '{other}' (run 'epigraph help')"
        ))),
    }
}

/// Executes a parsed CLI command and returns stdout text (or writes the SVG artifact).
pub fn run_command(cmd: Command) -> Result<String, CliError> {
    match cmd {
        Command::Help => Ok(format_help()),
        Command::Version => Ok(format!("epigraph {}", env!("CARGO_PKG_VERSION"))),
        Command::Excavate { config, format } => {
            let site = excavate(config);
            Ok(match format {
                OutputFormat::Text => format_excavate_text(&site),
                OutputFormat::Json => format_excavate_json(&site),
            })
        }
        Command::Inspect {
            config,
            shard,
            reveal,
            format,
        } => {
            let site = excavate(config);
            let artifact = site.find_artifact(&shard).ok_or_else(|| {
                CliError::usage(format!(
                    "unknown shard '{shard}': valid IDs are EP-001 through EP-{:03}",
                    site.artifacts.len()
                ))
            })?;
            Ok(match format {
                OutputFormat::Text => render_tablet_ascii(artifact, &site.evolution, reveal),
                OutputFormat::Json => format_artifact_json(artifact, &site.evolution, reveal),
            })
        }
        Command::Cognates {
            config,
            limit,
            format,
        } => {
            let site = excavate(config);
            let surfaces = site.surface_artifacts();
            let cognates = mine_cognates(&surfaces, &site.evolution.inventory, limit);
            Ok(match format {
                OutputFormat::Text => format_cognates_text(&site, &cognates),
                OutputFormat::Json => format_cognates_json(&site, &cognates),
            })
        }
        Command::Decode {
            config,
            auto,
            rules,
            protos,
            format,
        } => {
            let site = excavate(config);
            let inv = &site.evolution.inventory;
            let mut parsed_rules = Vec::new();
            for r in &rules {
                parsed_rules.push(parse_rule_hypothesis(r, inv).map_err(CliError::usage)?);
            }
            let mut parsed_protos = Vec::new();
            let mut seen_concepts = std::collections::BTreeSet::new();
            for p in &protos {
                let parsed = parse_proto_hypothesis(p, inv).map_err(CliError::usage)?;
                if !seen_concepts.insert(parsed.concept.clone()) {
                    return Err(CliError::usage(format!(
                        "duplicate --proto hypothesis for concept '{}'",
                        parsed.concept
                    )));
                }
                parsed_protos.push(parsed);
            }

            let auto_res = if auto {
                let surfaces = site.surface_artifacts();
                let res = auto_reconstruct(&surfaces, inv);
                parsed_rules.extend(res.proposed_rules.clone());
                Some(res)
            } else {
                None
            };

            let score = grade_hypotheses(&parsed_rules, &parsed_protos, &site.evolution);
            let correspondences = auto_res
                .as_ref()
                .map(|r| r.correspondences.as_slice())
                .unwrap_or(&[]);

            Ok(match format {
                OutputFormat::Text => format_decode_text(&site, auto, correspondences, &score),
                OutputFormat::Json => format_decode_json(&site, auto, correspondences, &score),
            })
        }
        Command::ExportSvg { config, shard, out } => {
            let site = excavate(config);
            let artifact = site.find_artifact(&shard).ok_or_else(|| {
                CliError::usage(format!(
                    "unknown shard '{shard}': valid IDs are EP-001 through EP-{:03}",
                    site.artifacts.len()
                ))
            })?;
            let svg = render_tablet_svg(artifact, &site.evolution.inventory);
            if let Some(parent) = out.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| {
                        CliError::runtime(format!(
                            "failed to create output directory '{}': {e}",
                            parent.display()
                        ))
                    })?;
                }
            }
            fs::write(&out, svg).map_err(|e| {
                CliError::runtime(format!("failed to write SVG '{}': {e}", out.display()))
            })?;
            Ok(format!(
                "Exported {} ({}) SVG museum plate to {} ({}/{} slots illegible).",
                artifact.id,
                artifact.material.as_str(),
                out.display(),
                artifact.damaged_slots,
                artifact.total_slots
            ))
        }
    }
}

fn format_excavate_text(site: &ExcavationSite) -> String {
    let mut out = render_strata_ascii(site);
    let _ = writeln!(out, "\nDIALECT LINEAGE");
    let _ = writeln!(
        out,
        "  {} → {}  |  {}",
        site.evolution.proto.name, site.evolution.coastal_name, site.evolution.highland_name
    );
    let _ = writeln!(
        out,
        "  Numeral System: {}",
        site.evolution.proto.numerals.base.as_str()
    );
    let _ = writeln!(
        out,
        "  Eclipses Recorded: {} (first: yr {}, {}% totality)",
        site.history.eclipses.len(),
        site.history.eclipses[0].year,
        site.history.eclipses[0].magnitude_pct
    );
    if !site.evolution.semantic_shifts.is_empty() {
        let drifts: Vec<String> = site
            .evolution
            .semantic_shifts
            .iter()
            .map(|s| format!("[{}] {}→{}", s.dialect, s.concept, s.new_meaning))
            .collect();
        let _ = writeln!(out, "  Semantic Drift: {}", drifts.join("  |  "));
    }
    let _ = writeln!(
        out,
        "\nARTIFACT CATALOG ({} recovered shards)",
        site.artifacts.len()
    );
    for a in &site.artifacts {
        let _ = writeln!(
            out,
            "  {} {} {:<8} Stratum {:<2} {:<8} {:<10} dmg={:>5.1}%  {}",
            a.id,
            a.kind.marker(),
            a.kind.as_str(),
            a.stratum_label,
            a.dialect.as_str(),
            a.material.as_str(),
            a.lacuna_ratio() * 100.0,
            a.title
        );
    }
    let _ = writeln!(
        out,
        "\nInspect any monument with: epigraph inspect --seed {} --shard EP-005",
        site.config.seed
    );
    out
}

fn format_excavate_json(site: &ExcavationSite) -> String {
    let strata_json: Vec<JsonValue> = site
        .history
        .strata
        .iter()
        .map(|s| {
            JsonValue::object([
                ("index", JsonValue::Uint(s.index as u64)),
                ("label", JsonValue::Str(s.label.to_string())),
                ("epoch", JsonValue::Str(s.epoch.as_str().to_string())),
                ("soil", JsonValue::Str(s.soil.to_string())),
                ("start_year", JsonValue::Uint(s.start_year as u64)),
                ("end_year", JsonValue::Uint(s.end_year as u64)),
                ("c14_bce_center", JsonValue::Uint(s.c14_bce_center as u64)),
                ("c14_sigma_years", JsonValue::Uint(s.c14_sigma_years as u64)),
                ("ruler", JsonValue::Str(s.ruler.name.clone())),
            ])
        })
        .collect();

    let artifacts_json: Vec<JsonValue> = site
        .artifacts
        .iter()
        .map(|a| {
            JsonValue::object([
                ("id", JsonValue::Str(a.id.clone())),
                ("kind", JsonValue::Str(a.kind.as_str().to_string())),
                ("material", JsonValue::Str(a.material.as_str().to_string())),
                ("stratum", JsonValue::Str(a.stratum_label.to_string())),
                ("epoch", JsonValue::Str(a.epoch.as_str().to_string())),
                ("dialect", JsonValue::Str(a.dialect.as_str().to_string())),
                ("title", JsonValue::Str(a.title.clone())),
                ("lacuna_ratio", JsonValue::Float(a.lacuna_ratio())),
                ("damaged_slots", JsonValue::Uint(a.damaged_slots as u64)),
                ("total_slots", JsonValue::Uint(a.total_slots as u64)),
            ])
        })
        .collect();

    let rules_json: Vec<JsonValue> = site
        .evolution
        .rules
        .iter()
        .map(|r| JsonValue::Str(r.describe(&site.evolution.inventory)))
        .collect();

    let shifts_json: Vec<JsonValue> = site
        .evolution
        .semantic_shifts
        .iter()
        .map(|s| {
            JsonValue::object([
                ("dialect", JsonValue::Str(s.dialect.as_str().to_string())),
                ("concept", JsonValue::Str(s.concept.to_string())),
                ("new_meaning", JsonValue::Str(s.new_meaning.to_string())),
            ])
        })
        .collect();

    let doc = JsonValue::object([
        ("seed", JsonValue::Uint(site.config.seed)),
        ("years", JsonValue::Uint(site.config.years as u64)),
        ("damage", JsonValue::Float(site.config.damage)),
        (
            "proto_language",
            JsonValue::Str(site.evolution.proto.name.clone()),
        ),
        (
            "coastal_dialect",
            JsonValue::Str(site.evolution.coastal_name.clone()),
        ),
        (
            "highland_dialect",
            JsonValue::Str(site.evolution.highland_name.clone()),
        ),
        (
            "numeral_base",
            JsonValue::Str(site.evolution.proto.numerals.base.as_str().to_string()),
        ),
        (
            "eclipse_count",
            JsonValue::Uint(site.history.eclipses.len() as u64),
        ),
        ("strata", JsonValue::Array(strata_json)),
        ("artifacts", JsonValue::Array(artifacts_json)),
        ("sound_shift_rules", JsonValue::Array(rules_json)),
        ("semantic_shifts", JsonValue::Array(shifts_json)),
    ]);
    doc.to_json_pretty()
}

fn format_artifact_json(
    artifact: &crate::artifacts::Artifact,
    evolution: &crate::phonology::LanguageEvolution,
    reveal: bool,
) -> String {
    let inv = &evolution.inventory;
    let lines: Vec<JsonValue> = artifact
        .surface_lines
        .iter()
        .map(|line| {
            JsonValue::Array(
                line.iter()
                    .map(|w| JsonValue::Str(w.render_ascii(inv)))
                    .collect(),
            )
        })
        .collect();
    let pairs: Vec<JsonValue> = artifact
        .colophon_pairs
        .iter()
        .map(|p| {
            JsonValue::object([
                ("coastal", JsonValue::Str(p.coastal.render_ascii(inv))),
                ("highland", JsonValue::Str(p.highland.render_ascii(inv))),
            ])
        })
        .collect();

    let mut fields = vec![
        ("id", JsonValue::Str(artifact.id.clone())),
        ("kind", JsonValue::Str(artifact.kind.as_str().to_string())),
        (
            "material",
            JsonValue::Str(artifact.material.as_str().to_string()),
        ),
        (
            "stratum",
            JsonValue::Str(artifact.stratum_label.to_string()),
        ),
        ("epoch", JsonValue::Str(artifact.epoch.as_str().to_string())),
        (
            "dialect",
            JsonValue::Str(artifact.dialect.as_str().to_string()),
        ),
        ("year", JsonValue::Uint(artifact.year as u64)),
        (
            "c14_bce_center",
            JsonValue::Uint(artifact.c14_bce_center as u64),
        ),
        (
            "c14_sigma_years",
            JsonValue::Uint(artifact.c14_sigma_years as u64),
        ),
        ("title", JsonValue::Str(artifact.title.clone())),
        ("marginalia", JsonValue::Str(artifact.marginalia.clone())),
        ("lacuna_ratio", JsonValue::Float(artifact.lacuna_ratio())),
        ("surface_lines", JsonValue::Array(lines)),
        ("colophon_pairs", JsonValue::Array(pairs)),
    ];

    if reveal {
        let truth: Vec<JsonValue> = artifact
            .ground_truth_lines
            .iter()
            .zip(artifact.ground_truth_glosses.iter())
            .map(|(words, glosses)| {
                JsonValue::Array(
                    words
                        .iter()
                        .zip(glosses.iter())
                        .map(|(w, g)| {
                            JsonValue::object([
                                ("form", JsonValue::Str(inv.render_ascii(w))),
                                ("ipa", JsonValue::Str(inv.render_ipa(w))),
                                ("gloss", JsonValue::Str((*g).to_string())),
                            ])
                        })
                        .collect(),
                )
            })
            .collect();
        let canonical: Vec<JsonValue> = artifact
            .canonical_lines
            .iter()
            .zip(artifact.ground_truth_glosses.iter())
            .map(|(words, glosses)| {
                JsonValue::Array(
                    words
                        .iter()
                        .zip(glosses.iter())
                        .map(|(w, g)| {
                            JsonValue::object([
                                ("form", JsonValue::Str(inv.render_ascii(w))),
                                ("gloss", JsonValue::Str((*g).to_string())),
                            ])
                        })
                        .collect(),
                )
            })
            .collect();
        let rules_json: Vec<JsonValue> = evolution
            .rules_for(artifact.epoch, artifact.dialect)
            .into_iter()
            .map(|r| JsonValue::Str(r.describe(inv)))
            .collect();
        let shifts_json: Vec<JsonValue> = evolution
            .semantic_shifts
            .iter()
            .map(|s| {
                JsonValue::object([
                    ("dialect", JsonValue::Str(s.dialect.as_str().to_string())),
                    ("concept", JsonValue::Str(s.concept.to_string())),
                    ("new_meaning", JsonValue::Str(s.new_meaning.to_string())),
                ])
            })
            .collect();
        fields.push(("ground_truth_lines", JsonValue::Array(truth)));
        fields.push(("canonical_lines", JsonValue::Array(canonical)));
        fields.push(("sound_shift_rules", JsonValue::Array(rules_json)));
        fields.push(("semantic_shifts", JsonValue::Array(shifts_json)));
    }

    JsonValue::object(fields).to_json_pretty()
}

fn format_cognates_text(site: &ExcavationSite, cognates: &[CognatePair]) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "NO-PEEK COGNATE MINING  (seed={}, damage={:.0}%, surface artifacts only)",
        site.config.seed,
        site.config.damage * 100.0
    );
    let _ = writeln!(
        out,
        "-----------------------------------------------------------------------"
    );
    if cognates.is_empty() {
        let _ = writeln!(out, "  (No legible cognate candidates survived erosion.)");
        return out;
    }
    for (idx, c) in cognates.iter().enumerate() {
        let _ = writeln!(
            out,
            "  {:>2}. {:<10} ({:<8} {})  ⇔  {:<10} ({:<8} {})  sim={:.3}  [{}]",
            idx + 1,
            c.form_a,
            c.dialect_a.as_str(),
            c.shard_a,
            c.form_b,
            c.dialect_b.as_str(),
            c.shard_b,
            c.similarity,
            c.source
        );
    }
    out
}

fn format_cognates_json(site: &ExcavationSite, cognates: &[CognatePair]) -> String {
    let items: Vec<JsonValue> = cognates
        .iter()
        .map(|c| {
            JsonValue::object([
                ("shard_a", JsonValue::Str(c.shard_a.clone())),
                (
                    "dialect_a",
                    JsonValue::Str(c.dialect_a.as_str().to_string()),
                ),
                ("form_a", JsonValue::Str(c.form_a.clone())),
                ("shard_b", JsonValue::Str(c.shard_b.clone())),
                (
                    "dialect_b",
                    JsonValue::Str(c.dialect_b.as_str().to_string()),
                ),
                ("form_b", JsonValue::Str(c.form_b.clone())),
                ("similarity", JsonValue::Float(c.similarity)),
                ("source", JsonValue::Str(c.source.to_string())),
            ])
        })
        .collect();
    JsonValue::object([
        ("seed", JsonValue::Uint(site.config.seed)),
        ("damage", JsonValue::Float(site.config.damage)),
        ("cognates", JsonValue::Array(items)),
    ])
    .to_json_pretty()
}

fn format_decode_text(
    site: &ExcavationSite,
    auto: bool,
    correspondences: &[Correspondence],
    score: &HypothesisScore,
) -> String {
    let mut out = String::new();
    let mode = if auto {
        "AUTO COMPARATIVE RECONSTRUCTION (no-peek)"
    } else {
        "HYPOTHESIS EVALUATION"
    };
    let _ = writeln!(
        out,
        "DECIPHERMENT REPORT — {mode}  (seed={}, damage={:.0}%)",
        site.config.seed,
        site.config.damage * 100.0
    );
    let _ = writeln!(
        out,
        "======================================================================="
    );
    if !correspondences.is_empty() {
        let _ = writeln!(out, "Observed Surface Correspondences (top 10):");
        for c in correspondences.iter().take(10) {
            let _ = writeln!(
                out,
                "  {:<6} count={:<2} conf={:.2}  sources=[{}]",
                c.key(),
                c.count,
                c.confidence,
                c.citations.join(", ")
            );
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "Rules:      {}/{} matched ({} submitted)  |  P={:.3}  R={:.3}  F1={:.3}",
        score.matched_rules,
        score.truth_rules,
        score.submitted_rules,
        score.precision,
        score.recall,
        score.f1
    );
    if score.proto_evaluated > 0 {
        let _ = writeln!(
            out,
            "Proto-lex:  {} evaluated  |  mean similarity={:.3}",
            score.proto_evaluated, score.proto_similarity
        );
    }
    let _ = writeln!(
        out,
        "Score:      {:.3}  →  Rank: {}",
        score.overall_score, score.rank
    );
    if !score.matches.is_empty() {
        let _ = writeln!(out, "Matches:    {}", score.matches.join(", "));
    }
    if !score.duplicates.is_empty() {
        let _ = writeln!(out, "Duplicates: {}", score.duplicates.join(", "));
    }
    if !score.misses.is_empty() {
        let _ = writeln!(out, "Unmatched:  {}", score.misses.join(", "));
    }
    out
}

fn format_decode_json(
    site: &ExcavationSite,
    auto: bool,
    correspondences: &[Correspondence],
    score: &HypothesisScore,
) -> String {
    let corr_json: Vec<JsonValue> = correspondences
        .iter()
        .take(12)
        .map(|c| {
            JsonValue::object([
                ("rule", JsonValue::Str(c.key())),
                ("count", JsonValue::Uint(c.count as u64)),
                ("confidence", JsonValue::Float(c.confidence)),
                (
                    "citations",
                    JsonValue::Array(c.citations.iter().cloned().map(JsonValue::Str).collect()),
                ),
            ])
        })
        .collect();
    JsonValue::object([
        ("seed", JsonValue::Uint(site.config.seed)),
        ("damage", JsonValue::Float(site.config.damage)),
        ("auto_mode", JsonValue::Bool(auto)),
        ("correspondences", JsonValue::Array(corr_json)),
        (
            "submitted_rules",
            JsonValue::Uint(score.submitted_rules as u64),
        ),
        ("matched_rules", JsonValue::Uint(score.matched_rules as u64)),
        ("truth_rules", JsonValue::Uint(score.truth_rules as u64)),
        ("precision", JsonValue::Float(score.precision)),
        ("recall", JsonValue::Float(score.recall)),
        ("f1", JsonValue::Float(score.f1)),
        (
            "proto_evaluated",
            JsonValue::Uint(score.proto_evaluated as u64),
        ),
        ("proto_similarity", JsonValue::Float(score.proto_similarity)),
        ("overall_score", JsonValue::Float(score.overall_score)),
        ("rank", JsonValue::Str(score.rank.as_str().to_string())),
        (
            "matches",
            JsonValue::Array(score.matches.iter().cloned().map(JsonValue::Str).collect()),
        ),
        (
            "duplicates",
            JsonValue::Array(
                score
                    .duplicates
                    .iter()
                    .cloned()
                    .map(JsonValue::Str)
                    .collect(),
            ),
        ),
        (
            "misses",
            JsonValue::Array(score.misses.iter().cloned().map(JsonValue::Str).collect()),
        ),
    ])
    .to_json_pretty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_subcommands_cleanly() {
        assert_eq!(parse_args::<Vec<&str>, _>(vec![]).unwrap(), Command::Help);
        assert_eq!(parse_args(["--version"]).unwrap(), Command::Version);
        assert!(matches!(
            parse_args([
                "excavate", "--seed", "7", "--years", "600", "--damage", "0.2", "--format", "json"
            ])
            .unwrap(),
            Command::Excavate { .. }
        ));
        assert!(matches!(
            parse_args(["inspect", "--shard", "EP-005", "--reveal"]).unwrap(),
            Command::Inspect { reveal: true, .. }
        ));
        assert!(matches!(
            parse_args(["cognates", "--limit", "5"]).unwrap(),
            Command::Cognates { limit: 5, .. }
        ));
        assert!(matches!(
            parse_args(["decode", "--auto", "--rule", "p>b"]).unwrap(),
            Command::Decode { auto: true, .. }
        ));
        assert!(matches!(
            parse_args(["export-svg", "--shard", "EP-001", "--out", "out.svg"]).unwrap(),
            Command::ExportSvg { .. }
        ));
    }

    #[test]
    fn rejects_invalid_flags_and_out_of_range_parameters() {
        assert!(parse_args(["excavate", "--damage", "NaN"]).is_err());
        assert!(parse_args(["excavate", "--damage", "1.5"]).is_err());
        assert!(parse_args(["excavate", "--damage", "-0.1"]).is_err());
        assert!(parse_args(["excavate", "--years", "50"]).is_err());
        assert!(parse_args(["excavate", "--years", "9999"]).is_err());
        assert!(parse_args(["excavate", "--format", "yaml"]).is_err());
        assert!(parse_args(["cognates", "--limit", "0"]).is_err());
        assert!(parse_args(["inspect"]).is_err());
        assert!(parse_args(["decode"]).is_err());
        assert!(parse_args(["bogus"]).is_err());
        assert!(parse_args(["export-svg", "--shard", "EP-001"]).is_err());
    }
}
