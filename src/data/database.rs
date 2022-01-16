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
