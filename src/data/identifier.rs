#[derive(Clone, Debug)]
pub enum Identifier {
    Simple(String),
    Compound(String, String),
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
            (Identifier::Simple(a), Identifier::Simple(b)) => a == b,
            (Identifier::Simple(a), Identifier::Compound(_, b)) => a == b,
            (Identifier::Compound(_, a), Identifier::Simple(b)) => a == b,
            (Identifier::Compound(a1, a2), Identifier::Compound(b1, b2)) => a1 == b1 && a2 == b2,
        }
    }
}
