//! The app languages, as in src/core/data/locales.ts.

/// Each app language and the Data Dragon locale of its champion and item texts, in the order
/// the database lists them.
pub const DATA_LOCALES: [(&str, &str); 2] = [("pt-BR", "pt_BR"), ("en", "en_US")];

/// The locale the language-independent files are built from; it also fills what another lacks.
pub const FALLBACK_LOCALE: &str = "en_US";
