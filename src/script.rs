//! Articulatory featural glyph script, terminal tablet plates, and chiseled SVG exporter.

use std::fmt::Write as _;

use crate::artifacts::{Artifact, DamageKind, GlyphSlot, Material};
use crate::phonology::{
    Articulation, Manner, Phoneme, PhonemeInventory, Place, VowelBackness, VowelHeight,
};
use crate::rng::Rng;
use crate::ExcavationSite;

/// Escapes special XML characters so generated SVG is always well-formed.
pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// Maps a phoneme deterministically to a printable geometric Unicode featural glyph.
pub fn glyph_char(phoneme: &Phoneme) -> char {
    match phoneme.ascii {
        "p" => '⊓',
        "t" => '⊤',
        "k" => '⌤',
        "b" => '⊔',
        "d" => '⊥',
        "g" => '⍉',
        "f" => '⊢',
        "s" => '⋉',
        "sh" => '⋈',
        "h" => '⫯',
        "v" => '⊣',
        "z" => '⋊',
        "dh" => '‡',
        "gh" => '⌸',
        "ch" => '⟁',
        "m" => '⩀',
        "n" => '⩅',
        "ng" => '⩈',
        "r" => '∿',
        "l" => '⧖',
        "a" => '△',
        "e" => '◇',
        "i" => '∙',
        "o" => '○',
        "u" => '◎',
        _ => '□',
    }
}

/// Renders the full 6-stratum excavation cross-section for terminal output.
pub fn render_strata_ascii(site: &ExcavationSite) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "╔══════════════════════════════════════════════════════════════════════════╗"
    );
    let site_line = format!(
        "  SITE: {:<32}  SEED: {}",
        truncate_chars(&site.evolution.proto.name, 32),
        site.config.seed
    );
    let _ = writeln!(out, "║{}║", pad_chars(&site_line, 74));
    let span_line = format!(
        "  SPAN: {} yrs ({} BCE → {} BCE)  DAMAGE: {:>4.0}%  NUMERALS: {}",
        site.history.total_years,
        site.history.founding_bce,
        site.history
            .founding_bce
            .saturating_sub(site.history.total_years),
        site.config.damage * 100.0,
        if site.evolution.proto.numerals.base.radix() == 12 {
            "base-12"
        } else {
            "base-20"
        }
    );
    let _ = writeln!(out, "║{}║", pad_chars(&span_line, 74));
    let _ = writeln!(
        out,
        "╠══════════════════════════════════════════════════════════════════════════╣"
    );

    // Display youngest stratum (I) on top down to oldest (VI) on the bottom.
    for stratum in site.history.strata.iter().rev() {
        let finds: String = site
            .artifacts
            .iter()
            .filter(|a| a.stratum_index == stratum.index)
            .map(|a| format!("{} {} ({})", a.kind.marker(), a.id, a.kind.as_str()))
            .collect::<Vec<_>>()
            .join("  ");
        let row1 = format!(
            " {:>3}-{:<3}cm │ Stratum {:<3} [{:<6}] │ C14: {:>4}±{:<2} BCE │ Ruler: {:<10}",
            stratum.depth_end_cm,
            stratum.depth_start_cm,
            stratum.label,
            stratum.epoch.as_str(),
            stratum.c14_bce_center,
            stratum.c14_sigma_years,
            truncate_chars(&stratum.ruler.name, 10)
        );
        let _ = writeln!(out, "║{} ║", pad_chars(&row1, 73));
        let row2 = format!(
            "           │ soil: {:<26} │ {:<24}",
            truncate_chars(stratum.soil, 26),
            truncate_chars(&finds, 24)
        );
        let _ = writeln!(out, "║{} ║", pad_chars(&row2, 73));
        for ev in &stratum.events {
            let ev_row = format!(
                "           │   yr {:>4}: {} ({})",
                ev.year,
                ev.kind.as_str(),
                ev.dialect.as_str(),
            );
            let _ = writeln!(out, "║{} ║", pad_chars(&ev_row, 73));
        }
        if stratum.index > 0 {
            let _ = writeln!(
                out,
                "╟───────────┴──────────────────────────────────────────────────────────────╢"
            );
        }
    }
    let _ = writeln!(
        out,
        "╚══════════════════════════════════════════════════════════════════════════╝"
    );
    let _ = writeln!(
        out,
        "Markers: ◆ Stele   ▤ Ledger   ◉ Almanac   ≋ Lament   ◫ Colophon"
    );
    out
}

/// Renders an individual weathered stone tablet plate in Unicode box-drawing style.
pub fn render_tablet_ascii(artifact: &Artifact, inv: &PhonemeInventory, reveal: bool) -> String {
    let mut out = String::new();
    let header_tag = format!(
        "━━ {}  {}  [{}] ",
        artifact.id,
        artifact.kind.marker(),
        artifact.material.as_str()
    );
    let fill_len = 74usize.saturating_sub(header_tag.chars().count());
    let _ = writeln!(out, "┏{}{}┓", header_tag, "━".repeat(fill_len));
    let _ = writeln!(out, "┃ Title:   {}", artifact.title);
    let _ = writeln!(
        out,
        "┃ Horizon: Stratum {} ({} / {})  ·  Year {}  ·  C14: {}±{} BCE",
        artifact.stratum_label,
        artifact.epoch,
        artifact.dialect,
        artifact.year,
        artifact.c14_bce_center,
        artifact.c14_sigma_years
    );
    let _ = writeln!(
        out,
        "┃ Damage:  {}/{} slots illegible ({:.1}%)  ·  Copy gen: {}",
        artifact.damaged_slots,
        artifact.total_slots,
        artifact.lacuna_ratio() * 100.0,
        artifact.copy_generations
    );
    let _ = writeln!(
        out,
        "┣━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┫"
    );
    let _ = writeln!(
        out,
        "┃ INSCRIBED SURFACE (featural glyphs / transliteration):"
    );

    for (l_idx, line) in artifact.surface_lines.iter().enumerate() {
        let mut glyphs = String::new();
        let mut ascii = String::new();
        for (w_idx, word) in line.iter().enumerate() {
            if w_idx > 0 {
                glyphs.push_str(" · ");
                ascii.push(' ');
            }
            for slot in &word.slots {
                match slot {
                    GlyphSlot::Intact(id) => {
                        let ph = inv.get(*id);
                        glyphs.push(glyph_char(ph));
                        ascii.push_str(ph.ascii);
                    }
                    GlyphSlot::Lacuna(dk) => {
                        glyphs.push(dk.glyph());
                        ascii.push('?');
                    }
                }
            }
        }
        let _ = writeln!(out, "┃  L{}  {}", l_idx + 1, glyphs);
        let _ = writeln!(out, "┃      [{ascii}]");
    }

    if !artifact.colophon_pairs.is_empty() {
        let _ = writeln!(out, "┃");
        let _ = writeln!(out, "┃ BILINGUAL COLOPHON REGISTER (Coastal ⇔ Highland):");
        for (p_idx, pair) in artifact.colophon_pairs.iter().enumerate() {
            let c_g = surface_glyphs(&pair.coastal.slots, inv);
            let h_g = surface_glyphs(&pair.highland.slots, inv);
            let _ = writeln!(
                out,
                "┃  P{:02}  {} ({})  ⇔  {} ({})",
                p_idx + 1,
                c_g,
                pair.coastal.render_ascii(inv),
                h_g,
                pair.highland.render_ascii(inv)
            );
        }
    }

    let _ = writeln!(out, "┃");
    let _ = writeln!(out, "┃ Note: {}", artifact.marginalia);

    if reveal {
        let _ = writeln!(
            out,
            "┣━━ REVEALED GROUND TRUTH (hidden from solver) ━━━━━━━━━━━━━━━━━━━━━━━━━━━━┫"
        );
        for (l_idx, (words, glosses)) in artifact
            .ground_truth_lines
            .iter()
            .zip(artifact.ground_truth_glosses.iter())
            .enumerate()
        {
            let rendered_words: Vec<String> = words
                .iter()
                .zip(glosses.iter())
                .map(|(w, g)| format!("{} ({g})", inv.render_ascii(w)))
                .collect();
            let _ = writeln!(out, "┃  L{}  {}", l_idx + 1, rendered_words.join("  "));
        }
        if artifact.scribal_edits.is_empty() {
            let _ = writeln!(out, "┃  Scribal edits: none recorded");
        } else {
            for edit in &artifact.scribal_edits {
                let _ = writeln!(
                    out,
                    "┃  Scribal gen {}: {} — {}",
                    edit.generation, edit.kind, edit.detail
                );
            }
        }
    }

    let _ = writeln!(
        out,
        "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛"
    );
    out
}

fn surface_glyphs(slots: &[GlyphSlot], inv: &PhonemeInventory) -> String {
    slots
        .iter()
        .map(|s| match s {
            GlyphSlot::Intact(id) => glyph_char(inv.get(*id)),
            GlyphSlot::Lacuna(dk) => dk.glyph(),
        })
        .collect()
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let mut out: String = s.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn pad_chars(s: &str, width: usize) -> String {
    let trimmed = truncate_chars(s, width);
    let len = trimmed.chars().count();
    if len >= width {
        trimmed
    } else {
        format!("{trimmed}{}", " ".repeat(width - len))
    }
}

/// Exports a standalone chiseled SVG museum plate of an excavated artifact.
pub fn render_tablet_svg(artifact: &Artifact, inv: &PhonemeInventory) -> String {
    let width = 920u32;
    let extra_rows = artifact.colophon_pairs.len();
    let height = 430u32 + (extra_rows as u32) * 34;

    let (fill_top, fill_bot, stroke_col, ink_col, accent_col) = match artifact.material {
        Material::Basalt => ("#36383d", "#232529", "#52565e", "#ece6d8", "#c8a96e"),
        Material::Limestone => ("#d8d1bf", "#bfb69f", "#8f8670", "#2f2a22", "#6e5a3a"),
        Material::Terracotta => ("#b86f4c", "#8f4e32", "#613320", "#f7ead9", "#f2c17d"),
        Material::Sandstone => ("#cfa97e", "#a98157", "#785838", "#2d2217", "#5c3b1e"),
    };

    let mut svg = String::new();
    let _ = writeln!(svg, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}">"#
    );
    let _ = writeln!(
        svg,
        "  <title>{}</title>",
        xml_escape(&format!("{} — {}", artifact.id, artifact.title))
    );
    let _ = writeln!(
        svg,
        r##"  <defs>
    <linearGradient id="stone" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{fill_top}"/>
      <stop offset="100%" stop-color="{fill_bot}"/>
    </linearGradient>
  </defs>"##
    );

    // Gallery backdrop.
    let _ = writeln!(
        svg,
        r##"  <rect x="0" y="0" width="{width}" height="{height}" fill="#171614"/>"##
    );

    // Chiseled irregular stone slab polygon.
    let slab_bot = height - 76;
    let slab_pts = format!(
        "58,52 190,42 460,48 730,40 864,58 874,{} 852,{slab_bot} 612,{} 290,{} 64,{slab_bot} 44,210",
        height / 2,
        slab_bot + 10,
        slab_bot - 4
    );
    let _ = writeln!(
        svg,
        r#"  <polygon points="{slab_pts}" fill="url(#stone)" stroke="{stroke_col}" stroke-width="3"/>"#
    );

    // Recessed register border inside slab.
    let _ = writeln!(
        svg,
        r#"  <rect x="82" y="84" width="756" height="{}" rx="4" fill="none" stroke="{accent_col}" stroke-opacity="0.45" stroke-width="1.5"/>"#,
        slab_bot - 118
    );

    // Header label.
    let header = format!(
        "{}  ·  {} ({})  ·  Stratum {}  ·  {}±{} BCE",
        artifact.id,
        artifact.title,
        artifact.material.as_str(),
        artifact.stratum_label,
        artifact.c14_bce_center,
        artifact.c14_sigma_years
    );
    let _ = writeln!(
        svg,
        r#"  <text x="102" y="114" fill="{accent_col}" font-family="monospace" font-size="14" letter-spacing="1.2">{}</text>"#,
        xml_escape(&header)
    );

    // Draw carved vector articulatory glyphs line by line.
    let mut y = 166.0f64;
    for (l_idx, line) in artifact.surface_lines.iter().enumerate() {
        let _ = writeln!(
            svg,
            r#"  <text x="102" y="{y:.1}" fill="{accent_col}" font-family="monospace" font-size="12" opacity="0.8">L{}</text>"#,
            l_idx + 1
        );
        let mut x = 142.0f64;
        for word in line {
            for slot in &word.slots {
                draw_svg_slot(&mut svg, x, y - 12.0, *slot, inv, ink_col, accent_col);
                x += 26.0;
                if x > 805.0 {
                    x = 142.0;
                    y += 38.0;
                }
            }
            x += 18.0;
        }
        let ascii_line: String = line
            .iter()
            .map(|w| w.render_ascii(inv))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            svg,
            r#"  <text x="142" y="{:.1}" fill="{ink_col}" font-family="monospace" font-size="12" opacity="0.72">{}</text>"#,
            y + 20.0,
            xml_escape(&ascii_line)
        );
        y += 58.0;
    }

    // Colophon bilingual pairs if present.
    if !artifact.colophon_pairs.is_empty() {
        let _ = writeln!(
            svg,
            r#"  <text x="102" y="{y:.1}" fill="{accent_col}" font-family="monospace" font-size="12" letter-spacing="1">BILINGUAL COLOPHON (COASTAL ⇔ HIGHLAND)</text>"#
        );
        y += 28.0;
        for pair in &artifact.colophon_pairs {
            let mut x = 112.0f64;
            for slot in &pair.coastal.slots {
                draw_svg_slot(&mut svg, x, y - 11.0, *slot, inv, ink_col, accent_col);
                x += 21.0;
            }
            let _ = writeln!(
                svg,
                r#"  <text x="360" y="{y:.1}" fill="{accent_col}" font-family="monospace" font-size="13">⇔</text>"#
            );
            let mut xh = 398.0f64;
            for slot in &pair.highland.slots {
                draw_svg_slot(&mut svg, xh, y - 11.0, *slot, inv, ink_col, accent_col);
                xh += 21.0;
            }
            let pair_text = format!(
                "{} / {}",
                pair.coastal.render_ascii(inv),
                pair.highland.render_ascii(inv)
            );
            let _ = writeln!(
                svg,
                r#"  <text x="650" y="{y:.1}" fill="{ink_col}" font-family="monospace" font-size="12" opacity="0.78">{}</text>"#,
                xml_escape(&pair_text)
            );
            y += 32.0;
        }
    }

    // Procedural geological fractures proportional to damage ratio.
    let mut crack_rng = Rng::new(artifact.crack_seed);
    let crack_count = if artifact.damaged_slots == 0 {
        0
    } else {
        1 + ((artifact.lacuna_ratio() * 4.0).round() as usize)
    };
    for _ in 0..crack_count {
        let mut cx = 90.0 + crack_rng.next_f64() * 720.0;
        let mut cy = 48.0 + crack_rng.next_f64() * 90.0;
        let mut pts = format!("{cx:.1},{cy:.1}");
        for _ in 0..6 {
            cx = (cx + (crack_rng.next_f64() - 0.5) * 90.0).clamp(56.0, 860.0);
            cy = (cy + 30.0 + crack_rng.next_f64() * 60.0).clamp(48.0, slab_bot as f64);
            let _ = write!(pts, " {cx:.1},{cy:.1}");
        }
        let _ = writeln!(
            svg,
            r##"  <polyline points="{pts}" fill="none" stroke="#141312" stroke-opacity="0.55" stroke-width="2" stroke-linejoin="round"/>"##
        );
    }

    // Museum scale bar & caption footer.
    let foot_y = height - 42;
    let _ = writeln!(
        svg,
        r##"  <rect x="58" y="{foot_y}" width="120" height="6" fill="#d9cbb0"/>"##
    );
    let _ = writeln!(
        svg,
        r##"  <rect x="118" y="{foot_y}" width="60" height="6" fill="#5e5445"/>"##
    );
    let _ = writeln!(
        svg,
        r##"  <text x="58" y="{}" fill="#cfc4b0" font-family="monospace" font-size="11">10 cm</text>"##,
        foot_y + 22
    );
    let footer = format!(
        "Damage: {}/{} ({:.1}%)  ·  {}",
        artifact.damaged_slots,
        artifact.total_slots,
        artifact.lacuna_ratio() * 100.0,
        artifact.marginalia
    );
    let _ = writeln!(
        svg,
        r##"  <text x="210" y="{}" fill="#cfc4b0" font-family="monospace" font-size="11">{}</text>"##,
        foot_y + 10,
        xml_escape(&footer)
    );
    let _ = writeln!(svg, "</svg>");
    svg
}

/// Renders an articulatory vector glyph directly from phonetic features.
fn draw_svg_slot(
    svg: &mut String,
    x: f64,
    y: f64,
    slot: GlyphSlot,
    inv: &PhonemeInventory,
    ink: &str,
    accent: &str,
) {
    match slot {
        GlyphSlot::Lacuna(dk) => {
            let opacity = match dk {
                DamageKind::Erosion => "0.35",
                DamageKind::Spalling => "0.52",
                DamageKind::Char => "0.75",
                DamageKind::Fracture => "0.65",
            };
            let _ = writeln!(
                svg,
                r#"  <rect x="{x:.1}" y="{y:.1}" width="17" height="17" rx="2" fill="{accent}" fill-opacity="{opacity}" stroke="{ink}" stroke-opacity="0.3" stroke-dasharray="2,2"/>"#
            );
        }
        GlyphSlot::Intact(pid) => {
            let ph = inv.get(pid);
            let cx = x + 8.5;
            let cy = y + 8.5;
            match ph.art {
                Articulation::Vowel {
                    height,
                    backness,
                    rounded,
                } => {
                    let rx = match backness {
                        VowelBackness::Front => 5.0,
                        VowelBackness::Central => 6.5,
                        VowelBackness::Back => 7.5,
                    };
                    let ry = match height {
                        VowelHeight::High => 4.0,
                        VowelHeight::Mid => 6.0,
                        VowelHeight::Low => 7.5,
                    };
                    if rounded {
                        let _ = writeln!(
                            svg,
                            r#"  <ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="none" stroke="{accent}" stroke-width="1.8"/>"#
                        );
                    } else {
                        let _ = writeln!(
                            svg,
                            r#"  <polygon points="{cx:.1},{:.1} {:.1},{cy:.1} {cx:.1},{:.1} {:.1},{cy:.1}" fill="none" stroke="{accent}" stroke-width="1.7"/>"#,
                            cy - ry,
                            cx + rx,
                            cy + ry,
                            cx - rx
                        );
                    }
                }
                Articulation::Consonant {
                    place,
                    manner,
                    voiced,
                } => {
                    // Place determines base frame orientation; manner adds stroke motif.
                    let path = match place {
                        Place::Bilabial => {
                            format!(
                                "M {x:.1},{:.1} L {x:.1},{:.1} L {:.1},{:.1}",
                                y + 16.0,
                                y + 3.0,
                                x + 16.0,
                                y + 3.0
                            )
                        }
                        Place::Labiodental => {
                            format!(
                                "M {x:.1},{:.1} L {:.1},{:.1} L {x:.1},{:.1}",
                                y + 2.0,
                                x + 16.0,
                                y + 9.0,
                                y + 16.0
                            )
                        }
                        Place::Dental => {
                            format!(
                                "M {cx:.1},{:.1} L {cx:.1},{:.1} M {:.1},{:.1} L {:.1},{:.1}",
                                y + 2.0,
                                y + 16.0,
                                x + 2.0,
                                y + 6.0,
                                x + 15.0,
                                y + 6.0
                            )
                        }
                        Place::Alveolar => {
                            format!(
                                "M {x:.1},{:.1} L {:.1},{:.1} M {cx:.1},{:.1} L {cx:.1},{:.1}",
                                y + 4.0,
                                x + 16.0,
                                y + 4.0,
                                y + 4.0,
                                y + 16.0
                            )
                        }
                        Place::Postalveolar => {
                            format!(
                                "M {x:.1},{:.1} L {cx:.1},{:.1} L {:.1},{:.1}",
                                y + 16.0,
                                y + 2.0,
                                x + 16.0,
                                y + 16.0
                            )
                        }
                        Place::Velar => {
                            format!(
                                "M {:.1},{:.1} L {x:.1},{:.1} L {:.1},{:.1}",
                                x + 15.0,
                                y + 3.0,
                                y + 9.0,
                                x + 15.0,
                                y + 15.0
                            )
                        }
                        Place::Glottal => {
                            format!(
                                "M {x:.1},{:.1} L {:.1},{:.1} M {x:.1},{:.1} L {:.1},{:.1}",
                                y + 15.0,
                                x + 15.0,
                                y + 3.0,
                                y + 3.0,
                                x + 15.0,
                                y + 15.0
                            )
                        }
                    };
                    let _ = writeln!(
                        svg,
                        r#"  <path d="{path}" fill="none" stroke="{ink}" stroke-width="1.8" stroke-linecap="square"/>"#
                    );
                    if matches!(manner, Manner::Fricative | Manner::Affricate) {
                        let _ = writeln!(
                            svg,
                            r#"  <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{ink}" stroke-width="1.4"/>"#,
                            x + 3.0,
                            y + 13.0,
                            x + 14.0,
                            y + 13.0
                        );
                    } else if matches!(manner, Manner::Nasal) {
                        let _ = writeln!(
                            svg,
                            r#"  <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{ink}" stroke-width="1.2"/>"#,
                            x + 2.0,
                            y + 1.5,
                            x + 15.0,
                            y + 1.5
                        );
                    }
                    if voiced {
                        let _ = writeln!(
                            svg,
                            r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="1.9" fill="{accent}"/>"#
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::excavate;
    use crate::SiteConfig;

    #[test]
    fn xml_escape_handles_all_reserved_characters() {
        assert_eq!(
            xml_escape(r#"a & b < c > d "e" 'f'"#),
            "a &amp; b &lt; c &gt; d &quot;e&quot; &apos;f&apos;"
        );
    }

    #[test]
    fn every_phoneme_maps_to_non_control_printable_glyph() {
        let inv = PhonemeInventory::standard();
        for p in inv.all() {
            let g = glyph_char(p);
            assert!(!g.is_control() && !g.is_whitespace());
        }
    }

    #[test]
    fn ascii_tablet_hides_ground_truth_unless_reveal_is_true() {
        let site = excavate(SiteConfig {
            seed: 42,
            years: 800,
            damage: 0.35,
        });
        let art = &site.artifacts[0];
        let surface = render_tablet_ascii(art, &site.evolution.inventory, false);
        let revealed = render_tablet_ascii(art, &site.evolution.inventory, true);
        assert!(!surface.contains("REVEALED GROUND TRUTH"));
        assert!(revealed.contains("REVEALED GROUND TRUTH"));
    }

    #[test]
    fn svg_export_is_well_formed_and_contains_no_nan_or_inf() {
        let site = excavate(SiteConfig {
            seed: 101,
            years: 800,
            damage: 0.4,
        });
        let colophon = site
            .artifacts
            .iter()
            .find(|a| a.kind == crate::artifacts::ArtifactKind::Colophon)
            .expect("colophon exists");
        let svg = render_tablet_svg(colophon, &site.evolution.inventory);
        assert!(svg.starts_with("<?xml version=\"1.0\""));
        assert!(svg.contains("<svg "));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(!svg.contains("NaN"));
        assert!(!svg.contains("inf"));
        assert_eq!(svg.matches("<svg ").count(), svg.matches("</svg>").count());
        assert_eq!(
            svg.matches("<defs>").count(),
            svg.matches("</defs>").count()
        );
        assert_eq!(
            svg.matches("<title>").count(),
            svg.matches("</title>").count()
        );
    }
}
