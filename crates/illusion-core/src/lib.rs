//! Core library for the Illusion guitar and bass transcription engine.

pub mod fretboard;
pub mod music;
pub mod notation;

/// Returns a short identifier combining the core crate name and version.
#[must_use]
pub fn core_info() -> String {
    format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_info_contains_crate_name_and_version() {
        let info = core_info();
        assert!(info.starts_with("illusion-core v"));
        assert!(info.ends_with(env!("CARGO_PKG_VERSION")));
    }
}
