//! Pin the 2026-12-21 `tier1-vocab` inflection widening (ADR-003).
//!
//! The `utilize` / `utilise` alternation listed only the bare verb and its
//! `-s` form, so the past and progressive forms — the commonest forms in
//! real prose — went unreported.

use prose_sanitiser_core::{Check, Config};
use prose_sanitiser_slop::{SlopChecker, RULESET_REVIEWED, RULESET_VERSION};

fn has_tier1_vocab(text: &str) -> bool {
    SlopChecker::new()
        .check(text, &Config::new())
        .iter()
        .any(|finding| finding.rule_id == "tier1-vocab")
}

#[test]
fn utilise_past_and_progressive_forms_report() {
    assert!(has_tier1_vocab("She utilised the archive."));
    assert!(has_tier1_vocab("The report was utilized by the team."));
    assert!(has_tier1_vocab("The team is utilising the new tool."));
    assert!(has_tier1_vocab("He is utilizing the archive."));
}

#[test]
fn utilise_bare_and_third_person_forms_still_report() {
    assert!(has_tier1_vocab("We utilise the tool."));
    assert!(has_tier1_vocab("We utilize the tool."));
    assert!(has_tier1_vocab("She utilises the tool."));
    assert!(has_tier1_vocab("She utilizes the tool."));
}

#[test]
fn utilisation_noun_is_not_a_verb_form() {
    assert!(!has_tier1_vocab("The utilization rate rose."));
}

#[test]
fn widening_ships_with_version_bump() {
    assert_eq!(RULESET_VERSION, "2026.12.21");
    assert_eq!(RULESET_REVIEWED, "2026-12-21");
    assert_eq!(
        prose_sanitiser_slop::rules::CHANGELOG[0].version,
        RULESET_VERSION
    );
}
