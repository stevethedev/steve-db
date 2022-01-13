#[derive(PartialEq, Debug)]
pub enum Error {
    OutOfBounds,
    InvalidData,
}

/// Interface allows for more generic function signatures.
pub trait Deserializable: Sized {
    fn deserialize(ser: &[u8]) -> Result<Self, Error>;
}

/// Macro rules to make it easier to propagate serialization across multiple types.
macro_rules! impl_deserializable {
    ($t:ty) => {
        impl Deserializable for $t {
            fn deserialize(ser: &[u8]) -> Result<Self, Error> {
                ser.get(0..std::mem::size_of::<$t>())
                    .ok_or(Error::OutOfBounds)
                    .map(|s| {
                        let mut buf = [0u8; std::mem::size_of::<$t>()];
                        buf.copy_from_slice(s);
                        buf
                    })
                    .map(|s| Self::from_le_bytes(s))
            }
        }
    };
}

impl_deserializable!(u8);
impl_deserializable!(i8);
impl_deserializable!(u16);
impl_deserializable!(i16);
impl_deserializable!(u32);
impl_deserializable!(i32);
impl_deserializable!(u64);
impl_deserializable!(i64);
impl_deserializable!(usize);
impl_deserializable!(isize);

/// Serialize boolean values as single-bytes.
impl Deserializable for bool {
    fn deserialize(ser: &[u8]) -> Result<Self, Error> {
        u8::deserialize(ser).and_then(|byte| match byte {
            0b1 | 0b0 => Ok(byte == 0b1),
            _ => Err(Error::InvalidData),
        })
    }
}

/// Deserialize variable-length vectors.
///
/// +--------------------------+-------------------------+----------+
/// | number of elements (u64) | size of 1 element (u64) | bytes... |
/// +--------------------------+-------------------------+----------+
impl<T> Deserializable for Vec<T>
where
    T: Deserializable,
{
    fn deserialize(ser: &[u8]) -> Result<Self, Error> {
        const U_SIZE: usize = std::mem::size_of::<usize>();

        let num_elements = usize::deserialize(&ser.get(0..U_SIZE).ok_or(Error::OutOfBounds)?)?;
        let element_size =
            usize::deserialize(&ser.get(U_SIZE..2 * U_SIZE).ok_or(Error::OutOfBounds)?)?;

        if element_size != std::mem::size_of::<T>() {
            return Err(Error::InvalidData);
        }

        let data_buffer = ser
            .get(2 * U_SIZE..(2 * U_SIZE + num_elements * element_size))
            .ok_or(Error::OutOfBounds)?;

        (0..num_elements)
            .map(|index| {
                T::deserialize(&data_buffer[(element_size * index)..(element_size * (index + 1))])
            })
            .collect()
    }
}

impl Deserializable for String {
    fn deserialize(ser: &[u8]) -> Result<Self, Error> {
        String::from_utf8(Vec::<u8>::deserialize(ser)?).map_err(|_| Error::InvalidData)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_bool() {
        let true_deserialized = bool::deserialize(&[0x01]);
        let false_deserialized = bool::deserialize(&[0x00]);

        assert_eq!(true_deserialized, Ok(true));
        assert_eq!(false_deserialized, Ok(false));
    }

    #[test]
    fn deserialize_u32() {
        let deserialized = u32::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE]);
        assert_eq!(deserialized, Ok(0xDEADBEEF));
    }

    #[test]
    fn serialize_i32() {
        let deserialized = i32::deserialize(&[0xEF, 0xBE, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xBEEF));
    }

    #[test]
    fn serialize_usize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEADBEEF));
    }

    #[test]
    fn serialize_isize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEADBEEF));
    }

    #[test]
    fn serialize_vec_u32() {
        let deserialized = Vec::<u32>::deserialize(&[
            0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Number of elements
            0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Size of each element
            0xEF, 0xBE, 0xAD, 0xDE, // First element
            0xAD, 0xDE, 0xEF, 0xBE, // Second element
            0x78, 0x56, 0x34, 0x12, // Third element
        ]);

        assert_eq!(
            deserialized,
            Ok(vec![0xDEADBEEFu32, 0xBEEFDEADu32, 0x12345678u32,])
        );
    }

    #[test]
    fn serialize_string() {
        let deserialized = String::deserialize(&[
            12, 0, 0, 0, 0, 0, 0, 0, // -
            1, 0, 0, 0, 0, 0, 0, 0, // -
            72, 101, 108, 108, 111, 44, 32, 119, 111, 114, 108, 100, // "Hello, world"
        ]);
        assert_eq!(deserialized, Ok(String::from("Hello, world")));
    }
}
