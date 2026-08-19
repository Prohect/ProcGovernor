//! v2 -> v3 config migrator (DESIGN_V3.md section 6), behind `-migrate`.
//!
//! The translation is STRUCTURAL, not semantic: the v2 source is walked line
//! by line (never via the v2 ConfigResult maps) so rule order survives and
//! comments carry over verbatim. Byte-preserving for non-ASCII process names
//! (UTF-8 in, UTF-8 out), and original name case is kept because the v3
//! parser lowercases at parse time, so matching is unaffected.
//!
//! v2 mini-languages die here per design 2.1: `?N`/`??N` -> `track=N`, the
//! `@` cpuset flag -> `reset_ideal=true`, `@` module separators -> `on=`,
//! and `*a*b` chaining -> repeated prime+=/ideal+= (one pool per segment,
//! so each segment keeps its own cpu subset instead of being merged into a
//! union that round-robin would flatten).

use crate::collections::HashSet;
use crate::config::parse_cpu_spec;
use crate::log;
use crate::priority::{IOPriority, MemoryPriority, ProcessPriority};

/// The emitted file must be self-contained: `@version = 3` is what selects
/// the v3 parser, and the comment block records the one semantic delta a
/// machine translation cannot hide (design 3.3). ASCII only (AGENTS.md).
const HEADER: &str = "\
@version = 3

# ============================================================================
# Migrated from a v2 config by 'ProcGovernor.exe -migrate'. REVIEW BEFORE USE.
#
# Semantic delta (DESIGN_V3.md 3.3): v2 prime floated ALL selected threads
# over the whole cpu set; v3 prime+= defaults to ratio=1, which pins threads
# 1:1 to physical cores. Usually better isolation, but NOT the same
# behavior - review every prime+= pool below.
#
# Hint: hand-maintained numeric aliases can now be written as pcores/ecores
# algebra (e.g. 'pcores - (0,1)'); the built-ins follow the actual machine
# topology, so they survive CPU upgrades and HyperThreading on/off changes.
# ============================================================================
";

pub struct Migration {
    pub output: String,
    pub warnings: Vec<String>,
    pub constants: usize,
    pub aliases: usize,
    pub rules: usize,
    pub groups: usize,
}

/// One translated rule: plain key=value fields plus the repeatable policies.
/// Pools/ideals stay separate so each can land on its own ';'-continuation
/// line, the wrapping style design 2.5 prefers.
#[derive(Default)]
struct TranslatedRule {
    base: Vec<String>,
    policies: Vec<String>,
}

/// v2 cpu specs use ';' list separators; v3 uses ','. Parentheses are NOT
/// added: the v3 parens rule only bites under '+'/'-' algebra, which v2
/// cannot express, so plain comma lists stay plain.
fn translate_cpu_spec(spec: &str) -> String {
    let spec = spec.trim();
    if spec.starts_with('*') || spec.starts_with("0x") || spec.starts_with("0X") {
        return spec.to_string();
    }
    spec.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Guarded variant of translate_cpu_spec for rule fields (job/aff/set/plain
/// prime): v2 resolved an unparseable spec to an empty set (i.e. "no
/// setting"), so dropping it with a warning is faithful - while emitting the
/// garbage text would be a v3 hard error. Alias references pass through; the
/// v3 parser owns alias validation.
fn checked_cpu_spec(spec: &str, key: &str, line_no: usize, warnings: &mut Vec<String>) -> Option<String> {
    let spec = spec.trim();
    if spec.is_empty() || spec == "0" {
        return None;
    }
    if spec.starts_with('*') {
        return Some(spec.to_string());
    }
    if parse_cpu_spec(spec).is_empty() {
        warnings.push(format!(
            "Line {line_no}: unparseable cpu spec '{spec}' in {key} - dropped (v2 treated it as empty)"
        ));
        return None;
    }
    Some(translate_cpu_spec(spec))
}

/// Segment cpu parts in v2 prime/ideal chains are alias references by
/// contract, but alias names can be pure digits ('*567'), so a literal-look
/// check alone cannot disambiguate. Known aliases win (that is what v2
/// resolved); a parseable literal is accepted as a fallback because emitting
/// it beats dropping the segment.
fn segment_cpus(cpu_part: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> Option<String> {
    let cpu_part = cpu_part.trim();
    if cpu_part.is_empty() {
        return None;
    }
    if known_aliases.contains(&cpu_part.to_lowercase()) {
        return Some(format!("*{cpu_part}"));
    }
    if !parse_cpu_spec(cpu_part).is_empty() {
        warnings.push(format!(
            "Line {line_no}: segment cpus '{cpu_part}' is a literal, not a known alias - migrated as a literal (v2 required aliases here)"
        ));
        return Some(translate_cpu_spec(cpu_part));
    }
    warnings.push(format!(
        "Line {line_no}: unknown alias '*{cpu_part}' in chained spec - emitted as-is, fix or drop it"
    ));
    Some(format!("*{cpu_part}"))
}

/// v2 module lists use ';' separators and keep their `!prio` suffixes; both
/// map 1:1 onto a v3 `on=` comma list.
fn translate_modules(mods: &str) -> String {
    mods.split(';')
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Translates the v2 prime field into (track, pools).
///
/// - `?N` prefix -> track=N; `??N` prefix -> track=N and, when nothing
///   follows, no pool at all (v2's "track without prime" mode).
/// - plain spec -> a single `prime+={ cpus=... }` (ratio defaults to 1; the
///   3.3 semantic delta is flagged once in the header).
/// - segmented spec `*567@a.exe!normal;b.dll` -> ONE POOL PER SEGMENT in
///   original order, each with its own cpus and on= (design 6: merging
///   would lose the per-module cpu-subset mapping).
fn translate_prime(spec: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> (Option<u32>, Vec<String>) {
    let mut spec = spec.trim();
    if spec.is_empty() || spec == "0" {
        return (None, Vec::new());
    }

    let mut track = None;
    if let Some(rest) = spec.strip_prefix("??").or_else(|| spec.strip_prefix('?')) {
        let digits: usize = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if let Ok(n) = rest[..digits].parse::<u32>() {
            track = Some(n);
            spec = rest[digits..].trim_start_matches(['x', 'X']).trim();
        }
    }

    let mut pools = Vec::new();
    if spec.is_empty() || spec == "0" {
        return (track, pools);
    }

    if spec.contains('@') {
        for segment in spec.split('*') {
            let segment = segment.trim();
            if segment.is_empty() {
                continue;
            }
            // v2 silently drops chain segments without '@'; keep that but
            // say so, since silence was v2's worst failure mode.
            let Some(at) = segment.find('@') else {
                warnings.push(format!(
                    "Line {line_no}: prime chain segment '{segment}' has no '@modules' part - dropped (v2 ignored it too)"
                ));
                continue;
            };
            let Some(cpus) = segment_cpus(&segment[..at], known_aliases, line_no, warnings) else {
                warnings.push(format!("Line {line_no}: prime segment '{segment}' has no cpus - dropped"));
                continue;
            };
            let on = translate_modules(&segment[at + 1..]);
            if on.is_empty() {
                pools.push(format!("prime+={{ cpus={cpus} }}"));
            } else {
                pools.push(format!("prime+={{ cpus={cpus}; on={on} }}"));
            }
        }
    } else {
        if let Some(cpus) = checked_cpu_spec(spec, "prime", line_no, warnings) {
            pools.push(format!("prime+={{ cpus={cpus} }}"));
        }
    }
    (track, pools)
}

/// Translates the v2 ideal field into one `ideal+=` per `*alias@mods`
/// segment, in original order.
fn translate_ideal(spec: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> Vec<String> {
    let spec = spec.trim();
    if spec.is_empty() || spec == "0" {
        return Vec::new();
    }
    let mut ideals = Vec::new();
    if !spec.starts_with('*') {
        warnings.push(format!(
            "Line {line_no}: ideal spec '{spec}' does not start with '*' - dropped (v2 rejected it too)"
        ));
        return ideals;
    }
    for segment in spec.split('*').skip(1) {
        let segment = segment.trim();
        if segment.is_empty() {
            continue;
        }
        let (cpu_part, mods) = match segment.find('@') {
            Some(at) => (&segment[..at], &segment[at + 1..]),
            None => (segment, ""),
        };
        let Some(cpus) = segment_cpus(cpu_part, known_aliases, line_no, warnings) else {
            warnings.push(format!("Line {line_no}: ideal segment '{segment}' has no cpus - dropped"));
            continue;
        };
        let on = translate_modules(mods);
        if on.is_empty() {
            ideals.push(format!("ideal+={{ cpus={cpus} }}"));
        } else {
            ideals.push(format!("ideal+={{ cpus={cpus}; on={on} }}"));
        }
    }
    ideals
}

/// v2 priority tokens that fail to parse were silently downgraded to 'none'
/// with a warning; emitting them would be a v3 hard error, so they are
/// dropped with a migration warning instead.
fn prio_field(key: &str, value: &str, none: bool, line_no: usize, warnings: &mut Vec<String>) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.eq_ignore_ascii_case("none") {
        return None;
    }
    if none {
        warnings.push(format!(
            "Line {line_no}: unknown {key} priority '{value}' - dropped (v2 treated it as 'none')"
        ));
        return None;
    }
    Some(format!("{key}={value}"))
}

/// Maps the v2 positional fields (design 2.4): priority, job_affinity,
/// affinity, cpuset, prime, io, memory, ideal/grade, grade.
fn translate_fields(fields: &[&str], known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> TranslatedRule {
    let mut tr = TranslatedRule::default();
    let field = |idx: usize| fields.get(idx).map(|s| s.trim()).unwrap_or("");

    let prio = field(0);
    tr.base.extend(prio_field(
        "prio",
        prio,
        ProcessPriority::from_str(prio) == ProcessPriority::None,
        line_no,
        warnings,
    ));

    for (idx, key) in [(1, "job"), (2, "aff")] {
        tr.base
            .extend(checked_cpu_spec(field(idx), key, line_no, warnings).map(|spec| format!("{key}={spec}")));
    }

    let cpuset = field(3);
    let (cpuset_spec, reset) = match cpuset.strip_prefix('@') {
        Some(rest) => (rest, true),
        None => (cpuset, false),
    };
    tr.base
        .extend(checked_cpu_spec(cpuset_spec, "set", line_no, warnings).map(|spec| format!("set={spec}")));
    let cpuset_present = !matches!(cpuset_spec.trim(), "" | "0");
    if reset && cpuset_present {
        tr.base.push("reset_ideal=true".to_string());
    }

    let (track, pools) = translate_prime(field(4), known_aliases, line_no, warnings);

    let io = field(5);
    tr.base.extend(prio_field(
        "io",
        io,
        IOPriority::from_str(io) == IOPriority::None,
        line_no,
        warnings,
    ));
    let mem = field(6);
    tr.base.extend(prio_field(
        "mem",
        mem,
        MemoryPriority::from_str(mem) == MemoryPriority::None,
        line_no,
        warnings,
    ));

    // v2 field 7 is ideal OR grade: '*'/unparseable -> ideal spec, digits ->
    // grade (and only then does field 8 exist as grade). Mirror that exactly.
    let mut grade = 1u32;
    let mut ideal_spec = "";
    let f7 = field(7);
    if !f7.is_empty() {
        if f7.starts_with('*') || f7 == "0" {
            ideal_spec = f7;
            let f8 = field(8);
            if !f8.is_empty() {
                match f8.parse::<u32>() {
                    Ok(g) => grade = g,
                    Err(_) => warnings.push(format!("Line {line_no}: invalid grade '{f8}' - dropped (v2 used 1)")),
                }
            }
        } else if let Ok(g) = f7.parse::<u32>() {
            grade = g;
        } else {
            ideal_spec = f7;
        }
    }
    if grade > 1 {
        tr.base.push(format!("every={grade}"));
    }

    if let Some(n) = track {
        tr.base.push(format!("track={n}"));
    }

    tr.policies.extend(pools);
    tr.policies.extend(translate_ideal(ideal_spec, known_aliases, line_no, warnings));
    tr
}

/// Emits one rule as `header: fields` plus one ';'-continuation line per
/// policy. A rule with no surviving settings is still emitted (v3 warns,
/// does not error) so the migration never silently loses a name.
fn emit_rule(header: &str, tr: &TranslatedRule, out: &mut Vec<String>) {
    if tr.base.is_empty() && tr.policies.is_empty() {
        out.push(format!("{header}:"));
        return;
    }
    out.push(format!("{header}: {}", tr.base.join("; ")));
    for policy in &tr.policies {
        out.push(format!("    ; {policy}"));
    }
}

pub fn migrate_content(content: &str) -> Migration {
    let mut out: Vec<String> = vec![HEADER.trim_end().to_string(), String::new()];
    let mut warnings: Vec<String> = Vec::new();
    let mut known_aliases: HashSet<String> = HashSet::default();
    let (mut constants, mut aliases, mut rules, mut groups) = (0, 0, 0, 0);

    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let raw = lines[i];
        let line_no = i + 1;
        let line = if line_no == 1 {
            raw.trim().trim_start_matches('\u{feff}')
        } else {
            raw.trim()
        };

        // Comments and blank lines carry over verbatim, keeping the file's
        // section scaffolding intact.
        if line.is_empty() || line.starts_with('#') {
            out.push(raw.to_string());
            i += 1;
            continue;
        }

        if line.starts_with('@') {
            let translated = line.split_once('=').and_then(|(name, value)| {
                let key = match name.trim().to_uppercase().as_str() {
                    "@MIN_ACTIVE_STREAK" if value.trim().parse::<u8>().is_ok() => Some("@streak"),
                    "@KEEP_THRESHOLD" if value.trim().parse::<f64>().is_ok() => Some("@keep"),
                    "@ENTRY_THRESHOLD" if value.trim().parse::<f64>().is_ok() => Some("@entry"),
                    _ => None,
                };
                key.map(|k| format!("{k} = {}", value.trim()))
            });
            match translated {
                Some(t) => {
                    out.push(t);
                    constants += 1;
                }
                None => {
                    warnings.push(format!("Line {line_no}: unrecognized or invalid v2 constant - commented out"));
                    out.push(format!("# MIGRATION WARNING: dropped constant: {line}"));
                }
            }
            i += 1;
            continue;
        }

        if line.starts_with('*') {
            match line.split_once('=') {
                Some((name, value)) => {
                    let name = name[1..].trim();
                    let lower = name.to_lowercase();
                    if lower.is_empty()
                        || !lower.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        || matches!(lower.as_str(), "pcores" | "ecores" | "all")
                    {
                        warnings.push(format!(
                            "Line {line_no}: alias name '*{name}' is not a valid v3 alias - commented out"
                        ));
                        out.push(format!("# MIGRATION WARNING: dropped alias: {line}"));
                    } else {
                        out.push(format!("*{name} = {}", translate_cpu_spec(value)));
                        known_aliases.insert(lower);
                        aliases += 1;
                    }
                }
                None => {
                    warnings.push(format!(
                        "Line {line_no}: invalid alias line (expected '*name = spec') - commented out"
                    ));
                    out.push(format!("# MIGRATION WARNING: dropped alias: {line}"));
                }
            }
            i += 1;
            continue;
        }

        if let Some(brace) = line.find('{') {
            groups += 1;
            if let Some(close) = line[brace..].find('}').map(|p| p + brace) {
                // Single-line group: label { a: b }:rule -> label { a, b }: fields
                let label = line[..brace].trim();
                let members = line[brace + 1..close]
                    .split(':')
                    .map(str::trim)
                    .filter(|m| !m.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                let header = if label.is_empty() {
                    format!("{{ {members} }}")
                } else {
                    format!("{label} {{ {members} }}")
                };
                let after = line[close + 1..].trim();
                match after.strip_prefix(':') {
                    Some(suffix) => {
                        let fields: Vec<&str> = suffix.split(':').collect();
                        let tr = translate_fields(&fields, &known_aliases, line_no, &mut warnings);
                        emit_rule(&header, &tr, &mut out);
                    }
                    None => {
                        warnings.push(format!("Line {line_no}: group is missing its rule (no '}}:') - commented out"));
                        out.push(format!("# MIGRATION WARNING: dropped group: {line}"));
                    }
                }
                i += 1;
                continue;
            }

            // Multi-line group: member lines keep their newlines (and their
            // comments), only the ':' member separators become ','.
            let after_brace = line[brace + 1..].trim();
            if after_brace.is_empty() {
                out.push(raw.to_string());
            } else {
                out.push(format!(
                    "{}{{{}",
                    &raw[..brace],
                    after_brace
                        .split(':')
                        .map(str::trim)
                        .filter(|m| !m.is_empty())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            i += 1;
            let mut closed = false;
            while i < lines.len() {
                let draw = lines[i];
                let dline = draw.trim();
                if dline.starts_with('#') || dline.is_empty() {
                    out.push(draw.to_string());
                    i += 1;
                    continue;
                }
                if let Some(close) = dline.find('}') {
                    let before: Vec<&str> = dline[..close].split(':').map(str::trim).filter(|m| !m.is_empty()).collect();
                    if !before.is_empty() {
                        let indent: String = draw.chars().take_while(|c| c.is_whitespace()).collect();
                        out.push(format!("{indent}{}", before.join(", ")));
                    }
                    let after = dline[close + 1..].trim();
                    match after.strip_prefix(':') {
                        Some(suffix) => {
                            let fields: Vec<&str> = suffix.split(':').collect();
                            let tr = translate_fields(&fields, &known_aliases, line_no, &mut warnings);
                            emit_rule("}", &tr, &mut out);
                        }
                        None => {
                            warnings.push(format!("Line {}: group is missing its rule (no '}}:')", i + 1));
                            out.push("}:".to_string());
                        }
                    }
                    closed = true;
                    i += 1;
                    break;
                }
                // Member line: convert ':' separators, keep indentation.
                let (member_part, comment) = match draw.split_once('#') {
                    Some((m, c)) => (m, Some(c)),
                    None => (draw, None),
                };
                let indent: String = member_part.chars().take_while(|c| c.is_whitespace()).collect();
                let members = member_part
                    .split(':')
                    .map(str::trim)
                    .filter(|m| !m.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                match comment {
                    Some(c) => out.push(format!("{indent}{members}  #{}", c.trim_end_matches(['\r']))),
                    None => out.push(format!("{indent}{members}")),
                }
                i += 1;
            }
            if !closed {
                warnings.push(format!("Line {line_no}: unclosed group - trailing lines carried over as-is"));
            }
            continue;
        }

        // Plain rule line: name:f0:f1:... - process names cannot contain ':'
        // in v2 (it split on every colon), so a plain split is faithful.
        let parts: Vec<&str> = line.split(':').collect();
        let name = parts[0].trim();
        if name.is_empty() || parts.len() < 4 {
            warnings.push(format!("Line {line_no}: too few fields for a v2 rule - commented out"));
            out.push(format!("# MIGRATION WARNING: dropped rule: {line}"));
            i += 1;
            continue;
        }
        let tr = translate_fields(&parts[1..], &known_aliases, line_no, &mut warnings);
        emit_rule(name, &tr, &mut out);
        rules += 1;
        i += 1;
    }

    let mut output = out.join("\n");
    output.push('\n');
    Migration {
        output,
        warnings,
        constants,
        aliases,
        rules,
        groups,
    }
}

/// `-migrate` entry point, mirroring convert(): -in and -out are both
/// required. The migrated text is re-parsed with the real v3 parser against
/// live topology so a bad migration is loud now, not at next service start.
pub fn migrate(in_file: Option<String>, out_file: Option<String>) {
    let in_path = match in_file {
        Some(p) => p,
        None => {
            log!("Error: -in <file> is required for -migrate");
            return;
        }
    };
    let out_path = match out_file {
        Some(p) => p,
        None => {
            log!("Error: -out <file> is required for -migrate");
            return;
        }
    };

    let content = match std::fs::read_to_string(&in_path) {
        Ok(c) => c,
        Err(e) => {
            log!("Failed to read {}: {}", in_path, e);
            return;
        }
    };

    let m = migrate_content(&content);

    if let Err(e) = std::fs::write(&out_path, &m.output) {
        log!("Failed to write {}: {}", out_path, e);
        return;
    }

    log!(
        "Migrated {} constants, {} aliases, {} rules, {} groups",
        m.constants,
        m.aliases,
        m.rules,
        m.groups
    );
    for warning in &m.warnings {
        log!("⚠ {}", warning);
    }

    let builtins = super::Builtins::from_topology(&crate::topology::Topology::detect());
    let check = super::parse(&m.output, &builtins);
    log!(
        "Migrated config re-parse: {} error(s), {} warning(s)",
        check.errors.len(),
        check.warnings.len()
    );
    for error in &check.errors {
        log!("✗ {}", error);
    }
    log!("Migrated {} to {}", in_path, out_path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config3::{Builtins, parse};
    use crate::priority::ThreadPriority;

    fn builtins20() -> Builtins {
        Builtins {
            pcores: (0..8).collect(),
            ecores: (8..20).collect(),
            all: (0..20).collect(),
        }
    }

    /// Every migration output must be valid v3 input; parse it and fail on
    /// any error. (Warnings like the entry<keep default are tolerated here.)
    fn check(output: &str) -> crate::config3::Config {
        let cfg = parse(output, &builtins20());
        assert!(cfg.errors.is_empty(), "migration output must parse cleanly: {:?}", cfg.errors);
        cfg
    }

    #[test]
    fn constants_mapping() {
        let m = migrate_content("@MIN_ACTIVE_STREAK\t=\t5\n@KEEP_THRESHOLD = 0.22\n@ENTRY_THRESHOLD = 0.3\n");
        assert!(m.output.contains("@streak = 5"));
        assert!(m.output.contains("@keep = 0.22"));
        assert!(m.output.contains("@entry = 0.3"));
        let cfg = check(&m.output);
        assert_eq!(cfg.constants.entry, 0.3);
        assert_eq!(cfg.constants.keep, 0.22);
        assert_eq!(cfg.constants.streak, 5);
    }

    #[test]
    fn alias_semicolons_become_commas() {
        let m = migrate_content("*pN123 = 0;4-7\n*e = 8-19\n");
        assert!(m.output.contains("*pN123 = 0, 4-7"));
        assert!(m.output.contains("*e = 8-19"));
        let cfg = check(&m.output);
        assert_eq!(cfg.aliases["pn123"], vec![0, 4, 5, 6, 7]);
    }

    #[test]
    fn plain_prime_becomes_one_pool() {
        let m = migrate_content("*p = 0-7\n*a = 0-19\na.exe:normal:0:*a:0:*p:normal:none:0:1\n");
        assert!(m.output.contains("prime+={ cpus=*p }"));
        let cfg = check(&m.output);
        let rule = &cfg.rules[0];
        assert_eq!(rule.pools.len(), 1);
        assert_eq!(rule.pools[0].cpus, (0..8).collect::<Vec<u32>>());
        assert!(rule.pools[0].on.is_empty());
        assert_eq!(rule.pools[0].ratio, 1.0);
        // Omitted v2 placeholders must NOT materialize as keys.
        assert!(rule.job.is_none() && rule.set.is_none() && rule.mem.is_none());
        assert_eq!(rule.every, 1);
    }

    #[test]
    fn segmented_prime_keeps_one_pool_per_segment_in_order() {
        let m = migrate_content(
            "*567 = 5-7\n*p = 0-7\n*a = 0-19\ncs2.exe:normal:0:*a:0:*567@cs2.exe!normal;nvwgf2umx.dll!above normal*p@tier0.dll:normal:none:0:1\n",
        );
        let first = m.output.find("cpus=*567").expect("pool for *567");
        let second = m.output.find("cpus=*p;").expect("pool for *p");
        assert!(first < second, "pool order must follow segment order");
        let cfg = check(&m.output);
        let rule = &cfg.rules[0];
        assert_eq!(rule.pools.len(), 2);
        assert_eq!(rule.pools[0].cpus, vec![5, 6, 7]);
        assert_eq!(
            rule.pools[0].on,
            vec![
                ("cs2.exe".to_string(), Some(ThreadPriority::Normal)),
                ("nvwgf2umx.dll".to_string(), Some(ThreadPriority::AboveNormal)),
            ]
        );
        assert_eq!(rule.pools[1].cpus, (0..8).collect::<Vec<u32>>());
        assert_eq!(rule.pools[1].on, vec![("tier0.dll".to_string(), None)]);
    }

    #[test]
    fn tracking_prefixes() {
        let m = migrate_content("*p = 0-7\na.exe:none:0:0:0:?8x*p:none:none:0:1\nb.exe:none:0:0:0:??16:none:none:0:1\n");
        let cfg = check(&m.output);
        assert_eq!(cfg.rules[0].track, Some(8));
        assert_eq!(cfg.rules[0].pools.len(), 1);
        assert_eq!(cfg.rules[1].track, Some(16));
        assert!(cfg.rules[1].pools.is_empty(), "??N means tracking without prime");
    }

    #[test]
    fn cpuset_at_prefix_sets_reset_ideal() {
        let m = migrate_content("*e = 8-19\na.exe:none:0:0:@*e:0:none:none:0:1\n");
        assert!(m.output.contains("set=*e"));
        assert!(m.output.contains("reset_ideal=true"));
        let cfg = check(&m.output);
        assert!(cfg.rules[0].reset_ideal);
        assert_eq!(cfg.rules[0].set.as_deref(), Some(&(8..20).collect::<Vec<u32>>()[..]));
    }

    #[test]
    fn ideal_chain_becomes_one_ideal_per_segment() {
        let m = migrate_content("*5 = 5\n*6 = 6\n*p = 0-7\na.exe:normal:0:*p:0:0:normal:none:*5@a.exe*6@b.dll:1\n");
        let cfg = check(&m.output);
        let ideals = &cfg.rules[0].ideals;
        assert_eq!(ideals.len(), 2);
        assert_eq!(ideals[0].cpus, vec![5]);
        assert_eq!(ideals[0].on, vec![("a.exe".to_string(), None)]);
        assert_eq!(ideals[1].cpus, vec![6]);
        assert_eq!(ideals[1].on, vec![("b.dll".to_string(), None)]);
    }

    #[test]
    fn groups_single_and_multi_line() {
        let m = migrate_content(
            "*e = 8-19\nbrowsers { chrome.exe: Firefox.exe }:none:0:*e:0:0:low:none:0:4\ntools {\n    pwsh.exe: Cmd.exe\n    # keep me\n    notepad.exe\n}:none:0:*e:0:0:low:none:0:4\n",
        );
        assert!(m.output.contains("browsers { chrome.exe, Firefox.exe }:"));
        assert!(m.output.contains("pwsh.exe, Cmd.exe"));
        assert!(m.output.contains("# keep me"));
        let cfg = check(&m.output);
        // Original case survives in the text; the parser lowercases.
        assert_eq!(cfg.rules[0].names, vec!["chrome.exe", "firefox.exe"]);
        assert_eq!(cfg.rules[1].names, vec!["pwsh.exe", "cmd.exe", "notepad.exe"]);
        assert_eq!(cfg.rules[0].every, 4);
        assert_eq!(cfg.groups_count, 2);
    }

    #[test]
    fn comments_and_blank_lines_carry_over_verbatim() {
        let m = migrate_content("# header note\n\n*e = 8-19\n# mid note\na.exe:none:0:*e:0:0:none:none:0:1\n# tail note\n");
        for needle in ["# header note", "# mid note", "# tail note"] {
            assert!(m.output.contains(needle), "missing comment '{needle}'");
        }
        check(&m.output);
    }

    #[test]
    fn non_ascii_names_round_trip_byte_identical() {
        let name = "完美世界竞技平台.exe";
        let m = migrate_content(&format!("*a = 0-19\n*e = 8-19\n{name}:below normal:0:*a:@*e:0:normal:none:0:1\n"));
        assert!(m.output.contains(&format!("{name}: prio=below normal")));
        let cfg = check(&m.output);
        assert_eq!(cfg.rules[0].names, vec![name.to_lowercase()]);
    }
}
