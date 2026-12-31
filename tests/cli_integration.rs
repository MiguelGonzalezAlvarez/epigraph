//! End-to-end CLI integration tests for the `epigraph` binary.

use std::fs;
use std::process::Command;

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_epigraph")
}

#[test]
fn excavate_is_byte_deterministic_and_distinct_across_seeds() {
    let run = |seed: &str, fmt: &str| {
        let out = Command::new(bin_path())
            .args([
                "excavate", "--seed", seed, "--years", "720", "--damage", "0.3", "--format", fmt,
            ])
            .output()
            .expect("epigraph binary executes");
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).expect("utf-8 stdout")
    };

    let text_a1 = run("2026", "text");
    let text_a2 = run("2026", "text");
    let text_b = run("9001", "text");
    assert_eq!(text_a1, text_a2);
    assert_ne!(text_a1, text_b);

    let json_a1 = run("2026", "json");
    let json_a2 = run("2026", "json");
    assert_eq!(json_a1, json_a2);
    assert!(json_a1.contains("\"sound_shift_rules\""));
    assert!(json_a1.contains("\"eclipse_count\""));
    assert!(json_a1.contains("\"EP-012\""));
}

#[test]
fn inspect_cognates_decode_and_svg_export_work_end_to_end() {
    let inspect = Command::new(bin_path())
        .args(["inspect", "--seed", "42", "--shard", "EP-005", "--reveal"])
        .output()
        .unwrap();
    assert!(inspect.status.success());
    let inspect_str = String::from_utf8(inspect.stdout).unwrap();
    assert!(inspect_str.contains("BILINGUAL COLOPHON REGISTER"));
    assert!(inspect_str.contains("REVEALED GROUND TRUTH"));

    let cogs = Command::new(bin_path())
        .args([
            "cognates", "--seed", "42", "--damage", "0.0", "--limit", "8", "--format", "json",
        ])
        .output()
        .unwrap();
    assert!(cogs.status.success());
    let cogs_str = String::from_utf8(cogs.stdout).unwrap();
    assert!(cogs_str.contains("\"colophon\""));

    let dec = Command::new(bin_path())
        .args([
            "decode", "--seed", "42", "--damage", "0.1", "--auto", "--format", "json",
        ])
        .output()
        .unwrap();
    assert!(dec.status.success());
    let dec_str = String::from_utf8(dec.stdout).unwrap();
    assert!(dec_str.contains("\"auto_mode\": true"));
    assert!(dec_str.contains("\"rank\""));

    let svg_path = std::env::temp_dir().join("epigraph_cli_integration_plate.svg");
    let _ = fs::remove_file(&svg_path);
    let exp = Command::new(bin_path())
        .args([
            "export-svg",
            "--seed",
            "42",
            "--shard",
            "EP-005",
            "--out",
            svg_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        exp.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&exp.stderr)
    );
    let svg = fs::read_to_string(&svg_path).unwrap();
    let _ = fs::remove_file(&svg_path);
    assert!(svg.starts_with("<?xml version=\"1.0\""));
    assert!(svg.trim_end().ends_with("</svg>"));
    assert!(!svg.contains("NaN"));
}

#[test]
fn extreme_seeds_and_invalid_inputs_never_panic() {
    for seed in ["0", "18446744073709551615"] {
        let out = Command::new(bin_path())
            .args(["excavate", "--seed", seed, "--damage", "1.0"])
            .output()
            .unwrap();
        assert!(out.status.success(), "seed {seed} failed");
    }

    let bad_cases: [&[&str]; 5] = [
        &["inspect", "--shard", "EP-999"],
        &["decode", "--rule", "a>>b"],
        &["decode", "--proto", "sun=qxz"],
        &["excavate", "--damage", "NaN"],
        &["excavate", "--years", "50"],
    ];
    for args in bad_cases {
        let out = Command::new(bin_path()).args(args).output().unwrap();
        assert!(!out.status.success(), "expected failure for {args:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("error:"),
            "expected error message for {args:?}"
        );
        assert!(
            !stderr.contains("panicked"),
            "unexpected panic for {args:?}"
        );
    }
}

#[test]
fn review_regressions_are_permanently_pinned() {
    use epigraph::artifacts::ArtifactKind;
    use epigraph::decoder::{grade_hypotheses, mine_cognates, parse_proto_hypothesis};
    use epigraph::{excavate, SiteConfig};

    // 1. Digraph-boundary round-tripping across 50 seeds: exact proto words always score 1.0.
    for seed in 0..50u64 {
        let site = excavate(SiteConfig {
            seed,
            years: 800,
            damage: 0.25,
        });
        let inv = &site.evolution.inventory;
        let mut protos = Vec::new();
        for (&concept, word) in &site.evolution.proto.lexicon {
            let rendered = inv.render_ascii(word);
            let reparsed = inv
                .parse_ascii_word(&rendered)
                .unwrap_or_else(|| panic!("seed {seed} {concept}: failed to parse {rendered}"));
            assert_eq!(
                &reparsed, word,
                "seed {seed} {concept}: digraph collision in '{rendered}'"
            );
            protos.push(parse_proto_hypothesis(&format!("{concept}={rendered}"), inv).unwrap());
        }
        let score = grade_hypotheses(&[], &protos, &site.evolution);
        assert!(
            (score.proto_similarity - 1.0).abs() < 1e-9,
            "seed {seed}: expected 1.0 exact proto similarity, got {}",
            score.proto_similarity
        );
    }

    // 2. --years 5000 never clamps founding/end/C14 dates to 0 BCE.
    let old_site = excavate(SiteConfig {
        seed: 2026,
        years: 5000,
        damage: 0.25,
    });
    assert!(old_site.history.founding_bce > old_site.history.total_years);
    for s in &old_site.history.strata {
        assert!(
            s.c14_bce_center >= 500,
            "stratum {} clamped to {} BCE",
            s.label,
            s.c14_bce_center
        );
    }
    let old_out = Command::new(bin_path())
        .args(["excavate", "--seed", "2026", "--years", "5000"])
        .output()
        .unwrap();
    assert!(old_out.status.success());
    let old_stdout = String::from_utf8(old_out.stdout).unwrap();
    assert!(!old_stdout.contains("→ 0 BCE"));

    // 3. Heavy erosion (damage=0.8) never ranks damaged pairs at 1.000.
    let eroded = excavate(SiteConfig {
        seed: 2026,
        years: 800,
        damage: 0.8,
    });
    let cogs = mine_cognates(&eroded.surface_artifacts(), &eroded.evolution.inventory, 50);
    for c in &cogs {
        if c.form_a.contains('?') || c.form_b.contains('?') {
            assert!(
                c.similarity < 0.99,
                "damaged pair {} / {} over-scored at {}",
                c.form_a,
                c.form_b,
                c.similarity
            );
        }
    }

    // 4. Colophon concepts are disjoint across all 4 bilingual stones.
    let intact = excavate(SiteConfig {
        seed: 2026,
        years: 800,
        damage: 0.0,
    });
    let colophons: Vec<_> = intact
        .artifacts
        .iter()
        .filter(|a| a.kind == ArtifactKind::Colophon)
        .collect();
    assert_eq!(colophons.len(), 4);
    let mut seen_col = std::collections::BTreeSet::new();
    for col in colophons {
        for p in &col.colophon_pairs {
            let item = format!(
                "{}:{}",
                p.coastal.render_ascii(&intact.evolution.inventory),
                p.highland.render_ascii(&intact.evolution.inventory)
            );
            assert!(
                seen_col.insert(item.clone()),
                "duplicate colophon pair {item}"
            );
        }
    }

    // 5. inspect --reveal exposes sound_shift_rules, semantic_shifts, canonical_lines, and IPA.
    let rev_json = Command::new(bin_path())
        .args([
            "inspect", "--seed", "2026", "--shard", "EP-005", "--reveal", "--format", "json",
        ])
        .output()
        .unwrap();
    assert!(rev_json.status.success());
    let rev_str = String::from_utf8(rev_json.stdout).unwrap();
    assert!(rev_str.contains("\"sound_shift_rules\""));
    assert!(rev_str.contains("\"semantic_shifts\""));
    assert!(rev_str.contains("\"canonical_lines\""));
    assert!(rev_str.contains("\"ipa\""));

    // 6. Unrelated --proto guess does not achieve Epigrapher rank.
    let bad_proto = Command::new(bin_path())
        .args([
            "decode", "--seed", "2026", "--proto", "sun=pata", "--format", "json",
        ])
        .output()
        .unwrap();
    assert!(bad_proto.status.success());
    let bad_proto_str = String::from_utf8(bad_proto.stdout).unwrap();
    assert!(
        !bad_proto_str.contains("\"rank\": \"Epigrapher\"")
            && !bad_proto_str.contains("\"rank\": \"Champollion\""),
        "unrelated proto guess inflated rank: {bad_proto_str}"
    );

    // 7. CLI edges: -0.0 normalized, --out "" exits 2, trailing args after help/version rejected, dup --proto rejected.
    let neg_zero = Command::new(bin_path())
        .args([
            "excavate", "--seed", "2026", "--damage", "-0.0", "--format", "json",
        ])
        .output()
        .unwrap();
    assert!(neg_zero.status.success());
    assert!(!String::from_utf8(neg_zero.stdout)
        .unwrap()
        .contains("-0.000000"));

    for bad in [
        vec!["export-svg", "--shard", "EP-005", "--out", ""],
        vec!["help", "--bogus"],
        vec!["--version", "--bogus"],
        vec!["decode", "--proto", "sun=muma", "--proto", "sun=pata"],
    ] {
        let out = Command::new(bin_path()).args(&bad).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "expected exit 2 for {bad:?}");
    }
}
