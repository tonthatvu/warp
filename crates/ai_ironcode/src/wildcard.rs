/// Lightweight wildcard matcher adapted from IronCode's util/wildcard.
use std::cmp::min;

#[derive(Debug)]
pub struct WildcardMatcher {}

impl WildcardMatcher {
    pub fn contains_wildcards(query: &str) -> bool {
        query.contains('*') || query.contains('?')
    }

    pub fn match_pattern(text: &str, pattern: &str) -> bool {
        // Very small, robust implementation: translate pattern to simple regex-like matching
        let mut ti = 0usize;
        let mut pi = 0usize;
        let t = text.as_bytes();
        let p = pattern.as_bytes();

        let mut star_idx: Option<usize> = None;
        let mut match_idx = 0usize;

        while ti < t.len() {
            if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
                ti += 1;
                pi += 1;
            } else if pi < p.len() && p[pi] == b'*' {
                star_idx = Some(pi);
                pi += 1;
                match_idx = ti;
            } else if let Some(si) = star_idx {
                // backtrack
                match_idx += 1;
                ti = match_idx;
                pi = si + 1;
            } else {
                return false;
            }
        }

        while pi < p.len() && p[pi] == b'*' {
            pi += 1;
        }

        pi == p.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wildcards() {
        assert!(WildcardMatcher::contains_wildcards("*.rs"));
        assert!(WildcardMatcher::match_pattern("button.rs", "*.rs"));
        assert!(WildcardMatcher::match_pattern(
            "/src/ui/button.rs",
            "*/ui/*.rs"
        ));
        assert!(WildcardMatcher::match_pattern("test1.rs", "test?.rs"));
        assert!(!WildcardMatcher::match_pattern("test12.rs", "test?.rs"));
    }
}
