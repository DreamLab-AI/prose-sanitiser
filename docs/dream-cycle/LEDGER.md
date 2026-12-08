# Dream-cycle ledger

One row per night the dream engine runs on this repository (nominated 2026-10-24).

| date | slot | verdict | finding |
|---|---|---|---|
| 2026-10-25 | unicode-surgery | check_text was silent on stray Mongolian FVS: skip outran stego's alphabets | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/1 | yes | ACCEPT |  | 8b60b3495096 |  |  |  |
| 2026-10-26 | slop-rules | changelog over-claimed 3 added markers (navigate/tackle/myriad); note corrected | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/2 | yes | ACCEPT |  | 21bd8800c798 |  |  |  |
| 2026-10-28 | media-provenance | no crates/media source shown; media-provenance deep had no code to audit | NONE | NONE | yes | INCONCLUSIVE |  | d31b94e66abe |  |  |  |
| 2026-10-29 | cli-and-server | lexical_divergence read wholly different one-word texts as identical; now 1.0 | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/3 | yes | ACCEPT |  | e4399f4d5325 |  |  |  |
| 2026-10-30 | unicode-surgery | VETOED: tag_chars skip arm now gates on stego::is_tag_char; U+E0002..E001F… | NONE | VETOED | yes | REJECT |  | b39364e576bc |  |  |  |
| 2026-10-31 | slop-rules | VETOED: honest* out of tier1; in-other-words/put-simply fire one rule… | NONE | NONE | yes | BLOCKED-ENV |  | b5d9fdb337c4 |  |  |  |
| 2026-11-01 | slop-rules | 2026.11.01: honest* out of tier1; in-other-words/put-simply fire one rule | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/6 | yes | ACCEPT |  | 90d911623d06 |  |  |  |
| 2026-11-02 | uk-english | Gazetteer::spans panicked on caller names with a multi-byte first char; fixed | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/7 | yes | ACCEPT |  | 5c2d014eec19 |  |  |  |
| 2026-11-03 | media-provenance | InflateBudget never charged corrupt-stream inflate work; error path now pays | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/8 | yes | ACCEPT |  | b95c03e2cc5d |  |  |  |
| 2026-11-04 | cli-and-server | VETOED: audit: unreadable files get kind "error", no longer counted as scanned… | NONE | VETOED | yes | REJECT |  | e063e1cb5e79 |  |  |  |
| 2026-11-05 | unicode-surgery | is_joining_letter kept joiners after NFD Latin (U+02B0..036F etc); now excluded | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/9 | yes | ACCEPT |  | 69ded3fb83a4 |  |  |  |
| 2026-11-06 | slop-rules | negative-parallelism/tricolon densities fired below the 250-word minimum; gated | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/11 | yes | ACCEPT |  | e75290ea7740 |  |  |  |
| 2026-11-07 | uk-english | bare sense pair after a copula (is/was/be) was scored as a verb; now a noun | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/12 | yes | ACCEPT |  | 16fd64aaede7 |  |  |  |
| 2026-11-08 | media-provenance | inspect_webp missed C2PA markers outside C2PA/XMP/EXIF chunks; byte-scan added | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/13 | yes | ACCEPT |  | 64a360f89d9c |  |  |  |
| 2026-11-09 | cli-and-server | Environment fault, hypothesis untested: connected node annexe unhealthy: SSH com | NONE | NONE | blocked | BLOCKED-ENV |  | BLOCKED |  |  |  |
| 2026-11-10 | unicode-surgery | decomposed-Latin joiners (e+U+0301 then ZWNJ/ZWJ) pinned as must-strip in tests | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/14 | yes | ACCEPT |  | 6cab7c184466 |  |  |  |
| 2026-11-11 | slop-rules | 'to put it simply/another way' fired two rules; claudish-structure arm narrowed | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/15 | yes | ACCEPT |  | 8d1c16b4110a |  |  |  |
| 2026-11-12 | uk-english | have/has/had before a bare sense pair now reads as noun (copula branch) | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/16 | yes | ACCEPT |  | a838e311103c |  |  |  |
| 2026-11-13 | media-provenance | VETOED: lossless suite's verbatim-carry test skipped WebP; VP8L payload pin… | NONE | VETOED | yes | REJECT |  | 9c81a1982fd4 |  |  |  |
| 2026-11-14 | cli-and-server | audit-website classifier missed WebP (type, suffix, magic); image routing added | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/17 | yes | ACCEPT |  | 076cc6d89a0e |  |  |  |
| 2026-11-15 | unicode-surgery | Arabic Ext-B (0870-089F) missing from is_rtl_char; RTL prose isolates stripped | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/19 | yes | ACCEPT |  | 0ef81d459a40 |  |  |  |
| 2026-11-16 | slop-rules | ruleset 2026.11.11 backfills the 2026-11-11 claudish-structure dedup (#15) | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/20 | yes | ACCEPT |  | 9516b43d40c3 |  |  |  |
| 2026-11-17 | uk-english | VETOED: adverb between copula and bare sense pair forced verb reading; copula… | NONE | NONE | yes | BLOCKED-ENV |  | c0afcc0bf09f |  |  |  |
| 2026-11-18 | media-provenance | VETOED: WebP strip now drops non-image chunks that carry C2PA markers (was… | NONE | VETOED | yes | REJECT |  | 21f1b6ddfcdd |  |  |  |
| 2026-11-19 | cli-and-server | audit text report now names unreadable files on an [error] line per file | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/21 | yes | ACCEPT |  | 523cc8f56e77 |  |  |  |
| 2026-11-20 | unicode-surgery | stego dropped lone CANCEL TAG (U+E007F); now a tag_block payload; flags kept | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/22 | yes | ACCEPT |  | 5374ef8db99a |  |  |  |
| 2026-11-21 | slop-rules | tier1 testament matches only 'testament to'; ADR-003 filed; ruleset 2026.11.21 | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/23 | yes | ACCEPT |  | 92542dad6b79 |  |  |  |
| 2026-11-22 | uk-english | VETOED: do-pseudocleft bare sense pair reads as verb; do-support keeps noun | NONE | VETOED | yes | REJECT |  | 1958eb4b60a7 |  |  |  |
| 2026-11-23 | media-provenance | WebP ICCP kept on marker collision (PNG iCCP rule); full strip still drops it | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/25 | yes | ACCEPT |  | c2eb278699d8 |  |  |  |
| 2026-11-24 | cli-and-server | rewrite responses capped at 64 MiB; into_json read bodies to EOF uncapped | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/26 | yes | ACCEPT |  | ce330b260414 |  |  |  |
| 2026-11-25 | unicode-surgery | clean keeps one E-block VS after a CJK ideograph (IVS); chains stay contraband | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/27 | yes | ACCEPT |  | 7e8f46647bf0 |  |  |  |
| 2026-11-26 | slop-rules | 250-word structural gate test-pinned; sub-250 tell-heavy docs report nothing | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/28 | yes | ACCEPT |  | 4e32f4568c94 |  |  |  |
| 2026-11-27 | uk-english | be-only do-pseudocleft trigger: bare pair after be+do-form reads as verb | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/29 | yes | ACCEPT |  | 35e9e6766acf |  |  |  |
| 2026-11-28 | media-provenance | PNG never-drop list gains APNG acTL/fcTL/fdAT + bKGD/sBIT; collision tests pin | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/30 | yes | ACCEPT |  | 620c944d4ef8 |  |  |  |
| 2026-11-29 | cli-and-server | mistyped /clean options now 400; "true" used to flip keep_non_ai_metadata | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/31 | yes | ACCEPT |  | d88147cb352d |  |  |  |
| 2026-11-30 | unicode-surgery | VETOED: Syriac Supplement (U+0860-086F) added to is_rtl_char; its bidi marks… | NONE | VETOED | yes | REJECT |  | d22aaf43b193 |  |  |  |
| 2026-12-01 | slop-rules | delegated UK findings skip code fences and blockquotes, like the per-line scan | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/32 | yes | ACCEPT |  | 85f640b9d2e3 |  |  |  |
| 2026-12-02 | uk-english | delegated UK findings skip lines carrying the legacy slop-ignore marker | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/33 | yes | ACCEPT |  | 89fbee5dffe2 |  |  |  |
| 2026-12-03 | media-provenance | run_capture's stdin write moved to a thread; timeout now covers stdin feeds | NONE | https://github.com/DreamLab-AI/prose-sanitiser/pull/34 | yes | ACCEPT |  | 5104b521a230 |  |  |  |
| 2026-12-04 | cli-and-server | no acceptance claimed (model verdict INCONCLUSIVE) | NONE | NONE | yes | INCONCLUSIVE |  | 05e11e289d6a |  |  |  |
| 2026-12-05 | unicode-surgery | no acceptance claimed (model verdict INCONCLUSIVE) | NONE | NONE | yes | INCONCLUSIVE |  | ed478cd08c41 |  |  |  |
| 2026-12-06 | slop-rules | no acceptance claimed (model verdict INCONCLUSIVE) | NONE | NONE | yes | INCONCLUSIVE |  | 000bc93c04e4 |  |  |  |
| 2026-12-07 | uk-english | no acceptance claimed (model verdict INCONCLUSIVE) | NONE | NONE | yes | INCONCLUSIVE |  | f2b4b85c613f |  |  |  |
| 2026-12-08 | media-provenance | no acceptance claimed (model verdict INCONCLUSIVE) | NONE | NONE | yes | INCONCLUSIVE |  | 07890e2ba48c |  |  |  |
