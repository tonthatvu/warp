// Minimal BM25-style code search wrapper placeholder.
// For full functionality we will port IronCode native BM25 Rust code later.

#[derive(Debug)]
pub struct CodeSearch {}

impl CodeSearch {
    pub fn new() -> Self {
        CodeSearch {}
    }

    /// Index files (placeholder)
    pub fn index_paths<I: IntoIterator<Item = String>>(&mut self, _paths: I) {
        // TODO: port native IronCode indexer
    }

    /// Search query (placeholder)
    pub fn search(&self, _query: &str, _limit: usize) -> Vec<String> {
        vec![]
    }
}
