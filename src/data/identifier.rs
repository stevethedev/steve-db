#[derive(Clone)]
#[cfg_attr(test, derive(Debug))]
pub enum Identifier {
    Simple(String),
    Compound(String, String),
}

impl Identifier {
    pub fn simple_eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Identifier::Simple(a) | Identifier::Compound(_, a),
                Identifier::Simple(b) | Identifier::Compound(_, b),
            ) => a == b,
        }
    }

    pub fn into_simple(self) -> Self {
        match self {
            Self::Simple(x) | Self::Compound(_, x) => Self::Simple(x),
        }
    }

    pub fn simple_string_eq(&self, other: &str) -> bool {
        match self {
            Self::Simple(a) | Self::Compound(_, a) => a == other,
        }
    }
}

impl std::fmt::Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Identifier::Simple(a) => write!(f, "{}", a),
            Identifier::Compound(a, b) => write!(f, "{}.{}", a, b),
        }
    }
}

impl PartialEq for Identifier {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Identifier::Compound(a1, a2), Identifier::Compound(b1, b2)) => a1 == b1 && a2 == b2,
            (
                Identifier::Simple(a) | Identifier::Compound(_, a),
                Identifier::Simple(b) | Identifier::Compound(_, b),
            ) => a == b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_identifier_equality() {
        assert_eq!(
            Identifier::Simple("foo".to_string()),
            Identifier::Simple("foo".to_string())
        );
        assert_ne!(
            Identifier::Simple("foo".to_string()),
            Identifier::Simple("oof".to_string())
        );
    }

    #[test]
    fn test_compound_identifier_equality() {
        assert_eq!(
            Identifier::Compound("foo".to_string(), "bar".to_string()),
            Identifier::Compound("foo".to_string(), "bar".to_string())
        );
        assert_ne!(
            Identifier::Compound("oof".to_string(), "bar".to_string()),
            Identifier::Compound("foo".to_string(), "bar".to_string())
        );
        assert_ne!(
            Identifier::Compound("foo".to_string(), "rab".to_string()),
            Identifier::Compound("foo".to_string(), "bar".to_string())
        );
        assert_ne!(
            Identifier::Compound("oof".to_string(), "rab".to_string()),
            Identifier::Compound("foo".to_string(), "bar".to_string())
        );
    }

    #[test]
    fn test_mixed_identifier_equality() {
        assert_eq!(
            Identifier::Compound("foo".to_string(), "bar".to_string()),
            Identifier::Simple("bar".to_string())
        );
        assert_eq!(
            Identifier::Simple("bar".to_string()),
            Identifier::Compound("foo".to_string(), "bar".to_string())
        );
        assert_ne!(
            Identifier::Compound("oof".to_string(), "bar".to_string()),
            Identifier::Simple("foo".to_string())
        );
        assert_ne!(
            Identifier::Simple("foo".to_string()),
            Identifier::Compound("oof".to_string(), "bar".to_string())
        );
    }
}
