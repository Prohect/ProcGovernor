//! v3 cpu expressions (DESIGN_V3.md 2.3): aliases, topology built-ins,
//! ranges, singles, parenthesized lists, hex masks, and left-assoc +/- set
//! algebra. Evaluation is eager (aliases resolve at define time) so every
//! error can name the offending token with a line number at load time.

use crate::collections::HashMap;
use crate::topology::Topology;

/// The three built-ins, pre-resolved from machine topology. Kept as plain
/// vectors (not &Topology) so unit tests can fabricate machines without
/// touching Windows APIs.
pub struct Builtins {
    pub pcores: Vec<u32>,
    pub ecores: Vec<u32>,
    pub all: Vec<u32>,
}

impl Builtins {
    pub fn from_topology(t: &Topology) -> Self {
        Self {
            pcores: t.pcores(),
            ecores: t.ecores(),
            all: t.all(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Vec<u32>> {
        match name {
            "pcores" => Some(&self.pcores),
            "ecores" => Some(&self.ecores),
            "all" => Some(&self.all),
            _ => None,
        }
    }

    pub fn is_builtin_name(name: &str) -> bool {
        matches!(name, "pcores" | "ecores" | "all")
    }
}

/// Evaluates a cpu expression to a sorted, deduped list of flat indices.
/// Errors are bare messages; callers prepend line numbers / key context.
pub fn eval(expr: &str, aliases: &HashMap<String, Vec<u32>>, builtins: &Builtins) -> Result<Vec<u32>, String> {
    let expr = expr.trim();
    if expr.is_empty() {
        return Err("empty cpu expression".to_string());
    }
    if expr.contains(';') {
        return Err(format!(
            "unexpected ';' in cpu expression '{expr}': use ',' and parentheses for lists"
        ));
    }

    // Split into (subtract?, term) pairs at paren-depth 0. A '-' with a digit
    // immediately on both sides is a range dash, never subtraction, so "0-7"
    // cannot misparse; real subtraction of literals is forced through parens
    // by the list rule below.
    let chars: Vec<char> = expr.chars().collect();
    let mut terms: Vec<(bool, String)> = Vec::new();
    let mut cur = String::new();
    let mut subtract_next = false;
    let mut depth: i32 = 0;
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!("unbalanced ')' in '{expr}'"));
                }
                cur.push(c);
            }
            '+' if depth == 0 => {
                terms.push((subtract_next, std::mem::take(&mut cur)));
                subtract_next = false;
            }
            '-' if depth == 0 => {
                let range_dash = i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
                if range_dash {
                    cur.push(c);
                } else {
                    terms.push((subtract_next, std::mem::take(&mut cur)));
                    subtract_next = true;
                }
            }
            _ => cur.push(c),
        }
    }
    if depth != 0 {
        return Err(format!("unclosed '(' in '{expr}'"));
    }
    terms.push((subtract_next, cur));

    let has_ops = terms.len() > 1;
    let mut result: Vec<u32> = Vec::new();
    for (idx, (subtract, term)) in terms.iter().enumerate() {
        let term = term.trim();
        if term.is_empty() {
            return Err(if idx == 0 {
                format!("expression '{expr}' starts with an operator")
            } else {
                format!("dangling operator in '{expr}' (empty term)")
            });
        }
        // Bare comma lists are only legal as the whole expression (typical
        // alias definitions); under +/- they must be parenthesized so ','
        // never mixes with set operators at one level.
        if has_ops && term.contains(',') && !(term.starts_with('(') && term.ends_with(')')) {
            return Err(format!("literal list '{term}' must be parenthesized when using '+'/'-'"));
        }
        let rhs = eval_term(term, aliases, builtins)?;
        if idx == 0 {
            result = rhs;
        } else if *subtract {
            result.retain(|v| !rhs.contains(v));
        } else {
            result.extend(rhs);
        }
        result.sort_unstable();
        result.dedup();
    }

    // Indices beyond the machine are always typos in v3 (aliases and built-ins
    // exist precisely so configs need no machine-specific magic numbers).
    if let Some(&max) = result.iter().max() {
        let limit = builtins.all.len() as u32;
        if max >= limit {
            return Err(format!("cpu index {max} out of range: machine has {limit} logical cpus"));
        }
    }
    Ok(result)
}

fn eval_term(term: &str, aliases: &HashMap<String, Vec<u32>>, builtins: &Builtins) -> Result<Vec<u32>, String> {
    if let Some(inner) = term.strip_prefix('(') {
        let inner = inner.strip_suffix(')').ok_or_else(|| format!("unclosed '(' in term '{term}'"))?;
        return parse_list(inner, term);
    }
    if term.ends_with(')') {
        return Err(format!("unbalanced ')' in term '{term}'"));
    }
    if let Some(name) = term.strip_prefix('*') {
        let name = name.trim().to_lowercase();
        if name.is_empty() {
            return Err("empty alias reference '*'".to_string());
        }
        return aliases.get(&name).cloned().ok_or_else(|| format!("undefined alias '*{name}'"));
    }
    let lower = term.to_lowercase();
    if let Some(b) = builtins.get(&lower) {
        return Ok(b.clone());
    }
    if let Some(hex) = lower.strip_prefix("0x") {
        // Legacy v2 bitmask format; u64 caps it at 64 cpus as documented.
        if hex.is_empty() || hex.len() > 16 {
            return Err(format!("bad hex mask '{term}' (expected 1-16 hex digits)"));
        }
        let mask = u64::from_str_radix(hex, 16).map_err(|_| format!("bad hex mask '{term}'"))?;
        return Ok((0..64u32).filter(|b| mask & (1u64 << b) != 0).collect());
    }
    // Bare single / range / comma list (comma lists only reach here as the
    // whole expression; the caller rejects them under +/-).
    parse_list(term, term)
}

fn parse_list(inner: &str, orig: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for item in inner.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return Err(format!("empty item in cpu list '{orig}'"));
        }
        if let Some((a, b)) = item.split_once('-') {
            let a: u32 = a
                .trim()
                .parse()
                .map_err(|_| format!("unparseable cpu index '{}' in '{orig}'", a.trim()))?;
            let b: u32 = b
                .trim()
                .parse()
                .map_err(|_| format!("unparseable cpu index '{}' in '{orig}'", b.trim()))?;
            if a > b {
                return Err(format!("range {a}-{b} has start > end"));
            }
            out.extend(a..=b);
        } else {
            let v: u32 = item.parse().map_err(|_| format!("unparseable cpu token '{item}'"))?;
            out.push(v);
        }
    }
    Ok(out)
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

    fn aliases() -> HashMap<String, Vec<u32>> {
        let mut a = HashMap::default();
        a.insert("p".to_string(), vec![0, 1, 2, 3]);
        a
    }

    fn ok(expr: &str) -> Vec<u32> {
        eval(expr, &aliases(), &builtins()).unwrap()
    }

    fn err(expr: &str) -> String {
        eval(expr, &aliases(), &builtins()).unwrap_err()
    }

    #[test]
    fn single_and_range() {
        assert_eq!(ok("5"), vec![5]);
        assert_eq!(ok("0-3"), vec![0, 1, 2, 3]);
    }

    #[test]
    fn parenthesized_and_bare_lists() {
        assert_eq!(ok("(0,1,4-6)"), vec![0, 1, 4, 5, 6]);
        assert_eq!(ok("0,1,4"), vec![0, 1, 4]);
    }

    #[test]
    fn hex_mask() {
        assert_eq!(ok("0xFF"), (0..8).collect::<Vec<u32>>());
        assert_eq!(ok("0x5"), vec![0, 2]);
        assert!(err("0x").contains("bad hex mask"));
    }

    #[test]
    fn builtins_and_aliases() {
        assert_eq!(ok("pcores"), (0..8).collect::<Vec<u32>>());
        assert_eq!(ok("ecores"), (8..20).collect::<Vec<u32>>());
        assert_eq!(ok("all"), (0..20).collect::<Vec<u32>>());
        assert_eq!(ok("*p"), vec![0, 1, 2, 3]);
    }

    #[test]
    fn algebra_is_left_assoc() {
        assert_eq!(ok("pcores - (0,1)"), vec![2, 3, 4, 5, 6, 7]);
        assert_eq!(ok("*p + (8,9)"), vec![0, 1, 2, 3, 8, 9]);
        // associativity matters: (0-3 + (4)) - (1) = {0,2,3,4}
        assert_eq!(ok("0-3 + (4) - (1)"), vec![0, 2, 3, 4]);
        assert_eq!(ok("pcores - (0,1) + (8)"), vec![2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn errors_name_the_token() {
        assert!(err("*nope").contains("undefined alias '*nope'"));
        assert!(err("pcores - 0,1").contains("must be parenthesized"));
        assert!(err("pcores -").contains("dangling operator"));
        assert!(err("- pcores").contains("starts with an operator"));
        assert!(err("(0,1").contains("unclosed '('"));
        assert!(err("foo").contains("unparseable cpu token 'foo'"));
        assert!(err("25").contains("out of range"));
        assert!(err("5-3").contains("start > end"));
        assert!(err("").contains("empty cpu expression"));
        assert!(err("0;1").contains("unexpected ';'"));
        assert!(err("(0,,1)").contains("empty item"));
        assert!(err("pcores + )").contains("unbalanced ')'"));
    }
}
