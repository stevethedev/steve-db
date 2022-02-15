use crate::serdes::{buffer::get_buffer, error::Error, BufReader, Serializable};

/// Interface allows for more generic function signatures.
pub trait Deserializable: Sized + Serializable {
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
                get_buffer(buffer, 0..std::mem::size_of::<$t>())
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
impl_deserializable!(i128);
impl_deserializable!(u128);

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
        Self::try_from(num).map_err(|_| Error::Conversion)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

impl Deserializable for isize {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let num = i64::deserialize(buffer)?;
        Self::try_from(num).map_err(|_| Error::Conversion)
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        *self = Self::deserialize(buffer)?;
        Ok(())
    }
}

impl Deserializable for char {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        u32::deserialize(buffer).and_then(|x| std::char::from_u32(x).ok_or(Error::Conversion))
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
        let mut reader = BufReader::using(buffer);
        for item in self.iter_mut().take(S) {
            *item = reader.read()?;
        }
        Ok(())
    }
}

/// Deserialize variable-length vectors.
///
/// +--------------------------+---------------+----------------+-----+
/// | number of elements (u64) | first element | second element | ... |
/// +--------------------------+---------------+----------------+-----+
impl<T> Deserializable for Vec<T>
where
    T: Deserializable,
{
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        let len: usize = reader.read()?;
        (0..len).map(|_| reader.read()).collect()
    }
}

/// Deserializes a UTF-8 String into either a valid string or an error. If
/// lossy-conversions are acceptable, then `Vec<u8>::deserialize` returns
/// the string's buffer.
impl Deserializable for String {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        Self::from_utf8(Vec::<u8>::deserialize(buffer)?).map_err(|_| Error::InvalidData)
    }
}

impl<T> Deserializable for Option<T>
where
    T: Deserializable,
{
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(if reader.read()? {
            Some(reader.read::<T>()?)
        } else {
            None
        })
    }
}

impl<T, U> Deserializable for (T, U)
where
    T: Deserializable,
    U: Deserializable,
{
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut buffer = BufReader::using(buffer);
        Ok((buffer.read()?, buffer.read()?))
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
        assert_eq!(deserialized, Ok(0xDEAD_BEEF));
    }

    #[test]
    fn deserialize_i32() {
        let deserialized = i32::deserialize(&[0xEF, 0xBE, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xBEEF));
    }

    #[test]
    fn deserialize_usize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEAD_BEEF));
    }

    #[test]
    fn deserialize_isize() {
        let deserialized = usize::deserialize(&[0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(deserialized, Ok(0xDEAD_BEEF));
    }

    #[test]
    fn deserialize_vec_u32() {
        let deserialized = Vec::<u32>::deserialize(&[
            0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Number of elements
            0xEF, 0xBE, 0xAD, 0xDE, // First element
            0xAD, 0xDE, 0xEF, 0xBE, // Second element
            0x78, 0x56, 0x34, 0x12, // Third element
        ]);

        assert_eq!(
            deserialized,
            Ok(vec![0xDEAD_BEEF_u32, 0xBEEF_DEAD_u32, 0x1234_5678_u32,])
        );
    }

    #[test]
    fn deserialize_string() {
        let deserialized = String::deserialize(&[
            12, 0, 0, 0, 0, 0, 0, 0, // -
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

        assert_eq!(
            deserialized,
            Ok([0xDEAD_BEEF_u32, 0xBEEF_DEAD, 0x1234_5678])
        );
    }
}
