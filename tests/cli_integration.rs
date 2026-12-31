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
