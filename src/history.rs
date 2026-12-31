//! Procedural civilization timeline, stratigraphic horizons, rulers, and eclipse cycles.

use crate::phonology::{Dialect, Epoch, LanguageEvolution};
use crate::rng::Rng;

/// Number of archaeological strata generated per excavation site.
pub const STRATUM_COUNT: usize = 6;

/// Historical event flavor inside a stratigraphic layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// Initial settlement and shrine foundation.
    Founding,
    /// Monument or temple dedication.
    TempleBuilt,
    /// Bumper grain/salt surplus year.
    Abundance,
    /// Extended drought or crop failure.
    Drought,
    /// Political/linguistic split into Coastal and Highland houses.
    Schism,
    /// Diplomatic treaty or boundary settlement.
    Treaty,
    /// Scribal standardization or canon copy reform.
    ScribalReform,
    /// Conflict or fire destroying archive chambers.
    Conflagration,
    /// Final abandonment and alluvial burial.
    Abandonment,
}

impl EventKind {
    /// Short readable label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Founding => "Founding",
            Self::TempleBuilt => "Temple Dedication",
            Self::Abundance => "Trade Surplus",
            Self::Drought => "Great Drought",
            Self::Schism => "Dialect Schism",
            Self::Treaty => "Boundary Treaty",
            Self::ScribalReform => "Scribal Reform",
            Self::Conflagration => "Archive Fire",
            Self::Abandonment => "Final Burial",
        }
    }
}

/// A named historical event anchored to a local civilization year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalEvent {
    /// Year offset from founding (`0..=total_years`).
    pub year: u32,
    /// Event category.
    pub kind: EventKind,
    /// Primary dialect community involved.
    pub dialect: Dialect,
    /// Concise archival description.
    pub summary: String,
}

/// Ruler reigning during a stratigraphic layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruler {
    /// Ruler name synthesized in the epoch's dialect.
    pub name: String,
    /// Dialect house.
    pub dialect: Dialect,
    /// Reign start year.
    pub start_year: u32,
    /// Reign end year.
    pub end_year: u32,
}

/// Deterministic astronomical solar eclipse observation based on a Saros-like cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EclipseRecord {
    /// Civilization year of observation.
    pub year: u32,
    /// Saros cycle index.
    pub cycle_index: u32,
    /// Approximate totality magnitude percentage (`58..=100`).
    pub magnitude_pct: u32,
    /// Associated prophetic omen.
    pub omen: &'static str,
}

/// A single excavated stratigraphic layer (index `0` is deepest/oldest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stratum {
    /// Depth index (`0` = deepest/oldest, `5` = shallowest/youngest).
    pub index: usize,
    /// Roman-numeral archaeological label (`VI` deepest to `I` surface).
    pub label: &'static str,
    /// Dominant linguistic epoch.
    pub epoch: Epoch,
    /// Sediment matrix composition.
    pub soil: &'static str,
    /// Lower burial depth in centimeters.
    pub depth_start_cm: u32,
    /// Upper burial depth in centimeters.
    pub depth_end_cm: u32,
    /// Local civilization start year (inclusive).
    pub start_year: u32,
    /// Local civilization end year (inclusive).
    pub end_year: u32,
    /// Estimated calibrated carbon-14 year BCE center.
    pub c14_bce_center: u32,
    /// Carbon-14 uncertainty window (`±` years).
    pub c14_sigma_years: u32,
    /// Primary ruler of the horizon.
    pub ruler: Ruler,
    /// Events recorded in this stratum.
    pub events: Vec<HistoricalEvent>,
}

/// Complete simulated civilization history spanning six contiguous strata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivilizationHistory {
    /// Total duration in years.
    pub total_years: u32,
    /// Founding date BCE (for radiocarbon display).
    pub founding_bce: u32,
    /// Six ordered stratigraphic layers (index `0` = oldest/deepest).
    pub strata: Vec<Stratum>,
    /// Recorded solar eclipse omens across the civilization span.
    pub eclipses: Vec<EclipseRecord>,
}

/// Simulates a full 6-stratum civilization history across `total_years`.
pub fn simulate_history(
    rng: &mut Rng,
    total_years: u32,
    evolution: &LanguageEvolution,
) -> CivilizationHistory {
    let base_bce = total_years.saturating_add(500).max(1800);
    let founding_bce = base_bce + rng.range_u32(0, 1400);
    let soils = [
        "riverine silt & obsidian gravel",
        "compacted ochre clay",
        "ash-laced mudbrick rubble",
        "calcareous limestone fill",
        "wind-blown terracotta loam",
        "dark alluvial topsoil",
    ];
    let labels = ["VI", "V", "IV", "III", "II", "I"];
    let omens = [
        "grain stores sealed against locusts",
        "bronze tithe doubled at the river gate",
        "coastal fleets kept inside the harbor",
        "oaths renewed beneath darkened sky",
        "highland beacons lit for seven nights",
        "royal seal broken and recast in clay",
    ];

    let mut strata = Vec::with_capacity(STRATUM_COUNT);
    let base_depth_cm = 480 + rng.range_u32(0, 180);
    let layer_thickness = base_depth_cm / (STRATUM_COUNT as u32);

    for (idx, &label) in labels.iter().enumerate() {
        let start_year = ((idx as u64) * (total_years as u64) / (STRATUM_COUNT as u64)) as u32;
        let end_year = if idx + 1 == STRATUM_COUNT {
            total_years
        } else {
            (((idx + 1) as u64) * (total_years as u64) / (STRATUM_COUNT as u64)) as u32
        };

        let epoch = match idx {
            0 | 1 => Epoch::Early,
            2 | 3 => Epoch::Middle,
            _ => Epoch::Late,
        };
        let dialect = match idx {
            0 => Dialect::Proto,
            1 | 2 | 4 => Dialect::Coastal,
            _ => Dialect::Highland,
        };

        let depth_start_cm = base_depth_cm.saturating_sub((idx as u32) * layer_thickness);
        let depth_end_cm = if idx + 1 == STRATUM_COUNT {
            15
        } else {
            base_depth_cm.saturating_sub(((idx + 1) as u32) * layer_thickness)
        };

        let mid_year = start_year + (end_year.saturating_sub(start_year)) / 2;
        let c14_bce_center = founding_bce.saturating_sub(mid_year);
        let c14_sigma_years = 22 + rng.range_u32(0, 34);

        let ruler = Ruler {
            name: evolution.generate_person_name(rng, epoch, dialect),
            dialect,
            start_year,
            end_year,
        };

        let mut events = Vec::new();
        let ev_year = |r: &mut Rng| -> u32 {
            if end_year <= start_year {
                start_year
            } else {
                r.range_u32(start_year, end_year)
            }
        };

        match idx {
            0 => {
                events.push(HistoricalEvent {
                    year: start_year,
                    kind: EventKind::Founding,
                    dialect: Dialect::Proto,
                    summary: format!(
                        "{} establishes riverine citadel under {}",
                        evolution.proto.name, ruler.name
                    ),
                });
                events.push(HistoricalEvent {
                    year: ev_year(rng),
                    kind: EventKind::TempleBuilt,
                    dialect: Dialect::Proto,
                    summary: "First stepped basalt sanctuary raised beside the floodwall"
                        .to_string(),
                });
            }
            2 => {
                events.push(HistoricalEvent {
                    year: start_year + (end_year - start_year) / 3,
                    kind: EventKind::Schism,
                    dialect: Dialect::Highland,
                    summary: format!(
                        "Merchants split between {} and {}",
                        evolution.coastal_name, evolution.highland_name
                    ),
                });
                events.push(HistoricalEvent {
                    year: ev_year(rng),
                    kind: EventKind::Treaty,
                    dialect: Dialect::Coastal,
                    summary: "Bilingual boundary stones erected along the salt pass".to_string(),
                });
            }
            4 => {
                events.push(HistoricalEvent {
                    year: ev_year(rng),
                    kind: EventKind::Conflagration,
                    dialect: Dialect::Coastal,
                    summary: "Kiln fire bakes uncataloged clay ledgers into hard ceramic"
                        .to_string(),
                });
            }
            5 => {
                events.push(HistoricalEvent {
                    year: ev_year(rng),
                    kind: EventKind::Drought,
                    dialect: Dialect::Highland,
                    summary: "Multi-year drought empties upper cisterns and granaries".to_string(),
                });
                events.push(HistoricalEvent {
                    year: end_year,
                    kind: EventKind::Abandonment,
                    dialect: Dialect::Proto,
                    summary: "Final scribes seal archive vault prior to alluvial burial"
                        .to_string(),
                });
            }
            _ => {
                let kind = if rng.chance(0.5) {
                    EventKind::Abundance
                } else {
                    EventKind::ScribalReform
                };
                let summary = match kind {
                    EventKind::Abundance => {
                        "Caravans deliver surplus bronze ingots and sea salt".to_string()
                    }
                    _ => "Chancery decrees updated syllabic spelling conventions".to_string(),
                };
                events.push(HistoricalEvent {
                    year: ev_year(rng),
                    kind,
                    dialect,
                    summary,
                });
            }
        }
        events.sort_by_key(|e| e.year);

        strata.push(Stratum {
            index: idx,
            label,
            epoch,
            soil: soils[idx],
            depth_start_cm,
            depth_end_cm,
            start_year,
            end_year,
            c14_bce_center,
            c14_sigma_years,
            ruler,
            events,
        });
    }

    // Generate deterministic Saros-period eclipses (~18.03 years scaled to local calendar).
    let mut eclipses = Vec::new();
    let offset = 7 + rng.range_u32(0, 14);
    let mut year = offset;
    let mut cycle = 1u32;
    while year <= total_years {
        let magnitude_pct = 58 + rng.range_u32(0, 43);
        let omen = omens[rng.range_usize(omens.len())];
        eclipses.push(EclipseRecord {
            year,
            cycle_index: cycle,
            magnitude_pct,
            omen,
        });
        year += 54 + rng.range_u32(0, 9); // triple-Saros exeligmos rhythm (54..=63 yrs)
        cycle += 1;
    }
    if eclipses.is_empty() {
        eclipses.push(EclipseRecord {
            year: total_years / 2,
            cycle_index: 1,
            magnitude_pct: 92,
            omen: omens[0],
        });
    }

    CivilizationHistory {
        total_years,
        founding_bce,
        strata,
        eclipses,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phonology::generate_evolution;

    #[test]
    fn simulates_six_contiguous_strata_for_min_default_and_max_years() {
        for years in [200u32, 800, 5000] {
            let mut rng = Rng::new(42);
            let evo = generate_evolution(&mut rng);
            let hist = simulate_history(&mut rng, years, &evo);
            assert_eq!(hist.strata.len(), STRATUM_COUNT);
            assert_eq!(hist.strata[0].start_year, 0);
            assert_eq!(hist.strata[STRATUM_COUNT - 1].end_year, years);
            for pair in hist.strata.windows(2) {
                assert_eq!(pair[0].end_year, pair[1].start_year);
                assert!(pair[0].depth_start_cm >= pair[1].depth_start_cm);
            }
            assert!(!hist.eclipses.is_empty());
            for pair in hist.eclipses.windows(2) {
                assert!(pair[0].year < pair[1].year);
            }
        }
    }

    #[test]
    fn strata_cover_all_epochs_and_name_rulers() {
        let mut rng = Rng::new(31415);
        let evo = generate_evolution(&mut rng);
        let hist = simulate_history(&mut rng, 900, &evo);
        assert!(hist.strata.iter().any(|s| s.epoch == Epoch::Early));
        assert!(hist.strata.iter().any(|s| s.epoch == Epoch::Middle));
        assert!(hist.strata.iter().any(|s| s.epoch == Epoch::Late));
        assert!(hist.strata.iter().all(|s| !s.ruler.name.is_empty()));
    }
}
