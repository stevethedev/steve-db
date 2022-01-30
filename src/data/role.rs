use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

/// Represents a user within the database.
#[derive(Debug, PartialEq)]
pub struct Role {
    name: String,
    // This will be converted to a hash at some point.
    password: Option<String>,
}

impl Role {
    pub fn create(name: String, password: Option<String>) -> Self {
        Self { name, password }
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    pub fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }
}

impl Serializable for Role {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len() + self.password.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("The buffer is exactly the right size.");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.name)?
            .put(&self.password)?
            .cursor())
    }
}

impl Deserializable for Role {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            password: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.password)?;
        Ok(())
    }
}
