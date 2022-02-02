use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Debug, PartialEq)]
pub struct Database {
    name: String,
    owner: Option<String>,
}

impl Database {
    pub fn create(name: String, owner: Option<String>) -> Self {
        Self { name, owner }
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl Serializable for Database {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len() + self.owner.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("Buffer is exactly the right size");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.name)?
            .put(&self.owner)?
            .cursor())
    }
}

impl Deserializable for Database {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            owner: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.owner)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization() {
        let mut database = Database::create("test_db".to_string(), Some("some_guy".to_string()));

        let serialized = database.serialize();
        let deserialized = Database::deserialize(&serialized);

        assert_eq!(deserialized, Ok(database));
    }
}
