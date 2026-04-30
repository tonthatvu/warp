use regex::Regex;

fn build_regex_pattern(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() * 2);
    for c in pattern.chars() {
        match c {
            '.' | '+' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            _ => out.push(c),
        }
    }
    out
}

pub fn wildcard_match(s: &str, pattern: &str) -> bool {
    if pattern.ends_with(" *") {
        let base = &pattern[..pattern.len() - 2];
        let base_pat = build_regex_pattern(base);

        let exact = format!("^{}$", base_pat);
        if Regex::new(&exact).map(|re| re.is_match(s)).unwrap_or(false) {
            return true;
        }
        let with_tail = format!("^{} .*$", base_pat);
        return Regex::new(&with_tail)
            .map(|re| re.is_match(s))
            .unwrap_or(false);
    }

    let regex = format!("^{}$", build_regex_pattern(pattern));
    Regex::new(&regex).map(|re| re.is_match(s)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        assert!(wildcard_match("button.rs", "*.rs"));
        assert!(wildcard_match("ls", "ls *"));
    }
}
