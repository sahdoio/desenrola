//! Translation catalogs (`pt-BR`, `en`) for every user-facing message of the API.
//! Keys are prefixed by module (`auth.*`) or by the shared layer (`http.*`, `validation.*`).

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    PtBr,
    En,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::PtBr, Locale::En];

    pub fn tag(self) -> &'static str {
        match self {
            Locale::PtBr => "pt-BR",
            Locale::En => "en",
        }
    }

    /// Picks the supported locale that best matches an `Accept-Language` header, honouring
    /// quality values. Any `pt` tag maps to pt-BR and any `en` tag to en.
    pub fn negotiate(header: Option<&str>) -> Locale {
        let mut best = Locale::default();
        let mut best_quality = 0.0_f32;

        for part in header.unwrap_or_default().split(',') {
            let mut pieces = part.trim().split(';');
            let tag = pieces
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let quality = pieces
                .filter_map(|param| param.trim().strip_prefix("q="))
                .find_map(|value| value.parse::<f32>().ok())
                .unwrap_or(1.0);

            let locale = match tag.split('-').next().unwrap_or_default() {
                "pt" | "*" => Some(Locale::PtBr),
                "en" => Some(Locale::En),
                _ => None,
            };

            if let Some(locale) = locale
                && quality > best_quality
            {
                best = locale;
                best_quality = quality;
            }
        }

        best
    }
}

type Catalog = HashMap<String, String>;

static CATALOGS: LazyLock<[(Locale, Catalog); 2]> = LazyLock::new(|| {
    [
        (Locale::PtBr, parse(include_str!("locales/pt-BR.json"))),
        (Locale::En, parse(include_str!("locales/en.json"))),
    ]
});

fn parse(source: &str) -> Catalog {
    serde_json::from_str(source).expect("translation catalog must be a flat JSON object")
}

fn catalog(locale: Locale) -> &'static Catalog {
    &CATALOGS
        .iter()
        .find(|(candidate, _)| *candidate == locale)
        .expect("every locale has a catalog")
        .1
}

/// Resolves a key, falling back to the default locale and then to the key itself.
pub fn translate(locale: Locale, key: &str) -> String {
    catalog(locale)
        .get(key)
        .or_else(|| catalog(Locale::default()).get(key))
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn catalogs_have_the_same_keys() {
        let keys = |locale| catalog(locale).keys().collect::<BTreeSet<_>>();

        assert_eq!(keys(Locale::PtBr), keys(Locale::En));
    }

    #[test]
    fn negotiates_by_quality() {
        assert_eq!(Locale::negotiate(None), Locale::PtBr);
        assert_eq!(Locale::negotiate(Some("en-US,en;q=0.9")), Locale::En);
        assert_eq!(
            Locale::negotiate(Some("en;q=0.5, pt-BR;q=0.8")),
            Locale::PtBr
        );
        assert_eq!(Locale::negotiate(Some("fr-FR")), Locale::PtBr);
    }

    #[test]
    fn unknown_keys_fall_back_to_the_key() {
        assert_eq!(translate(Locale::En, "missing.key"), "missing.key");
    }
}
