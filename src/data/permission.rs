use crate::serdes::{Deserializable, Error, Serializable};

const C: u8 = 0b0001;
const R: u8 = 0b0010;
const U: u8 = 0b0100;
const D: u8 = 0b1000;
const G: u8 = 0b1000_0000;

/// CRUD permission set
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Permission(u8);

impl Permission {
    pub const fn full() -> Self {
        Self(0xFF)
    }

    pub const fn empty() -> Self {
        Self(0x00)
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0x00
    }

    /// Indicates permission to grant permissions
    pub const fn grant(self) -> bool {
        self.0 & G == G
    }
    pub fn set_grant(&mut self, grant: bool) {
        self.0 = if grant { self.0 | G } else { self.0 & !G }
    }

    /// Indicates permission to create a thing.
    pub const fn create(self) -> bool {
        self.0 & C == C
    }

    pub fn set_create(&mut self, create: bool) {
        self.0 = if create { self.0 | C } else { self.0 & !C };
    }

    /// Indicates permission to read from a thing.
    pub const fn read(self) -> bool {
        self.0 & R == R
    }

    pub fn set_read(&mut self, read: bool) {
        self.0 = if read { self.0 | R } else { self.0 & !R };
    }

    /// Indicates permission to update a thing.
    pub const fn update(self) -> bool {
        self.0 & U == U
    }

    pub fn set_update(&mut self, update: bool) {
        self.0 = if update { self.0 | U } else { self.0 & !U };
    }

    /// Indicates permission to delete a thing.
    pub const fn delete(self) -> bool {
        self.0 & D == D
    }

    pub fn set_delete(&mut self, delete: bool) {
        self.0 = if delete { self.0 | D } else { self.0 & !D };
    }
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let grant = if self.grant() { "G" } else { "-" };
        let create = if self.create() { "C" } else { "-" };
        let read = if self.read() { "R" } else { "-" };
        let update = if self.update() { "U" } else { "-" };
        let delete = if self.delete() { "D" } else { "-" };

        write!(f, "{}{}{}{}{}", grant, create, read, update, delete)
    }
}

impl From<u8> for Permission {
    fn from(byte: u8) -> Self {
        Self(byte)
    }
}

impl From<Permission> for u8 {
    fn from(perm: Permission) -> Self {
        perm.0
    }
}

impl std::ops::Add for Permission {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        #[allow(clippy::suspicious_arithmetic_impl)]
        Self(self.0 | rhs.0)
    }
}

impl std::ops::Sub for Permission {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        #[allow(clippy::suspicious_arithmetic_impl)]
        Self(self.0 & !rhs.0)
    }
}

impl std::ops::BitOr for Permission {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitAnd for Permission {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl Serializable for Permission {
    fn serialize_len(&self) -> usize {
        self.0.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        self.0.serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.0.serialize_into(target)
    }
}

impl Deserializable for Permission {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        u8::deserialize(buffer).map(Self::from)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        self.0.deserialize_from(buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitwise_flags() {
        #![allow(clippy::cognitive_complexity)]

        let mut p = Permission::default();

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_create(true);

        assert!(p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_create(false);

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_read(true);

        assert!(!p.create());
        assert!(p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_read(false);

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_update(true);

        assert!(!p.create());
        assert!(!p.read());
        assert!(p.update());
        assert!(!p.delete());

        p.set_update(false);

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_delete(true);

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(p.delete());

        p.set_delete(false);

        assert!(!p.create());
        assert!(!p.read());
        assert!(!p.update());
        assert!(!p.delete());

        p.set_create(true);
        p.set_update(true);

        assert!(p.create());
        assert!(!p.read());
        assert!(p.update());
        assert!(!p.delete());
    }

    #[test]
    fn test_permission_addition() {
        assert_eq!(Permission(0b1010) + Permission(0b1100), Permission(0b1110));
    }

    #[test]
    fn test_permission_subtraction() {
        assert_eq!(Permission(0b1010) - Permission(0b1100), Permission(0b0010));
    }
}
