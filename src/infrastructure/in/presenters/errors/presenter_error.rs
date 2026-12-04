use std::fmt::Display;

#[derive(Clone, Debug, PartialEq)]
pub enum PresenterError {
    OutputNotInitializedError,
}

impl Display for PresenterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutputNotInitializedError => {
                write!(f, "Did you call the use case ? Output wasn't initialized")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_not_initialized_error_to_string_test() {
        let error = PresenterError::OutputNotInitializedError;
        assert_eq!(
            error.to_string(),
            "Did you call the use case ? Output wasn't initialized"
        );
    }
}
