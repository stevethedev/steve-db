use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Debug, PartialEq)]
struct TableRegistryEntry {
    index: u64,
    name: String,
}

impl Serializable for TableRegistryEntry {
    fn serialize_len(&self) -> usize {
        self.index.serialize_len() + self.name.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("TableRegistryEntry serializer");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.index)?
            .put(&self.name)?
            .cursor())
    }
}

impl Deserializable for TableRegistryEntry {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            index: reader.read()?,
            name: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.index)?
            .read_into(&mut self.name)?;

        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub struct Database {
    name: String,
    owner: Option<String>,
    table_registry_counter: u64,
    table_registry: Vec<TableRegistryEntry>,
}

impl Database {
    pub fn create(name: String, owner: Option<String>) -> Self {
        Self {
            name,
            owner,
            table_registry_counter: 0,
            table_registry: vec![],
        }
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    // TODO: Associate created tables with a particular database.
    pub fn has_table(&self, table_name: &str) -> bool {
        self.get_table_id(table_name).is_some()
    }

    pub fn add_table(&mut self, table_name: &str) -> Option<u64> {
        if self.has_table(table_name) {
            None
        } else {
            let index = self.table_registry_counter;
            self.table_registry_counter += 1;
            self.table_registry.push(TableRegistryEntry {
                index,
                name: table_name.to_string(),
            });
            Some(index)
        }
    }

    pub fn get_table_id(&self, table_name: &str) -> Option<u64> {
        self.table_registry.iter().find_map(|entry| {
            if entry.name.as_str() == table_name {
                Some(entry.index)
            } else {
                None
            }
        })
    }
}

impl Serializable for Database {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.owner.serialize_len()
            + self.table_registry_counter.serialize_len()
            + self.table_registry.serialize_len()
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
            .put(&self.table_registry_counter)?
            .put(&self.table_registry)?
            .cursor())
    }
}

impl Deserializable for Database {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            owner: reader.read()?,
            table_registry_counter: reader.read()?,
            table_registry: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.owner)?
            .read_into(&mut self.table_registry_counter)?
            .read_into(&mut self.table_registry)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization() {
        let mut database = Database::create("test_db".to_string(), Some("some_guy".to_string()));
        database.add_table("first_table");
        database.add_table("second_table");

        let serialized = database.serialize();
        let deserialized = Database::deserialize(&serialized);

        assert_eq!(deserialized, Ok(database));
    }
}
