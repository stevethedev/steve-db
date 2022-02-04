use crate::data::{DataType, DataValue, Field, Identifier, PrimaryKey, QueryField, Record};
use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

/// Represents a user within the database.
#[derive(Clone, Debug, PartialEq)]
pub struct Role {
    /// The role's name.
    name: String,

    /// The role's password, hashed.
    password: Vec<u8>,

    /// Indicates that the user should bypass all permission-checks.
    is_superuser: bool,
}

impl Role {
    pub fn create(name: String, password: Vec<u8>) -> Self {
        Self {
            name,
            password,
            is_superuser: false,
        }
    }

    pub fn create_superuser(name: String, password: Vec<u8>) -> Self {
        Self {
            name,
            password,
            is_superuser: true,
        }
    }

    /// Retrieve the role's
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn password(&self) -> &[u8] {
        &self.password
    }

    pub fn set_password(&mut self, password: Vec<u8>) {
        self.password = password;
    }

    pub fn is_superuser(&self) -> bool {
        self.is_superuser
    }

    pub fn set_is_superuser(&mut self, is_superuser: bool) {
        self.is_superuser = is_superuser;
    }
}

impl Role {
    pub fn get_pseudo_table(&self) -> (Vec<QueryField>, Vec<(Option<PrimaryKey>, Record)>) {
        let fields = vec![
            QueryField::new(Identifier::Simple("Field".to_string()), DataType::Char(250)),
            QueryField::new(Identifier::Simple("Value".to_string()), DataType::Char(250)),
        ];

        let records = vec![
            (
                None,
                vec![
                    DataValue::String("Name".to_string()),
                    DataValue::String(self.name().to_string()),
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Superuser".to_string()),
                    DataValue::String(self.is_superuser().to_string()),
                ],
            ),
            (
                None,
                vec![DataValue::String("Created".to_string()), DataValue::Null],
            ),
            (
                None,
                vec![DataValue::String("Updated".to_string()), DataValue::Null],
            ),
        ];

        (fields, records)
    }
}

impl Serializable for Role {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.password.serialize_len()
            + self.is_superuser.serialize_len()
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
            .put(&self.is_superuser)?
            .cursor())
    }
}

impl Deserializable for Role {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            password: reader.read()?,
            is_superuser: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.password)?
            .read_into(&mut self.is_superuser)?;
        Ok(())
    }
}
