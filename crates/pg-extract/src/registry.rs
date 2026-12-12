use crate::lang_markdown::MarkdownExtractor;
use crate::lang_polyglot::{
    CppExtractor, GoExtractor, JavaExtractor, JsonExtractor, ShellExtractor, TomlExtractor,
    YamlExtractor,
};
use crate::lang_python::PythonExtractor;
use crate::lang_rust::RustExtractor;
use crate::lang_schema::{PrismaExtractor, SqlExtractor};
use crate::lang_ts::TypeScriptExtractor;
use crate::model::LanguageExtractor;
use std::collections::HashMap;
use std::path::Path;

/// Central registry mapping file extensions to offline static language extractors.
pub struct ExtractorRegistry {
    extractors: Vec<Box<dyn LanguageExtractor>>,
    by_ext: HashMap<String, usize>,
}

impl Default for ExtractorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtractorRegistry {
    /// Creates a registry populated with all core polyglot extractors.
    pub fn new() -> Self {
        let mut reg = Self {
            extractors: Vec::new(),
            by_ext: HashMap::new(),
        };
        reg.register(Box::new(TypeScriptExtractor));
        reg.register(Box::new(RustExtractor));
        reg.register(Box::new(PythonExtractor));
        reg.register(Box::new(SqlExtractor));
        reg.register(Box::new(PrismaExtractor));
        reg.register(Box::new(MarkdownExtractor));
        reg.register(Box::new(GoExtractor));
        reg.register(Box::new(JavaExtractor));
        reg.register(Box::new(CppExtractor));
        reg.register(Box::new(YamlExtractor));
        reg.register(Box::new(TomlExtractor));
        reg.register(Box::new(JsonExtractor));
        reg.register(Box::new(ShellExtractor));
        reg
    }

    /// Registers an extractor and binds its extensions (lowercase).
    pub fn register(&mut self, extractor: Box<dyn LanguageExtractor>) {
        let idx = self.extractors.len();
        for ext in extractor.extensions() {
            self.by_ext.insert(ext.to_ascii_lowercase(), idx);
        }
        self.extractors.push(extractor);
    }

    /// Looks up the extractor for a lowercase or mixed-case extension (`"rs"`, `"tsx"`, etc.).
    pub fn extractor_for_ext(&self, ext: &str) -> Option<&dyn LanguageExtractor> {
        let idx = self.by_ext.get(&ext.to_ascii_lowercase()).copied()?;
        Some(self.extractors[idx].as_ref())
    }

    /// Looks up the extractor for a repo-relative path based on its extension.
    pub fn extractor_for_path(&self, rel_path: &str) -> Option<&dyn LanguageExtractor> {
        let ext = Path::new(rel_path).extension()?.to_str()?;
        self.extractor_for_ext(ext)
    }

    /// Returns all registered canonical language identifiers.
    pub fn supported_languages(&self) -> Vec<&'static str> {
        self.extractors.iter().map(|e| e.language_id()).collect()
    }
}
