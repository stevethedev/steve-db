use super::serdes_error::Error;

/// Interface allows for more generic function signatures.
pub trait Deserializable: Sized {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error>;

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

/// Macro rules to make it easier to propagate serialization across multiple types.
macro_rules! impl_deserializable {
    ($t:ty) => {
        impl Deserializable for $t {
            fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
                buffer
                    .get(0..std::mem::size_of::<$t>())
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

/// Serialize boolean values as single-bytes.
impl Deserializable for bool {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        u8::deserialize(buffer).and_then(|byte| match byte {
            0b1 | 0b0 => Ok(byte == 0b1),
            _ => Err(Error::InvalidData),
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

impl Deserializable for usize {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let num = u64::deserialize(buffer)?;
        usize::try_from(num).map_err(|_| Error::ConversionError)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

impl Deserializable for isize {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let num = i64::deserialize(buffer)?;
        isize::try_from(num).map_err(|_| Error::ConversionError)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

/// Deserialize fixed-length arrays.
impl<T, const S: usize> Deserializable for [T; S]
where
    T: Deserializable + Sized,
{
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        // Forces Rust to accept the type I've given it, here. If there
        // aren't enough values to fill it, then this will be discarded
        // and the function will return the Error type.
        let mut target: [T; S] = unsafe {
            // Allocates an uninstantiated block of memory with the promise
            // that it will be instantiated later.
            let temp: [std::mem::MaybeUninit<T>; S] = std::mem::MaybeUninit::uninit().assume_init();

            // Abuses pointers to coerce the compiler into recognizing the
            // uninstantiated blocks as "real" types.
            temp.as_ptr().cast::<[T; S]>().read()
        };

        target.deserialize_from(buffer)?;

        Ok(target)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        let t_size: usize = std::mem::size_of::<T>();
        if self.len() != S || buffer.len() != t_size * S {
            return Err(Error::OutOfBounds);
        }

        (0..S)
            .map(|index| {
                let start = t_size * index;
                let end = start + t_size;
                self[index].deserialize_from(&buffer[start..end])
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(())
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
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        const U_SIZE: usize = std::mem::size_of::<usize>();

        let num_elements = usize::deserialize(&buffer.get(0..U_SIZE).ok_or(Error::OutOfBounds)?)?;
        let element_size =
            usize::deserialize(&buffer.get(U_SIZE..2 * U_SIZE).ok_or(Error::OutOfBounds)?)?;

        if element_size != std::mem::size_of::<T>() {
            return Err(Error::InvalidData);
        }

        let data_buffer = buffer
            .get(2 * U_SIZE..(2 * U_SIZE + num_elements * element_size))
            .ok_or(Error::OutOfBounds)?;

        (0..num_elements)
            .map(|index| {
                T::deserialize(&data_buffer[(element_size * index)..(element_size * (index + 1))])
            })
            .collect()
    }
}

/// Deserializes a UTF-8 String into either a valid string or an error. If
/// lossy-conversions are acceptable, then `Vec<u8>::deserialize` returns
/// the string's buffer.
impl Deserializable for String {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        String::from_utf8(Vec::<u8>::deserialize(buffer)?).map_err(|_| Error::InvalidData)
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
    fn deserialize_i32() {
        let deserialized = i32::deserialize(&[0xEF, 0xBE, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xBEEF));
    }

    #[test]
    fn deserialize_usize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEADBEEF));
    }

    #[test]
    fn deserialize_isize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEADBEEF));
    }

    #[test]
    fn deserialize_vec_u32() {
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
    fn deserialize_string() {
        let deserialized = String::deserialize(&[
            12, 0, 0, 0, 0, 0, 0, 0, // -
            1, 0, 0, 0, 0, 0, 0, 0, // -
            72, 101, 108, 108, 111, 44, 32, 119, 111, 114, 108, 100, // "Hello, world"
        ]);
        assert_eq!(deserialized, Ok(String::from("Hello, world")));
    }

    #[test]
    fn serialize_fixed_array_u32() {
        let deserialized: Result<[u32; 3], _> = Deserializable::deserialize(&[
            0xEF, 0xBE, 0xAD, 0xDE, // First element
            0xAD, 0xDE, 0xEF, 0xBE, // Second element
            0x78, 0x56, 0x34, 0x12, // Third element
        ]);

        assert_eq!(deserialized, Ok([0xDEADBEEFu32, 0xBEEFDEAD, 0x12345678]));
    }
}
