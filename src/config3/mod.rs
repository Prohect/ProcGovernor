//! v3 config parser (DESIGN_V3.md section 2). Strict by construction: every
//! unknown key, alias, or token is a hard error with a line number, because
//! silent degradation to no-op was v2's worst failure mode.
//!
//! The engine does not consume this output yet (step 4); only `-validate`
//! exercises it.

mod cpu_expr;
mod migrate;

pub use cpu_expr::Builtins;
pub use migrate::migrate;

use crate::collections::{HashMap, HashSet};
use crate::log;
use crate::priority::{IOPriority, MemoryPriority, ProcessPriority, ThreadPriority};
use crate::topology::Topology;

/// Global hysteresis defaults (@entry/@keep/@streak) and per-pool/ideal
/// overrides. Defaults mirror v2 ConfigConstants so shipped configs keep
/// their meaning; that default pair (entry 0.42 < keep 0.69) is exactly v2
/// design bug 3, hence the load-time warning when entry < keep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hysteresis {
    pub entry: f64,
    pub keep: f64,
    pub streak: u8,
}

impl Default for Hysteresis {
    fn default() -> Self {
        Self {
            entry: 0.42,
            keep: 0.69,
            streak: 2,
        }
    }
}

/// Tier-1 priority policy for pool-placed threads (DESIGN_V3.md 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrioPolicy {
    /// Default: boost the thread's original priority by one level.
    Boost1,
    /// Leave priority untouched.
    None,
    /// Force an explicit thread priority level.
    Explicit(ThreadPriority),
}

#[derive(Debug, Clone)]
pub struct Pool {
    /// Start-module filters, lowercased prefixes, each with optional !prio.
    /// Empty means "any thread".
    pub on: Vec<(String, Option<ThreadPriority>)>,
    /// Resolved flat logical indices of the pool's physical cores.
    pub cpus: Vec<u32>,
    pub ratio: f64,
    pub n: Option<usize>,
    /// Logical cpus each tier-1 thread is pinned to, dealt from the pool's
    /// SMT-transposed ring (DESIGN_V3.md 3.1). >= 1; parser clamps values
    /// beyond the pool's logical cpu count with a warning.
    pub span: usize,
    pub prio: PrioPolicy,
    /// Per-pool override; missing components fall back to the globals.
    pub hyst: Option<Hysteresis>,
}

#[derive(Debug, Clone)]
pub struct IdealRule {
    pub cpus: Vec<u32>,
    pub on: Vec<(String, Option<ThreadPriority>)>,
    pub hyst: Option<Hysteresis>,
}

#[derive(Debug, Clone)]
pub struct Rule {
    /// Process names, lowercased; more than one for group rules.
    pub names: Vec<String>,
    pub prio: Option<ProcessPriority>,
    pub job: Option<Vec<u32>>,
    pub aff: Option<Vec<u32>>,
    pub set: Option<Vec<u32>>,
    pub reset_ideal: bool,
    pub io: Option<IOPriority>,
    pub mem: Option<MemoryPriority>,
    pub every: u32,
    pub track: Option<u32>,
    pub pools: Vec<Pool>,
    pub ideals: Vec<IdealRule>,
    /// Source line, for warnings/reports.
    pub line: usize,
}

impl Rule {
    fn new(names: Vec<String>, line: usize) -> Self {
        Self {
            names,
            prio: None,
            job: None,
            aff: None,
            set: None,
            reset_ideal: false,
            io: None,
            mem: None,
            every: 1,
            track: None,
            pools: Vec::new(),
            ideals: Vec::new(),
            line,
        }
    }

    fn has_no_settings(&self) -> bool {
        self.prio.is_none()
            && self.job.is_none()
            && self.aff.is_none()
            && self.set.is_none()
            && !self.reset_ideal
            && self.io.is_none()
            && self.mem.is_none()
            && self.track.is_none()
            && self.pools.is_empty()
            && self.ideals.is_empty()
    }
}

#[derive(Debug, Default)]
pub struct Config {
    pub constants: Hysteresis,
    /// Aliases resolved eagerly to flat indices at define time.
    pub aliases: HashMap<String, Vec<u32>>,
    pub rules: Vec<Rule>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub groups_count: usize,
    pub duplicate_rules_count: usize,
}

impl Config {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn print_report(&self) {
        let pools: usize = self.rules.iter().map(|r| r.pools.len()).sum();
        let ideals: usize = self.rules.iter().map(|r| r.ideals.len()).sum();
        let processes: usize = self.rules.iter().map(|r| r.names.len()).sum();
        log!("Parsed {} aliases", self.aliases.len());
        log!(
            "Parsed {} rules ({} processes, {} groups), {} pools, {} ideal rules",
            self.rules.len(),
            processes,
            self.groups_count,
            pools,
            ideals
        );
        if self.duplicate_rules_count > 0 {
            log!("{} duplicate rule(s) resolved last-wins", self.duplicate_rules_count);
        }
        for warning in &self.warnings {
            log!("⚠ {}", warning);
        }
        for error in &self.errors {
            log!("✗ {}", error);
        }
        if !self.is_valid() {
            log!("Found {} error(s). Fix them before running.", self.errors.len());
        }
    }
}

/// True when the file's first non-comment statement is `@version = 3`.
/// That directive is what selects the v3 parser over the v2 one.
pub fn is_v3_content(content: &str) -> bool {
    for raw in content.lines() {
        let line = strip_comment(raw).trim_start_matches('\u{feff}').trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_lowercase();
        return match lower.strip_prefix("@version") {
            Some(rest) => rest.trim_start().strip_prefix('=').is_some_and(|v| v.trim() == "3"),
            None => false,
        };
    }
    false
}

pub fn is_v3_file(path: &str) -> bool {
    std::fs::read_to_string(path).is_ok_and(|c| is_v3_content(&c))
}

/// `-validate` entry point for v3 files: parse against live topology and
/// print the report. The parsed Config is discarded; no engine consumes it.
pub fn validate_file(path: &str) {
    match std::fs::read_to_string(path) {
        Err(e) => log!("✗ Cannot open config file: {}", e),
        Ok(content) => {
            let builtins = Builtins::from_topology(&Topology::detect());
            parse(&content, &builtins).print_report();
        }
    }
}

fn strip_comment(line: &str) -> &str {
    // '#' starts a comment anywhere; the v3 language has no quoting, so the
    // first '#' always wins.
    line.split('#').next().unwrap_or("")
}

/// Joins `\`-continued raw lines into logical lines, remembering each
/// logical line's starting line number for error reports.
fn logical_lines(content: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut acc: Option<(usize, String)> = None;
    for (idx, raw) in content.lines().enumerate() {
        let mut line = strip_comment(raw).trim_end().to_string();
        if idx == 0 {
            line = line.trim_start_matches('\u{feff}').to_string();
        }
        let continued = line.ends_with('\\');
        if continued {
            line.pop();
        }
        match &mut acc {
            Some((_, text)) => {
                text.push(' ');
                text.push_str(line.trim());
            }
            None => acc = Some((idx + 1, line.trim().to_string())),
        }
        if !continued {
            let (start, text) = acc.take().unwrap_or_default();
            if text.is_empty() {
                continue;
            }
            // A line starting with ';' continues the previous rule's field
            // list; design example 2.5 uses this layout for prime+=/ideal+=
            // blocks, so it cannot be an accident of formatting.
            if text.starts_with(';')
                && let Some((_, prev)) = out.last_mut()
            {
                prev.push(' ');
                prev.push_str(&text);
                continue;
            }
            out.push((start, text));
        }
    }
    // A trailing continuation just ends the statement; nothing dangles.
    if let Some((start, text)) = acc
        && !text.is_empty()
    {
        out.push((start, text));
    }
    out
}

pub fn parse(content: &str, builtins: &Builtins) -> Config {
    let mut cfg = Config::default();
    let lines = logical_lines(content);
    // name -> index into cfg.rules, for duplicate detection (last wins).
    let mut name_owner: HashMap<String, usize> = HashMap::default();
    let mut rules_to_drop: HashSet<usize> = HashSet::default();

    let mut i = 0;
    let mut statement_idx = 0;
    while i < lines.len() {
        let (line_no, text) = lines[i].clone();
        if text.starts_with('@') {
            parse_directive(&text, line_no, statement_idx, &mut cfg);
        } else if text.starts_with('*') {
            if statement_idx == 0 {
                cfg.errors
                    .push(format!("Line {line_no}: missing '@version = 3' as the first statement"));
            }
            parse_alias(&text, line_no, &mut cfg, builtins);
        } else {
            if statement_idx == 0 {
                cfg.errors
                    .push(format!("Line {line_no}: missing '@version = 3' as the first statement"));
            }
            // A group header may span lines: newline is a member separator.
            // Joining stops when braces balance; a rule ':' followed by an
            // unclosed brace means a policy body ran across lines, which is
            // what '\' continuations are for.
            let mut full = text;
            let mut bad = false;
            loop {
                if brace_depth(&full) == 0 {
                    break;
                }
                if find_top_level(&full, ':').is_some() {
                    cfg.errors.push(format!(
                        "Line {line_no}: unclosed '}}' in policy body (use '\\' to continue fields across lines)"
                    ));
                    bad = true;
                    break;
                }
                i += 1;
                if i >= lines.len() {
                    cfg.errors.push(format!("Line {line_no}: unclosed '{{' in group"));
                    bad = true;
                    break;
                }
                full.push(',');
                full.push_str(lines[i].1.trim());
            }
            // A header-only line ("name:" or "label {..}:") continues onto
            // the next line; the design's own examples use that layout.
            while !bad && full.trim_end().ends_with(':') && i + 1 < lines.len() {
                i += 1;
                full.push(' ');
                full.push_str(lines[i].1.trim());
            }
            if !bad && let Some(rule) = parse_rule(&full, line_no, &mut cfg, builtins) {
                // Duplicate names resolve last-wins per name: strip the name
                // from the earlier rule (dropping it if it becomes empty),
                // which mirrors v2's HashMap-overwrite semantics on Vec<Rule>.
                let new_idx = cfg.rules.len();
                for name in &rule.names {
                    if let Some(&prev) = name_owner.get(name) {
                        cfg.duplicate_rules_count += 1;
                        cfg.warnings
                            .push(format!("Line {line_no}: duplicate rule for '{name}' (last wins)"));
                        if let Some(prev_rule) = cfg.rules.get_mut(prev) {
                            prev_rule.names.retain(|n| n != name);
                            if prev_rule.names.is_empty() {
                                rules_to_drop.insert(prev);
                            }
                        }
                    }
                    name_owner.insert(name.clone(), new_idx);
                }
                cfg.rules.push(rule);
            }
        }
        statement_idx += 1;
        i += 1;
    }

    if cfg.constants.entry < cfg.constants.keep {
        cfg.warnings.push(format!(
            "entry threshold ({}) < keep threshold ({}): hysteresis needs entry >= keep (harder to enter than to stay)",
            cfg.constants.entry, cfg.constants.keep
        ));
    }
    // Index shifts from removing empty rules would invalidate name_owner, but
    // name_owner is not used beyond this point, so a plain retain is safe.
    let mut idx = 0;
    cfg.rules.retain(|_| {
        let keep = !rules_to_drop.contains(&idx);
        idx += 1;
        keep
    });
    cfg
}

fn brace_depth(s: &str) -> i32 {
    s.chars().fold(0, |d, c| match c {
        '{' => d + 1,
        '}' => d - 1,
        _ => d,
    })
}

/// Finds a byte index of `target` outside any braces/parens.
fn find_top_level(s: &str, target: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ if c == target && depth == 0 => return Some(i),
            _ => {}
        }
    }
    None
}

/// Splits on `sep` outside braces/parens; policy bodies contain ';' too.
fn split_top_level(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

fn parse_directive(text: &str, line_no: usize, statement_idx: usize, cfg: &mut Config) {
    let Some((name, value)) = text.split_once('=') else {
        cfg.errors.push(format!("Line {line_no}: directive '{text}' needs '='"));
        return;
    };
    let name = name.trim().to_lowercase();
    let value = value.trim();
    if statement_idx == 0 && name != "@version" {
        cfg.errors
            .push(format!("Line {line_no}: missing '@version = 3' as the first statement"));
    }
    match name.as_str() {
        "@version" => {
            if statement_idx != 0 {
                cfg.errors.push(format!("Line {line_no}: '@version' must be the first statement"));
            } else if value != "3" {
                cfg.errors
                    .push(format!("Line {line_no}: unsupported @version '{value}' (expected 3)"));
            }
        }
        "@entry" | "@keep" => {
            let v = value.parse::<f64>();
            match v {
                Ok(v) if v.is_finite() => {
                    if name == "@entry" {
                        cfg.constants.entry = v;
                    } else {
                        cfg.constants.keep = v;
                    }
                }
                _ => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for '{name}'")),
            }
        }
        "@streak" => match value.parse::<u8>() {
            Ok(v) => cfg.constants.streak = v,
            Err(_) => cfg
                .errors
                .push(format!("Line {line_no}: unparseable value '{value}' for '@streak'")),
        },
        _ => cfg.errors.push(format!("Line {line_no}: unknown directive '{name}'")),
    }
}

fn parse_alias(text: &str, line_no: usize, cfg: &mut Config, builtins: &Builtins) {
    let body = &text[1..];
    let Some((name, value)) = body.split_once('=') else {
        cfg.errors.push(format!("Line {line_no}: alias definition '{text}' needs '='"));
        return;
    };
    let name = name.trim().to_lowercase();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        cfg.errors
            .push(format!("Line {line_no}: bad alias name '*{name}' (expected [a-z0-9_])"));
        return;
    }
    if Builtins::is_builtin_name(&name) {
        cfg.errors
            .push(format!("Line {line_no}: alias '*{name}' collides with a built-in name"));
        return;
    }
    match cpu_expr::eval(value, &cfg.aliases, builtins) {
        Ok(v) => {
            if cfg.aliases.insert(name.clone(), v).is_some() {
                cfg.warnings.push(format!("Line {line_no}: alias '*{name}' redefined (last wins)"));
            }
        }
        Err(e) => cfg.errors.push(format!("Line {line_no}: alias '*{name}': {e}")),
    }
}

fn parse_rule(text: &str, line_no: usize, cfg: &mut Config, builtins: &Builtins) -> Option<Rule> {
    let Some(colon) = find_top_level(text, ':') else {
        cfg.errors.push(format!(
            "Line {line_no}: expected ':' between process name(s) and fields in '{text}'"
        ));
        return None;
    };
    let header = text[..colon].trim();
    let fields = text[colon + 1..].trim();

    let names = parse_names(header, line_no, cfg)?;
    let mut rule = Rule::new(names, line_no);
    for field in split_top_level(fields, ';') {
        parse_field(field.trim(), line_no, &mut rule, cfg, builtins);
    }

    // Design 3.2 (rescoped): overlapping pool cpus are the INTENDED
    // carve-out pattern - the global core ledger resolves them in
    // declaration order. Only IDENTICAL resolved sets warn, since that is
    // the likely copy-paste accident with no possible use.
    for a in 0..rule.pools.len() {
        for b in a + 1..rule.pools.len() {
            if rule.pools[a].cpus == rule.pools[b].cpus {
                cfg.warnings.push(format!(
                    "Line {line_no}: pools {} and {} of '{}' have identical cpu sets (likely a copy-paste accident)",
                    a + 1,
                    b + 1,
                    rule.names.join(", ")
                ));
            }
        }
    }
    if rule.has_no_settings() {
        cfg.warnings
            .push(format!("Line {line_no}: rule for '{}' has no settings", rule.names.join(", ")));
    }
    Some(rule)
}

fn parse_names(header: &str, line_no: usize, cfg: &mut Config) -> Option<Vec<String>> {
    if let Some(open) = header.find('{') {
        // Group: label before '{' is documentation-only and intentionally
        // dropped; members live between the braces.
        let close = header.rfind('}')?;
        if header[close + 1..].trim().is_empty() && close > open {
            let members: Vec<String> = header[open + 1..close]
                .split(',')
                .map(|m| m.trim().to_lowercase())
                .filter(|m| !m.is_empty())
                .collect();
            cfg.groups_count += 1;
            if members.is_empty() {
                cfg.warnings.push(format!("Line {line_no}: group has no members"));
                return None;
            }
            Some(members)
        } else {
            cfg.errors
                .push(format!("Line {line_no}: dangling token after '}}' in group header"));
            None
        }
    } else {
        let name = header.trim().to_lowercase();
        if name.is_empty() {
            cfg.errors.push(format!("Line {line_no}: empty process name before ':'"));
            return None;
        }
        Some(vec![name])
    }
}

fn parse_field(field: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins) {
    if field.is_empty() {
        return;
    }
    let lower = field.to_lowercase();
    let kind = if lower.starts_with("prime+=") {
        Some("prime+=")
    } else if lower.starts_with("ideal+=") {
        Some("ideal+=")
    } else {
        None
    };
    if let Some(kind) = kind {
        let body = field[kind.len()..].trim();
        let Some(inner) = body.strip_prefix('{').and_then(|b| b.strip_suffix('}')) else {
            cfg.errors.push(format!("Line {line_no}: '{kind}' needs a '{{ ... }}' body"));
            return;
        };
        if kind == "prime+=" {
            parse_pool(inner, line_no, rule, cfg, builtins);
        } else {
            parse_ideal(inner, line_no, rule, cfg, builtins);
        }
        return;
    }
    let Some((key, value)) = field.split_once('=') else {
        cfg.errors.push(format!(
            "Line {line_no}: dangling token '{field}' (expected key=value or prime+=/ideal+=)"
        ));
        return;
    };
    let key = key.trim().to_lowercase();
    let value = value.trim();

    // Generic duplicate-key guard: repeated keys are almost always paste
    // errors, and silent last-wins would hide them.
    macro_rules! set_once {
        ($slot:expr, $val:expr) => {
            if $slot.is_some() {
                cfg.errors.push(format!("Line {line_no}: duplicate key '{key}'"));
            } else {
                $slot = Some($val);
            }
        };
    }

    match key.as_str() {
        "prio" => match parse_prio(value, ProcessPriority::from_str, ProcessPriority::None) {
            Ok(v) => set_once!(rule.prio, v),
            Err(e) => cfg.errors.push(format!("Line {line_no}: {e}")),
        },
        "job" | "aff" | "set" => match cpu_expr::eval(value, &cfg.aliases, builtins) {
            Ok(v) => {
                let slot = match key.as_str() {
                    "job" => &mut rule.job,
                    "aff" => &mut rule.aff,
                    _ => &mut rule.set,
                };
                set_once!(*slot, v);
            }
            Err(e) => cfg.errors.push(format!("Line {line_no}: key '{key}': {e}")),
        },
        "reset_ideal" => match value.to_lowercase().as_str() {
            "true" => rule.reset_ideal = true,
            "false" => rule.reset_ideal = false,
            _ => cfg
                .errors
                .push(format!("Line {line_no}: unparseable bool '{value}' for 'reset_ideal'")),
        },
        "io" => match parse_prio(value, IOPriority::from_str, IOPriority::None) {
            Ok(v) => set_once!(rule.io, v),
            Err(e) => cfg.errors.push(format!("Line {line_no}: {e}")),
        },
        "mem" => match parse_prio(value, MemoryPriority::from_str, MemoryPriority::None) {
            Ok(v) => set_once!(rule.mem, v),
            Err(e) => cfg.errors.push(format!("Line {line_no}: {e}")),
        },
        "every" => match value.parse::<u32>() {
            Ok(0) => {
                cfg.warnings.push(format!("Line {line_no}: every=0 clamped to 1"));
                rule.every = 1;
            }
            Ok(v) => rule.every = v,
            Err(_) => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for 'every'")),
        },
        "track" => match value.parse::<u32>() {
            Ok(v) => set_once!(rule.track, v),
            Err(_) => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for 'track'")),
        },
        _ => cfg.errors.push(format!("Line {line_no}: unknown key '{key}'")),
    }
}

/// Parses an on= list: comma-separated module prefixes, each optionally
/// carrying a per-module '!threadprio'. Prefixes are lowercased because
/// process/module matching elsewhere is case-insensitive.
fn parse_on(value: &str) -> Result<Vec<(String, Option<ThreadPriority>)>, String> {
    let mut out = Vec::new();
    for item in value.split(',') {
        let item = item.trim().to_lowercase();
        if item.is_empty() {
            return Err("on= has an empty module prefix".to_string());
        }
        match item.split_once('!') {
            Some((prefix, prio)) => {
                let prefix = prefix.trim();
                if prefix.is_empty() {
                    return Err(format!("empty module prefix in '{item}'"));
                }
                let prio = parse_prio(prio.trim(), ThreadPriority::from_str, ThreadPriority::None)?;
                out.push((prefix.to_string(), Some(prio)));
            }
            None => out.push((item, None)),
        }
    }
    Ok(out)
}

/// The priority enums map anything unknown to their None variant, so strict
/// parsing needs an explicit "was that really 'none'?" check.
fn parse_prio<T: PartialEq>(value: &str, from_str: fn(&str) -> T, none: T) -> Result<T, String> {
    let v = from_str(value);
    if v == none && !value.trim().eq_ignore_ascii_case("none") {
        Err(format!("unknown priority '{value}'"))
    } else {
        Ok(v)
    }
}

struct PolicyCommon {
    cpus: Option<Vec<u32>>,
    on: Vec<(String, Option<ThreadPriority>)>,
    entry: Option<f64>,
    keep: Option<f64>,
    streak: Option<u8>,
}

impl PolicyCommon {
    fn new() -> Self {
        Self {
            cpus: None,
            on: Vec::new(),
            entry: None,
            keep: None,
            streak: None,
        }
    }

    // Missing override components inherit the globals, so hyst = Some marks
    // "at least one override was given" rather than "all three were".
    fn finish_hyst(&self, cfg: &Config) -> Option<Hysteresis> {
        if self.entry.is_none() && self.keep.is_none() && self.streak.is_none() {
            return None;
        }
        Some(Hysteresis {
            entry: self.entry.unwrap_or(cfg.constants.entry),
            keep: self.keep.unwrap_or(cfg.constants.keep),
            streak: self.streak.unwrap_or(cfg.constants.streak),
        })
    }

    fn require_cpus(&self, kind: &str, line_no: usize, cfg: &mut Config) -> Option<Vec<u32>> {
        match &self.cpus {
            None => {
                cfg.errors.push(format!("Line {line_no}: '{kind}' is missing required key 'cpus'"));
                None
            }
            Some(v) if v.is_empty() => {
                cfg.errors.push(format!("Line {line_no}: '{kind}' cpus resolved to an empty set"));
                None
            }
            Some(v) => Some(v.clone()),
        }
    }
}

/// Parses one key=value inside a prime+=/ideal+= body. Returns false on an
/// unrecognized key WITHOUT touching `seen` (caller reports it, since pool
/// and ideal key sets differ and only recognized keys get dedup tracking).
fn parse_policy_kv(
    key: &str,
    value: &str,
    line_no: usize,
    common: &mut PolicyCommon,
    seen: &mut HashSet<String>,
    cfg: &mut Config,
    builtins: &Builtins,
) -> bool {
    if !matches!(key, "cpus" | "on" | "entry" | "keep" | "streak") {
        return false;
    }
    if !seen.insert(key.to_string()) {
        cfg.errors.push(format!("Line {line_no}: duplicate key '{key}' in policy body"));
        return true;
    }
    match key {
        "cpus" => match cpu_expr::eval(value, &cfg.aliases, builtins) {
            Ok(v) => common.cpus = Some(v),
            Err(e) => cfg.errors.push(format!("Line {line_no}: key 'cpus': {e}")),
        },
        "on" => match parse_on(value) {
            Ok(v) => common.on = v,
            Err(e) => cfg.errors.push(format!("Line {line_no}: {e}")),
        },
        "entry" | "keep" => match value.parse::<f64>() {
            Ok(v) if v.is_finite() => {
                if key == "entry" {
                    common.entry = Some(v);
                } else {
                    common.keep = Some(v);
                }
            }
            _ => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for '{key}'")),
        },
        "streak" => match value.parse::<u8>() {
            Ok(v) => common.streak = Some(v),
            Err(_) => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for 'streak'")),
        },
        _ => return false,
    }
    true
}

fn parse_pool(body: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins) {
    let mut common = PolicyCommon::new();
    let mut ratio: Option<f64> = None;
    let mut n: Option<usize> = None;
    let mut span: Option<usize> = None;
    let mut prio: Option<PrioPolicy> = None;
    let mut seen: HashSet<String> = HashSet::default();

    for part in body.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((key, value)) = part.split_once('=') else {
            cfg.errors.push(format!(
                "Line {line_no}: dangling token '{part}' in prime+= body (expected key=value)"
            ));
            continue;
        };
        let key = key.trim().to_lowercase();
        let value = value.trim();
        if parse_policy_kv(&key, value, line_no, &mut common, &mut seen, cfg, builtins) {
            continue;
        }
        if !seen.insert(key.clone()) {
            cfg.errors.push(format!("Line {line_no}: duplicate key '{key}' in policy body"));
            continue;
        }
        match key.as_str() {
            "ratio" => match value.parse::<f64>() {
                // !(v >= 1.0) also rejects NaN, which parse::<f64> accepts.
                Ok(v) if v >= 1.0 => ratio = Some(v),
                _ => cfg.errors.push(format!("Line {line_no}: ratio '{value}' must be a number >= 1.0")),
            },
            "n" => match value.parse::<usize>() {
                Ok(0) => cfg.errors.push(format!("Line {line_no}: n must be >= 1")),
                Ok(v) => n = Some(v),
                Err(_) => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for 'n'")),
            },
            "span" => match value.parse::<usize>() {
                Ok(0) => cfg.errors.push(format!("Line {line_no}: span must be >= 1")),
                Ok(v) => span = Some(v),
                Err(_) => cfg.errors.push(format!("Line {line_no}: unparseable value '{value}' for 'span'")),
            },
            "prio" => {
                let lower = value.to_lowercase();
                match lower.as_str() {
                    "boost1" => prio = Some(PrioPolicy::Boost1),
                    "none" => prio = Some(PrioPolicy::None),
                    _ => match parse_prio(value, ThreadPriority::from_str, ThreadPriority::None) {
                        Ok(v) => prio = Some(PrioPolicy::Explicit(v)),
                        Err(e) => cfg
                            .errors
                            .push(format!("Line {line_no}: {e} (expected boost1, none, or a thread priority)")),
                    },
                }
            }
            _ => cfg.errors.push(format!("Line {line_no}: unknown pool key '{key}'")),
        }
    }

    if let Some(cpus) = common.require_cpus("prime+=", line_no, cfg) {
        let hyst = common.finish_hyst(cfg);
        // A span wider than the pool can never deal full sets, so clamp to
        // the pool's logical cpu count instead of erroring: the config is
        // still meaningful, just narrower than asked (design 3).
        let mut span = span.unwrap_or(1);
        if span > cpus.len() {
            cfg.warnings.push(format!(
                "Line {line_no}: span {span} exceeds the pool's logical cpu count ({}), clamped",
                cpus.len()
            ));
            span = cpus.len();
        }
        rule.pools.push(Pool {
            on: common.on,
            cpus,
            ratio: ratio.unwrap_or(1.0),
            n,
            span,
            prio: prio.unwrap_or(PrioPolicy::Boost1),
            hyst,
        });
    }
}

fn parse_ideal(body: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins) {
    let mut common = PolicyCommon::new();
    let mut seen: HashSet<String> = HashSet::default();

    for part in body.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((key, value)) = part.split_once('=') else {
            cfg.errors.push(format!(
                "Line {line_no}: dangling token '{part}' in ideal+= body (expected key=value)"
            ));
            continue;
        };
        let key = key.trim().to_lowercase();
        let value = value.trim();
        if !parse_policy_kv(&key, value, line_no, &mut common, &mut seen, cfg, builtins) {
            cfg.errors.push(format!("Line {line_no}: unknown ideal key '{key}'"));
        }
    }

    if let Some(cpus) = common.require_cpus("ideal+=", line_no, cfg) {
        let hyst = common.finish_hyst(cfg);
        rule.ideals.push(IdealRule { cpus, on: common.on, hyst });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtins() -> Builtins {
        Builtins {
            pcores: (0..8).collect(),
            ecores: (8..20).collect(),
            all: (0..20).collect(),
        }
    }

    fn parse_ok(content: &str) -> Config {
        let cfg = parse(content, &builtins());
        assert!(cfg.errors.is_empty(), "unexpected errors: {:?}", cfg.errors);
        cfg
    }

    #[test]
    fn full_multi_construct_config() {
        let cfg = parse_ok(
            r#"
            @version = 3
            @entry = 0.30
            @keep = 0.22
            @streak = 3

            *pN01 = pcores - (0,1)
            *pN56 = *pN01 - (5,6)

            game.exe: prio=high; aff=all; every=1 \
                    ; prime+={ n=1; cpus=pcores }
                    ; prime+={ n=1; cpus=pcores; on=render.dll, nvwgf2umx.dll!highest }
                    ; prime+={ ratio=2; cpus=*pN01; on=engine.dll; prio=none; entry=0.5 }
                    ; ideal+={ cpus=*pN56; on=audio.dll; streak=4 }

            browsers { chrome.exe, elevation_service.exe }:
                prio=none; aff=ecores; io=low; mem=low; every=4; track=5; reset_ideal=true

            tools {
                pwsh.exe
                cmd.exe
            }: job=all; set=ecores
            "#,
        );
        assert_eq!(
            cfg.constants,
            Hysteresis {
                entry: 0.30,
                keep: 0.22,
                streak: 3
            }
        );
        assert_eq!(cfg.aliases["pn01"], vec![2, 3, 4, 5, 6, 7]);
        assert_eq!(cfg.aliases["pn56"], vec![2, 3, 4, 7]);

        assert_eq!(cfg.rules.len(), 3);
        let game = &cfg.rules[0];
        assert_eq!(game.names, vec!["game.exe"]);
        assert_eq!(game.prio, Some(ProcessPriority::High));
        assert_eq!(game.aff.as_deref(), Some(&(0..20).collect::<Vec<u32>>()[..]));
        assert_eq!(game.pools.len(), 3);
        assert_eq!(game.pools[0].n, Some(1));
        assert_eq!(game.pools[0].ratio, 1.0);
        assert_eq!(game.pools[0].prio, PrioPolicy::Boost1);
        assert!(game.pools[0].on.is_empty());
        assert_eq!(game.pools[1].on.len(), 2);
        assert_eq!(game.pools[1].on[1], ("nvwgf2umx.dll".to_string(), Some(ThreadPriority::Highest)));
        assert_eq!(game.pools[2].ratio, 2.0);
        assert_eq!(game.pools[2].prio, PrioPolicy::None);
        assert_eq!(
            game.pools[2].hyst,
            Some(Hysteresis {
                entry: 0.5,
                keep: 0.22,
                streak: 3
            })
        );
        assert_eq!(game.ideals.len(), 1);
        assert_eq!(game.ideals[0].cpus, vec![2, 3, 4, 7]);
        assert_eq!(
            game.ideals[0].hyst,
            Some(Hysteresis {
                entry: 0.30,
                keep: 0.22,
                streak: 4
            })
        );

        let browsers = &cfg.rules[1];
        assert_eq!(browsers.names, vec!["chrome.exe", "elevation_service.exe"]);
        assert_eq!(browsers.aff.as_deref(), Some(&(8..20).collect::<Vec<u32>>()[..]));
        assert_eq!(browsers.io, Some(IOPriority::Low));
        assert_eq!(browsers.mem, Some(MemoryPriority::Low));
        assert_eq!(browsers.every, 4);
        assert_eq!(browsers.track, Some(5));
        assert!(browsers.reset_ideal);

        let tools = &cfg.rules[2];
        assert_eq!(tools.names, vec!["pwsh.exe", "cmd.exe"]);
        assert_eq!(tools.set.as_deref(), Some(&(8..20).collect::<Vec<u32>>()[..]));
        assert_eq!(cfg.groups_count, 2);
    }

    #[test]
    fn missing_or_misplaced_version_is_an_error() {
        let cfg = parse("game.exe: prio=high", &builtins());
        assert!(cfg.errors.iter().any(|e| e.contains("missing '@version = 3'")));

        let cfg = parse("@entry = 0.3\n@version = 3", &builtins());
        assert!(cfg.errors.iter().any(|e| e.contains("missing '@version = 3'")));

        let cfg = parse("@version = 3\n@version = 3", &builtins());
        assert!(cfg.errors.iter().any(|e| e.contains("must be the first statement")));

        let cfg = parse("@version = 2", &builtins());
        assert!(cfg.errors.iter().any(|e| e.contains("unsupported @version")));
    }

    #[test]
    fn entry_below_keep_warns_even_on_defaults() {
        // defaults are 0.42/0.69: the v2 bug-3 pair, so the warning must fire
        // even when no directives are given.
        let cfg = parse_ok("@version = 3");
        assert!(cfg.warnings.iter().any(|w| w.contains("entry threshold")));

        let cfg = parse_ok("@version = 3\n@entry = 0.30\n@keep = 0.22");
        assert!(!cfg.warnings.iter().any(|w| w.contains("entry threshold")));
    }

    #[test]
    fn duplicate_rule_warns_and_last_wins() {
        let cfg = parse_ok("@version = 3\na.exe: prio=high\na.exe: io=low");
        assert_eq!(cfg.duplicate_rules_count, 1);
        assert!(cfg.warnings.iter().any(|w| w.contains("duplicate rule for 'a.exe'")));
        assert_eq!(cfg.rules.len(), 1);
        assert!(cfg.rules[0].prio.is_none());
        assert_eq!(cfg.rules[0].io, Some(IOPriority::Low));
    }

    #[test]
    fn identical_pool_cpus_warn() {
        // Identical resolved sets = the copy-paste accident design 3.2 warns about.
        let cfg = parse_ok("@version = 3\na.exe: prime+={ cpus=pcores }; prime+={ cpus=(0-7) }");
        assert!(cfg.warnings.iter().any(|w| w.contains("identical cpu sets")));
        // Partial overlap is the intended carve-out pattern: NO warning.
        let cfg = parse_ok("@version = 3\na.exe: prime+={ n=1; cpus=(0-3) }; prime+={ cpus=pcores }");
        assert!(!cfg.warnings.iter().any(|w| w.contains("cpu sets")));
    }

    #[test]
    fn strict_errors() {
        let cases: &[(&str, &str)] = &[
            ("@version = 3\na.exe: bogus=1", "unknown key 'bogus'"),
            ("@version = 3\na.exe: aff=*nope", "undefined alias '*nope'"),
            ("@version = 3\na.exe: prime+={ ratio=0.5; cpus=all }", "must be a number >= 1.0"),
            ("@version = 3\na.exe: prime+={ n=0; cpus=all }", "n must be >= 1"),
            ("@version = 3\na.exe: prime+={ span=0; cpus=all }", "span must be >= 1"),
            (
                "@version = 3\na.exe: prime+={ span=x; cpus=all }",
                "unparseable value 'x' for 'span'",
            ),
            ("@version = 3\na.exe: prio=high; stray", "dangling token 'stray'"),
            ("@version = 3\na.exe: prime+={ on=engine.dll }", "missing required key 'cpus'"),
            ("@version = 3\na.exe: prime+={ cpus=pcores-(0-7) }", "cpus resolved to an empty set"),
            ("@version = 3\na.exe: prime+={ cpus=all; on= }", "on= has an empty module prefix"),
            ("@version = 3\nfoo { a.exe", "unclosed '{'"),
            ("@version = 3\n*x = pcores;", "unexpected ';'"),
            ("@version = 3\n@bogus = 1", "unknown directive '@bogus'"),
            ("@version = 3\na.exe: prio=high; prio=idle", "duplicate key 'prio'"),
            (
                "@version = 3\na.exe: prime+={ cpus=all; prio=whatever }",
                "unknown priority 'whatever'",
            ),
            ("@version = 3\n*all = pcores", "collides with a built-in"),
            ("@version = 3\na.exe: every=abc", "unparseable value 'abc'"),
        ];
        for (content, needle) in cases {
            let cfg = parse(content, &builtins());
            assert!(
                cfg.errors.iter().any(|e| e.contains(needle)),
                "expected error containing '{needle}' for '{content}', got: {:?}",
                cfg.errors
            );
        }
    }

    #[test]
    fn warnings_for_soft_issues() {
        let cfg = parse_ok("@version = 3\na.exe: every=0");
        assert!(cfg.warnings.iter().any(|w| w.contains("every=0 clamped to 1")));
        assert_eq!(cfg.rules[0].every, 1);

        let cfg = parse_ok("@version = 3\nempty {}: prio=high");
        assert!(cfg.warnings.iter().any(|w| w.contains("group has no members")));
        assert!(cfg.rules.is_empty());

        let cfg = parse_ok("@version = 3\na.exe:");
        assert!(cfg.warnings.iter().any(|w| w.contains("has no settings")));

        let cfg = parse_ok("@version = 3\n*p = pcores\n*p = ecores");
        assert!(cfg.warnings.iter().any(|w| w.contains("redefined")));
        assert_eq!(cfg.aliases["p"], (8..20).collect::<Vec<u32>>());
    }

    #[test]
    fn pool_prio_variants() {
        let cfg = parse_ok(
            "@version = 3\na.exe: prime+={ cpus=all; prio=boost1 }; prime+={ cpus=all; prio=none }; prime+={ cpus=all; prio=time critical }",
        );
        assert_eq!(cfg.rules[0].pools[0].prio, PrioPolicy::Boost1);
        assert_eq!(cfg.rules[0].pools[1].prio, PrioPolicy::None);
        assert_eq!(cfg.rules[0].pools[2].prio, PrioPolicy::Explicit(ThreadPriority::TimeCritical));
    }

    #[test]
    fn pool_span_key() {
        // Missing key defaults to 1 (one logical cpu per tier-1 thread).
        let cfg = parse_ok("@version = 3\na.exe: prime+={ cpus=(5,6,7) }");
        assert_eq!(cfg.rules[0].pools[0].span, 1);
        let cfg = parse_ok("@version = 3\na.exe: prime+={ cpus=(5,6,7); span=2 }");
        assert_eq!(cfg.rules[0].pools[0].span, 2);
        // span wider than the pool's logical cpu count warns and clamps.
        let cfg = parse_ok("@version = 3\na.exe: prime+={ cpus=(5,6,7); span=4 }");
        assert_eq!(cfg.rules[0].pools[0].span, 3);
        assert!(
            cfg.warnings
                .iter()
                .any(|w| w.contains("span 4 exceeds the pool's logical cpu count (3), clamped")),
            "got: {:?}",
            cfg.warnings
        );
    }

    #[test]
    fn continuation_and_comments() {
        let cfg = parse_ok("@version = 3 # comment\na.exe: prio=high; \\ # mid-comment\n  io=low");
        assert_eq!(cfg.rules[0].prio, Some(ProcessPriority::High));
        assert_eq!(cfg.rules[0].io, Some(IOPriority::Low));
    }

    #[test]
    fn is_v3_detection() {
        assert!(is_v3_content("# c\n\n@version = 3\na.exe: prio=high"));
        assert!(is_v3_content("@version=3"));
        assert!(!is_v3_content("@version = 2"));
        assert!(!is_v3_content("a.exe: prio=high"));
        assert!(!is_v3_content(""));
    }
}
