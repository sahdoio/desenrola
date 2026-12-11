use std::collections::BTreeMap;
use std::fmt;

/// Collects per-field failures as translation keys while a use case validates its input.
#[derive(Debug, Default)]
pub struct Fields(BTreeMap<String, Vec<&'static str>>);

impl Fields {
    pub fn add(&mut self, field: &str, key: &'static str) {
        self.0.entry(field.to_owned()).or_default().push(key);
    }

    pub fn into_result(self) -> Result<(), ValidationError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(ValidationError { fields: self.0 })
        }
    }
}

/// The validation failure every module returns; the HTTP layer answers it with a 422.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub fields: BTreeMap<String, Vec<&'static str>>,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "validation failed: {:?}", self.fields)
    }
}

impl std::error::Error for ValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_fields_is_ok() {
        assert!(Fields::default().into_result().is_ok());
    }

    #[test]
    fn collects_keys_per_field() {
        let mut fields = Fields::default();
        fields.add("email", "auth.email_required");
        fields.add("email", "auth.email_invalid");

        let error = fields.into_result().unwrap_err();

        assert_eq!(
            error.fields["email"],
            vec!["auth.email_required", "auth.email_invalid"]
        );
    }
}
