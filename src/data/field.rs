use crate::data::{DataType, DataValue, QueryField};
use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

pub fn serialize_field_values(fields: &[Field], values: &[DataValue]) -> Option<Vec<u8>> {
    if fields.len() != values.len() {
        return None;
    }

    fields
        .iter()
        .zip(values.iter())
        .fold(Some(vec![]), |acc, (field, value)| match acc {
            None => None,
            Some(mut acc) => {
                if let Ok(mut buffer) = field.data_type().serialize_value(value) {
                    acc.append(&mut buffer);
                    Some(acc)
                } else {
                    None
                }
            }
        })
}

/// Use the provided fields to parse the provided values from the array. If a decoding error
/// occurs (which should not happen unless there is tampering) then the function returns
/// `None`. Otherwise, the function will parse any extant values from the array, and fill
/// any blank values with `DataValue::Null` to account for new columns being added to the
/// tuples. This avoids us having to process the entire data-set whenever new columns
/// are added to the relation.
pub fn deserialize_field_values(fields: &[QueryField], values: &[u8]) -> Option<Vec<DataValue>> {
    fields
        .iter()
        .fold(Some((vec![], 0usize)), |acc, field| match acc {
            None => None,
            Some((mut vec, offset)) => {
                let value = field
                    .data_type()
                    .deserialize_value(values.get(offset..)?)
                    .ok()
                    .unwrap_or(DataValue::Null);
                let serial_len = field.data_type().serialize_value(&value).unwrap().len();
                vec.push(value);
                Some((vec, offset + serial_len))
            }
        })
        .map(|(x, _)| x)
}

/// Describes field metadata for the application.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    name: String,
    data_type: DataType,
}

impl Field {
    pub fn create(name: String, data_type: DataType) -> Self {
        Self { name, data_type }
    }
}

impl Field {
    pub fn name(&self) -> &str {
        self.name.as_ref()
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn data_type(&self) -> DataType {
        self.data_type
    }

    // pub fn set_data_type(&mut self, data_type: DataType) {
    //     self.data_type = data_type
    // }
}

impl Serializable for Field {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len() + self.data_type.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer).unwrap();
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.name)?
            .put(&self.data_type)?
            .cursor())
    }
}

impl Deserializable for Field {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            data_type: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.data_type)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serdes() {
        let md = Field {
            name: String::from("Test field name"),
            data_type: DataType::Integer,
        };

        let serialized = md.serialize();
        let deserialized = Field::deserialize(&serialized);

        assert_eq!(deserialized, Ok(md));
    }
}
