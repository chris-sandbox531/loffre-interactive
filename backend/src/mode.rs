//! Mode de fonctionnement de l'application, piloté par la variable d'env MODE.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMode {
    /// Whisper API + Claude Haiku (~0.0015 $/session)
    Public,
    /// Whisper API + classifieur local (~0.001 $/session)
    FallbackLow,
    /// whisper.cpp WASM côté navigateur + classifieur local (0 $)
    FallbackZero,
    /// Aucune API, branche aléatoire pondérée — pour dev et clone jury hors-ligne
    Offline,
}

impl AppMode {
    pub fn from_env() -> Self {
        match std::env::var("MODE").as_deref() {
            Ok("public") => Self::Public,
            Ok("fallback-low") => Self::FallbackLow,
            Ok("fallback-zero") => Self::FallbackZero,
            _ => Self::Offline,
        }
    }
}
