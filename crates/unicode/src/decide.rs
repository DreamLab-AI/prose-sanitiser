//! Per-character classification shared by Layer A inspect and clean.
//!
//! This is the context-free half of Layer A: one codepoint, its immediately
//! preceding kept neighbour, and a verdict. Everything that needs wider context
//! — which word a character sits in, whether a bidi structure balances, what a
//! variation-selector chain decodes to — lives in [`crate::confusables`],
//! [`crate::bidi`] and [`crate::stego`], and reaches a caller through
//! [`crate::check::check_text`].
//!
//! The `treat_confusables` argument no longer consults a hand-written lookalike
//! table. It asks [`crate::confusables::prototype`] instead, which is UTS #39
//! `confusables.txt` data plus one documented fullwidth override, so it covers
//! several hundred codepoints where the old table covered seventy-one.

use unicode_general_category::{get_general_category, GeneralCategory};

use super::tables::{
    self, BIDI_CPS, EMOJI_GLUE_CODEPOINTS, HANGUL_FILLERS, KHMER_VOWELS, MONGOLIAN_FVS,
    ORTHOGRAPHIC_CF, SCRIPT_JOINERS, SPACE_HOMOGLYPHS, STRIP_CODEPOINTS, ZW_FAMILY,
};
use crate::confusables;
use prose_sanitiser_core::Unit;

/// Variation selectors beyond FE0x (VS17–VS256 in Supplementary Special-purpose).
const VS_SUPPLEMENT: std::ops::Range<u32> = 0xE0100..0xE01F0;
/// Tag characters used in flag sequences (U+E0020–U+E007F).
const TAG_RANGE: std::ops::Range<u32> = 0xE0020..0xE0080;

/// What to do with one input character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Pass the character through untouched.
    Keep,
    /// Remove the character entirely.
    Strip,
    /// Substitute a different character for it.
    Replace,
}

/// The outcome of classifying one character.
#[derive(Debug, Clone, Copy)]
pub struct Decision {
    /// What to do with the character.
    pub action: Action,
    /// The surviving character for keep/replace; `None` for strip.
    pub output: Option<Unit>,
    /// The inspect classification, or `None` when the character is unremarkable.
    pub kind: Option<&'static str>,
}

/// `U+00AD` SOFT HYPHEN: a legitimate hyphenation hint and a known carrier.
///
/// It is invisible unless a line break falls on it, which is exactly what makes
/// it useful to a typesetter and to an attacker. Because a strip is a judgement
/// about the author's intent rather than a mechanical fact, it is preserved by
/// default and only removed when a caller asks.
pub const SOFT_HYPHEN: char = '\u{00AD}';

/// Whether this unit is a soft hyphen.
pub fn is_soft_hyphen(unit: Unit) -> bool {
    unit.as_char() == Some(SOFT_HYPHEN)
}

/// Whether this unit is a byte-order mark in the one position where `U+FEFF`
/// means "byte-order mark" rather than "stray zero-width no-break space".
///
/// Unicode gives `U+FEFF` two jobs. At offset 0 it is a BOM and is part of the
/// document's framing; anywhere else it is a zero-width no-break space and a
/// known steganographic carrier. Only the second is contraband, so the offset
/// is load-bearing information and callers must pass it.
pub fn is_bom_at_start(offset: usize, unit: Unit) -> bool {
    offset == 0 && unit.as_char() == Some('\u{FEFF}')
}

/// BMP and supplementary private-use planes (Co: no portable meaning).
pub fn is_private_use(codepoint: u32) -> bool {
    (0xE000..=0xF8FF).contains(&codepoint)
        || (0xF0000..=0xFFFFD).contains(&codepoint)
        || (0x100000..=0x10FFFD).contains(&codepoint)
}

fn is_strip_cp(codepoint: u32) -> bool {
    tables::contains(STRIP_CODEPOINTS, codepoint)
        || VS_SUPPLEMENT.contains(&codepoint)
        || (0xE0001..=0xE007F).contains(&codepoint)
        || is_private_use(codepoint)
        || tables::is_reserved_ignorable(codepoint)
        || tables::is_noncharacter(codepoint)
}

/// Finer-grained inspect kind for strip-class codepoints.
fn strip_kind(codepoint: u32) -> &'static str {
    if (0xE0001..=0xE007F).contains(&codepoint) {
        return "tag_chars";
    }
    // Checked ahead of the private-use test: the plane-final noncharacters
    // U+xFFFE/U+xFFFF sit just past the private-use planes, not inside them.
    if tables::is_noncharacter(codepoint) {
        return "noncharacter";
    }
    if tables::is_reserved_ignorable(codepoint) {
        return "reserved_ignorable";
    }
    if VS_SUPPLEMENT.contains(&codepoint)
        || (0xFE00..=0xFE0F).contains(&codepoint)
        || (0x180B..=0x180D).contains(&codepoint)
        || codepoint == 0x180F
    {
        return "variation_selector";
    }
    if tables::contains(BIDI_CPS, codepoint) {
        return "bidi";
    }
    if tables::contains(ZW_FAMILY, codepoint) {
        return "zwj_family";
    }
    if is_private_use(codepoint) {
        return "private_use";
    }
    "strip"
}

fn is_emoji_glue(codepoint: u32) -> bool {
    tables::contains(EMOJI_GLUE_CODEPOINTS, codepoint)
}

/// Characters that can start or continue an emoji sequence.
fn is_emoji_base(codepoint: u32) -> bool {
    (0x1F000..=0x1FAFF).contains(&codepoint)
        || (0x2600..=0x27BF).contains(&codepoint) // misc symbols / dingbats / arrows
        || (0x2B00..=0x2BFF).contains(&codepoint) // misc symbols and arrows
        || matches!(
            codepoint,
            0x00A9 | 0x00AE | 0x2122 | 0x3030 | 0x303D | 0x3297 | 0x3299
        )
        || matches!(codepoint, 0x0023 | 0x002A)
        || (0x0030..=0x0039).contains(&codepoint) // keycap bases
}

fn category(character: char) -> GeneralCategory {
    get_general_category(character)
}

/// The two-letter General_Category abbreviation, as `unicodedata.category`
/// returns it.
pub fn category_code(character: char) -> &'static str {
    match category(character) {
        GeneralCategory::UppercaseLetter => "Lu",
        GeneralCategory::LowercaseLetter => "Ll",
        GeneralCategory::TitlecaseLetter => "Lt",
        GeneralCategory::ModifierLetter => "Lm",
        GeneralCategory::OtherLetter => "Lo",
        GeneralCategory::NonspacingMark => "Mn",
        GeneralCategory::SpacingMark => "Mc",
        GeneralCategory::EnclosingMark => "Me",
        GeneralCategory::DecimalNumber => "Nd",
        GeneralCategory::LetterNumber => "Nl",
        GeneralCategory::OtherNumber => "No",
        GeneralCategory::ConnectorPunctuation => "Pc",
        GeneralCategory::DashPunctuation => "Pd",
        GeneralCategory::OpenPunctuation => "Ps",
        GeneralCategory::ClosePunctuation => "Pe",
        GeneralCategory::InitialPunctuation => "Pi",
        GeneralCategory::FinalPunctuation => "Pf",
        GeneralCategory::OtherPunctuation => "Po",
        GeneralCategory::MathSymbol => "Sm",
        GeneralCategory::CurrencySymbol => "Sc",
        GeneralCategory::ModifierSymbol => "Sk",
        GeneralCategory::OtherSymbol => "So",
        GeneralCategory::SpaceSeparator => "Zs",
        GeneralCategory::LineSeparator => "Zl",
        GeneralCategory::ParagraphSeparator => "Zp",
        GeneralCategory::Control => "Cc",
        GeneralCategory::Format => "Cf",
        GeneralCategory::Surrogate => "Cs",
        GeneralCategory::PrivateUse => "Co",
        GeneralCategory::Unassigned => "Cn",
        // The crate marks the enum non-exhaustive; every category above is
        // assigned, so anything new can only be an unassigned codepoint.
        _ => "Cn",
    }
}

/// A letter or mark in a script where ZWJ/ZWNJ is orthographic.
///
/// Joiners are meaningful in Arabic, Indic, Mongolian, CJK and most other
/// complex scripts. They are *not* meaningful in Latin: a ZWJ next to é, ñ
/// or ü is suspicious, not orthographic, so Latin letters (both basic ASCII
/// and Extended A/B/Additional) are excluded. Greek and Cyrillic are excluded
/// for the same reason — they use no joiners. So are the Inherited blocks
/// that ride on Latin text — spacing modifier letters and combining
/// diacritics, which carry the decomposed forms of é, ñ and ü.
fn is_joining_letter(unit: Unit) -> bool {
    match unit.as_char() {
        Some(ch) => {
            let cp = ch as u32;
            // Exclude ASCII, Latin-1 Supplement, Latin Extended A/B, IPA,
            // Latin Extended Additional, and Greek/Cyrillic.
            if cp <= 0x02AF || (0x1E00..=0x1EFF).contains(&cp) {
                return false;
            }
            if (0x0370..=0x03FF).contains(&cp) || (0x0400..=0x04FF).contains(&cp) {
                return false;
            }
            // Exclude the Inherited blocks that ride on Latin text: spacing
            // modifier letters (U+02B0..=U+02FF) and combining diacritics
            // (U+0300..=U+036F, U+1AB0..=U+1AFF, U+1DC0..=U+1DFF). Without
            // this, only the precomposed forms of é, ñ and ü are excluded and
            // a decomposed one legitimises a neighbouring joiner. None of
            // these blocks serves a script that uses joiners orthographically.
            if matches!(cp, 0x02B0..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF) {
                return false;
            }
            matches!(
                category(ch),
                GeneralCategory::UppercaseLetter
                    | GeneralCategory::LowercaseLetter
                    | GeneralCategory::TitlecaseLetter
                    | GeneralCategory::ModifierLetter
                    | GeneralCategory::OtherLetter
                    | GeneralCategory::NonspacingMark
                    | GeneralCategory::SpacingMark
                    | GeneralCategory::EnclosingMark
            )
        }
        None => false,
    }
}

fn is_letter_in_range(unit: Unit, range: std::ops::RangeInclusive<u32>) -> bool {
    match unit.as_char() {
        Some(character) => {
            range.contains(&(character as u32))
                && matches!(
                    category(character),
                    GeneralCategory::UppercaseLetter
                        | GeneralCategory::LowercaseLetter
                        | GeneralCategory::TitlecaseLetter
                        | GeneralCategory::ModifierLetter
                        | GeneralCategory::OtherLetter
                )
        }
        None => false,
    }
}

fn is_hangul_jamo(unit: Unit) -> bool {
    match unit.as_char() {
        Some(character) => {
            let codepoint = character as u32;
            (0x1100..=0x11FF).contains(&codepoint)
                || (0xA960..=0xA97C).contains(&codepoint) // Hangul Jamo Extended-A
                || (0xD7B0..=0xD7C6).contains(&codepoint) // Hangul Jamo Extended-B
        }
        None => false,
    }
}

fn previous_is_emoji_base(previous: Option<Unit>) -> bool {
    previous
        .and_then(Unit::as_char)
        .map(|character| is_emoji_base(character as u32))
        .unwrap_or(false)
}

/// Load-bearing invisible char: emoji glue, script joiner, flag tag char, or
/// same-script filler/selector (Mongolian FVS, Khmer vowel, Hangul filler).
pub fn is_glue(codepoint: u32) -> bool {
    is_emoji_glue(codepoint)
        || tables::contains(SCRIPT_JOINERS, codepoint)
        || TAG_RANGE.contains(&codepoint)
        || tables::contains(MONGOLIAN_FVS, codepoint)
        || tables::contains(KHMER_VOWELS, codepoint)
        || tables::contains(HANGUL_FILLERS, codepoint)
        || tables::is_blank_filler(codepoint)
        || tables::is_layout_control(codepoint)
}

/// Classify one input unit for both inspect and clean.
pub fn decide(
    unit: Unit,
    previous_kept: Option<Unit>,
    normalize_spaces: bool,
    treat_confusables: bool,
    strip_emoji_glue: bool,
) -> Decision {
    let keep = Decision {
        action: Action::Keep,
        output: Some(unit),
        kind: None,
    };
    // An undecodable byte is a lone surrogate to Python: category Cs, in no
    // table, so it is always kept untouched.
    let Some(character) = unit.as_char() else {
        return keep;
    };
    let codepoint = character as u32;

    let previous_codepoint = previous_kept
        .and_then(Unit::as_char)
        .map(|character| character as u32);

    if is_emoji_glue(codepoint) && !strip_emoji_glue && previous_is_emoji_base(previous_kept) {
        return keep;
    }
    if !strip_emoji_glue {
        if tables::contains(SCRIPT_JOINERS, codepoint)
            && previous_kept.map(is_joining_letter).unwrap_or(false)
        {
            return keep;
        }
        if TAG_RANGE.contains(&codepoint) && previous_is_emoji_base(previous_kept) {
            return keep;
        }
        if tables::contains(MONGOLIAN_FVS, codepoint)
            && previous_kept
                .map(|p| is_letter_in_range(p, 0x1800..=0x18AF))
                .unwrap_or(false)
        {
            return keep;
        }
        if tables::contains(KHMER_VOWELS, codepoint)
            && previous_kept
                .map(|p| is_letter_in_range(p, 0x1780..=0x17FF))
                .unwrap_or(false)
        {
            return keep;
        }
        if tables::contains(HANGUL_FILLERS, codepoint)
            && previous_kept.map(is_hangul_jamo).unwrap_or(false)
        {
            return keep;
        }
        // An ideographic variation sequence keeps its selector: the pair is
        // registered as a unit, and stripping the selector silently changes
        // the glyph the ideograph renders with. Two or more selectors after
        // the same base are a smuggled payload, and the payload pass strips
        // that run regardless of this keep. The pair is not checked against
        // the registered sequences, so inspection reports what is kept here.
        if is_ideographic_selector(unit, previous_kept) {
            return keep;
        }
        // U+3164 and U+FFA0 are kept only after a jamo of their own
        // presentation form, so partial-syllable text is not corrupted.
        if tables::is_blank_filler_in_context(codepoint, previous_codepoint) {
            return keep;
        }
        // Quadrat, shorthand and musical controls visibly govern their own
        // script; stripping one next to that script would change the rendering.
        if tables::is_layout_control_in_context(codepoint, previous_codepoint) {
            return keep;
        }
        if tables::contains(ORTHOGRAPHIC_CF, codepoint) {
            return keep;
        }
    }
    if is_strip_cp(codepoint) {
        return Decision {
            action: Action::Strip,
            output: None,
            kind: Some(strip_kind(codepoint)),
        };
    }
    if normalize_spaces {
        if let Some(replacement) = tables::lookup(SPACE_HOMOGLYPHS, codepoint) {
            return Decision {
                action: Action::Replace,
                output: Some(Unit::Char(replacement)),
                kind: Some("space"),
            };
        }
    }
    if treat_confusables {
        if let Some(replacement) = confusables::prototype(character) {
            return Decision {
                action: Action::Replace,
                output: Some(Unit::Char(replacement)),
                kind: Some("confusable"),
            };
        }
    }
    if category(character) == GeneralCategory::Format
        && tables::lookup(SPACE_HOMOGLYPHS, codepoint).is_none()
    {
        return Decision {
            action: Action::Strip,
            output: None,
            kind: Some("other_cf"),
        };
    }
    keep
}

/// Whether `unit` is a supplementary variation selector directly after a CJK
/// ideograph: the shape of an ideographic variation sequence, and equally of a
/// payload spread one selector per ideograph. Cleaning keeps it; inspection
/// reports it as `ideographic_selector`.
pub fn is_ideographic_selector(unit: Unit, previous_kept: Option<Unit>) -> bool {
    unit.as_char()
        .is_some_and(|c| VS_SUPPLEMENT.contains(&(c as u32)))
        && previous_kept.is_some_and(is_cjk_ideographic)
}

/// Whether `unit` is a CJK ideograph in the unified, compatibility or
/// supplementary-plane ideograph blocks, any of which can head an ideographic
/// variation sequence.
fn is_cjk_ideographic(unit: Unit) -> bool {
    let Some(character) = unit.as_char() else {
        return false;
    };
    let codepoint = character as u32;
    (0x3400..=0x9FFF).contains(&codepoint)
        || (0xF900..=0xFAFF).contains(&codepoint)
        || (0x20000..=0x3FFFD).contains(&codepoint)
}

/// `U+XXXX NAME (Cc)` — the Python `_char_label`.
pub fn char_label(unit: Unit) -> String {
    match unit.as_char() {
        Some(character) => {
            let name = unicode_names2::name(character)
                .map(|name| name.to_string())
                .unwrap_or_else(|| "UNKNOWN".to_string());
            format!(
                "U+{:04X} {} ({})",
                character as u32,
                name,
                category_code(character)
            )
        }
        // Python sees an undecodable byte as U+DCxx, an unnamed surrogate.
        None => match unit {
            Unit::Raw(byte) => format!("U+{:04X} UNKNOWN (Cs)", 0xDC00u32 + byte as u32),
            Unit::Char(_) => unreachable!("as_char returned None for a Char unit"),
        },
    }
}

/// Layer A hits are edit-based carriers; space homoglyphs are weaker context.
pub fn hit_confidence(kind: &str) -> &'static str {
    if matches!(kind, "space" | "soft_hyphen" | "ideographic_selector") {
        "informational"
    } else {
        "probable"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decide_char(character: char, previous: Option<char>) -> Decision {
        decide(
            Unit::Char(character),
            previous.map(Unit::Char),
            true,
            false,
            false,
        )
    }

    #[test]
    fn strips_free_floating_invisibles_with_a_precise_kind() {
        let zwsp = decide_char('\u{200B}', None);
        assert_eq!(zwsp.action, Action::Strip);
        assert_eq!(zwsp.kind, Some("zwj_family"));

        assert_eq!(decide_char('\u{202E}', None).kind, Some("bidi"));
        assert_eq!(
            decide_char('\u{E0101}', None).kind,
            Some("variation_selector")
        );
        assert_eq!(decide_char('\u{E0041}', None).kind, Some("tag_chars"));
        assert_eq!(decide_char('\u{E000}', None).kind, Some("private_use"));
        assert_eq!(decide_char('\u{00AD}', None).kind, Some("strip"));
    }

    #[test]
    fn keeps_emoji_glue_after_an_emoji_base() {
        // ZWJ after an emoji base is load-bearing.
        assert_eq!(
            decide_char('\u{200D}', Some('\u{2764}')).action,
            Action::Keep
        );
        // The same ZWJ free-floating after a letter is contraband.
        assert_eq!(decide_char('\u{200D}', Some('a')).action, Action::Strip);
    }

    #[test]
    fn keeps_script_joiners_inside_complex_scripts() {
        // ZWNJ after a Persian letter is orthographic.
        assert_eq!(
            decide_char('\u{200C}', Some('\u{0645}')).action,
            Action::Keep
        );
        assert_eq!(decide_char('\u{200C}', Some('a')).action, Action::Strip);
    }

    // Regression pin: the joining-letter predicate excludes the
    // U+02B0..U+036F block, so a joiner whose previously kept unit is a
    // decomposed-Latin combining mark is contraband rather than orthography.
    // This pins the exclusion merged in prose-sanitiser #9.
    #[test]
    fn strips_joiners_after_decomposed_latin_diacritics() {
        assert_eq!(
            decide_char('\u{200C}', Some('\u{0301}')).action,
            Action::Strip
        );
        assert_eq!(
            decide_char('\u{200D}', Some('\u{0301}')).action,
            Action::Strip
        );
        assert_eq!(
            decide_char('\u{200C}', Some('\u{036F}')).action,
            Action::Strip
        );
    }

    #[test]
    fn keeps_same_script_fillers_only_after_their_own_script() {
        // Mongolian FVS after a Mongolian letter, Khmer vowel after Khmer,
        // Hangul filler after a jamo.
        assert_eq!(
            decide_char('\u{180B}', Some('\u{1820}')).action,
            Action::Keep
        );
        assert_eq!(decide_char('\u{180B}', Some('a')).action, Action::Strip);
        assert_eq!(
            decide_char('\u{17B4}', Some('\u{1780}')).action,
            Action::Keep
        );
        assert_eq!(
            decide_char('\u{1160}', Some('\u{1100}')).action,
            Action::Keep
        );
    }

    #[test]
    fn keeps_an_ideographic_variation_selector_after_an_ideograph() {
        assert_eq!(
            decide_char('\u{E0100}', Some('\u{845B}')).action,
            Action::Keep
        );
        // Extension B and later live in the supplementary planes.
        assert_eq!(
            decide_char('\u{E0100}', Some('\u{20B9F}')).action,
            Action::Keep
        );
        assert_eq!(decide_char('\u{E0100}', Some('a')).action, Action::Strip);
        // Paranoid mode still strips the selector: it is load-bearing for
        // the glyph, which is exactly what paranoid mode distrusts.
        let decision = decide(
            Unit::Char('\u{E0100}'),
            Some(Unit::Char('\u{845B}')),
            true,
            false,
            true,
        );
        assert_eq!(decision.action, Action::Strip);
    }

    #[test]
    fn orthographic_arabic_cf_marks_survive_anywhere() {
        assert_eq!(decide_char('\u{0600}', None).action, Action::Keep);
    }

    #[test]
    fn paranoid_mode_strips_every_load_bearing_invisible() {
        let decision = decide(
            Unit::Char('\u{200D}'),
            Some(Unit::Char('\u{2764}')),
            true,
            false,
            true,
        );
        assert_eq!(decision.action, Action::Strip);
    }

    #[test]
    fn normalises_spaces_and_optionally_confusables() {
        let space = decide_char('\u{00A0}', None);
        assert_eq!(space.action, Action::Replace);
        assert_eq!(space.output, Some(Unit::Char(' ')));
        assert_eq!(space.kind, Some("space"));

        // Cyrillic 'а' is only rewritten in aggressive mode.
        assert_eq!(decide_char('\u{0430}', None).action, Action::Keep);
        let confusable = decide(Unit::Char('\u{0430}'), None, true, true, false);
        assert_eq!(confusable.output, Some(Unit::Char('a')));
        assert_eq!(confusable.kind, Some("confusable"));
    }

    #[test]
    fn strips_reserved_default_ignorable_codepoints() {
        // Category Cn, Other_Default_Ignorable_Code_Point=Yes: invisible to a
        // conformant renderer and invisible to a Cf catch-all.
        for cp in [
            0x2065u32, 0xFFF0, 0xFFF4, 0xFFF8, 0xE0000, 0xE0080, 0xE00FF, 0xE01F0, 0xE0FFF,
        ] {
            let character = char::from_u32(cp).expect("assigned scalar value");
            let decision = decide_char(character, Some('a'));
            assert_eq!(
                decision.action,
                Action::Strip,
                "U+{cp:04X} must be stripped"
            );
            assert_eq!(decision.kind, Some("reserved_ignorable"), "U+{cp:04X}");
        }
    }

    #[test]
    fn reserved_ignorable_ranges_stop_at_their_neighbours() {
        // U+2064 INVISIBLE PLUS and U+2066 LRI are their own kinds already.
        assert_eq!(decide_char('\u{2064}', None).kind, Some("strip"));
        assert_eq!(decide_char('\u{2066}', None).kind, Some("bidi"));
        // U+FFF9 is an interlinear annotation anchor, not reserved.
        assert_eq!(decide_char('\u{FFF9}', None).kind, Some("strip"));
        // U+E0001 is a tag character and U+E0100 a supplementary selector.
        assert_eq!(decide_char('\u{E0001}', None).kind, Some("tag_chars"));
        assert_eq!(
            decide_char('\u{E0100}', None).kind,
            Some("variation_selector")
        );
    }

    #[test]
    fn strips_all_sixty_six_noncharacters() {
        let mut seen = 0;
        for cp in 0xFDD0u32..=0xFDEF {
            let character = char::from_u32(cp).expect("noncharacters are scalar values");
            let decision = decide_char(character, Some('a'));
            assert_eq!(decision.action, Action::Strip, "U+{cp:04X}");
            assert_eq!(decision.kind, Some("noncharacter"), "U+{cp:04X}");
            seen += 1;
        }
        // U+xFFFE and U+xFFFF at the end of each of the 17 planes.
        for plane in 0u32..=0x10 {
            for low in [0xFFFEu32, 0xFFFF] {
                let cp = plane << 16 | low;
                let character = char::from_u32(cp).expect("noncharacters are scalar values");
                let decision = decide_char(character, Some('a'));
                assert_eq!(decision.action, Action::Strip, "U+{cp:04X}");
                assert_eq!(decision.kind, Some("noncharacter"), "U+{cp:04X}");
                seen += 1;
            }
        }
        assert_eq!(seen, 32 + 34, "the noncharacter count is fixed at 66");
    }

    #[test]
    fn noncharacter_neighbours_are_untouched() {
        // U+FDCF and U+FDF0 bracket the FDD0..FDEF block and are assigned.
        assert_eq!(decide_char('\u{FDCF}', None).action, Action::Keep);
        assert_eq!(decide_char('\u{FDF0}', None).action, Action::Keep);
        // A plane-final noncharacter must not be reported as private use.
        assert_eq!(decide_char('\u{FFFFE}', None).kind, Some("noncharacter"));
        assert_eq!(decide_char('\u{FFFFD}', None).kind, Some("private_use"));
    }

    #[test]
    fn strips_blank_rendering_carriers_out_of_context() {
        // Mn/Lo categories, so the Cf catch-all never saw these three.
        assert_eq!(
            decide_char('\u{180F}', Some('a')).kind,
            Some("variation_selector")
        );
        assert_eq!(decide_char('\u{3164}', Some('a')).kind, Some("strip"));
        assert_eq!(decide_char('\u{FFA0}', Some('a')).kind, Some("strip"));
    }

    #[test]
    fn keeps_blank_carriers_next_to_their_own_script() {
        // FVS4 after a Mongolian letter, exactly like FVS1-3.
        assert_eq!(
            decide_char('\u{180F}', Some('\u{1820}')).action,
            Action::Keep
        );
        // U+3164 after a compatibility jamo; U+FFA0 after a halfwidth jamo.
        assert_eq!(
            decide_char('\u{3164}', Some('\u{3131}')).action,
            Action::Keep
        );
        assert_eq!(
            decide_char('\u{FFA0}', Some('\u{FFA1}')).action,
            Action::Keep
        );
    }

    #[test]
    fn blank_carriers_need_their_own_presentation_form() {
        // A conjoining jamo is the wrong form for the compatibility filler, and
        // a compatibility jamo is the wrong form for the halfwidth filler.
        assert_eq!(
            decide_char('\u{3164}', Some('\u{1100}')).action,
            Action::Strip
        );
        assert_eq!(
            decide_char('\u{FFA0}', Some('\u{3131}')).action,
            Action::Strip
        );
    }

    #[test]
    fn keeps_layout_controls_next_to_their_own_script() {
        // Egyptian quadrat control after a hieroglyph, Duployan overlap control
        // after a Duployan letter, musical beam after a musical symbol.
        assert_eq!(
            decide_char('\u{13430}', Some('\u{13000}')).action,
            Action::Keep
        );
        assert_eq!(
            decide_char('\u{1BCA0}', Some('\u{1BC00}')).action,
            Action::Keep
        );
        assert_eq!(
            decide_char('\u{1D173}', Some('\u{1D100}')).action,
            Action::Keep
        );
    }

    #[test]
    fn strips_layout_controls_floating_between_unrelated_text() {
        for (control, kind) in [
            ('\u{13430}', "other_cf"),
            ('\u{1BCA0}', "other_cf"),
            ('\u{1D173}', "other_cf"),
        ] {
            let decision = decide_char(control, Some('a'));
            assert_eq!(decision.action, Action::Strip);
            assert_eq!(decision.kind, Some(kind));
        }
    }

    #[test]
    fn paranoid_mode_strips_layout_controls_even_in_context() {
        let stripped = decide(
            Unit::Char('\u{13430}'),
            Some(Unit::Char('\u{13000}')),
            true,
            false,
            true,
        );
        assert_eq!(stripped.action, Action::Strip);
    }

    #[test]
    fn unlisted_format_characters_fall_through_to_other_cf() {
        // U+1D173 (MUSICAL SYMBOL BEGIN BEAM) is Cf but in none of the tables,
        // so opening the text with it — governing nothing — is still contraband.
        assert_eq!(decide_char('\u{1D173}', None).kind, Some("other_cf"));
        // U+2065 is unassigned (Cn) rather than Cf, so the catch-all above never
        // sees it. It used to be kept for exactly that reason; it is now caught
        // by the reserved-ignorable rule instead.
        assert_eq!(decide_char('\u{2065}', None).action, Action::Strip);
        assert_eq!(
            decide_char('\u{2065}', None).kind,
            Some("reserved_ignorable")
        );
    }

    #[test]
    fn undecodable_bytes_are_always_kept() {
        let decision = decide(Unit::Raw(0xFF), None, true, true, true);
        assert_eq!(decision.action, Action::Keep);
        assert_eq!(decision.output, Some(Unit::Raw(0xFF)));
    }

    #[test]
    fn char_label_matches_the_python_format() {
        assert_eq!(
            char_label(Unit::Char('\u{200B}')),
            "U+200B ZERO WIDTH SPACE (Cf)"
        );
        assert_eq!(
            char_label(Unit::Char('a')),
            "U+0061 LATIN SMALL LETTER A (Ll)"
        );
    }

    #[test]
    fn confidence_downgrades_only_space_homoglyphs() {
        assert_eq!(hit_confidence("space"), "informational");
        assert_eq!(hit_confidence("bidi"), "probable");
    }
}
