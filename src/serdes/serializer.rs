use crate::serdes::{buffer::get_buffer_mut, create_buffer, BufBuilder, Error};

/// Interface allows for more generic function signatures.
pub trait Serializable: Sized {
    fn serialize_len(&self) -> usize;

    fn serialize(&self) -> Vec<u8>;

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error>;
}

/// Macro rules to make it easier to propagate serialization across multiple types.
macro_rules! impl_serializable {
    ($t:ty) => {
        impl Serializable for $t {
            fn serialize_len(&self) -> usize {
                std::mem::size_of::<$t>()
            }

            fn serialize(&self) -> Vec<u8> {
                self.to_le_bytes().to_vec()
            }

            fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
                get_buffer_mut(target, 0..self.serialize_len()).map(|buf| {
                    let slice = self.to_le_bytes();
                    buf.copy_from_slice(&slice);
                    slice.len()
                })
            }
        }
    };
}

impl_serializable!(u8);
impl_serializable!(i8);
impl_serializable!(u16);
impl_serializable!(i16);
impl_serializable!(u32);
impl_serializable!(i32);
impl_serializable!(u64);
impl_serializable!(i64);
impl_serializable!(i128);
impl_serializable!(u128);

/// Serialize boolean values as single-bytes.
impl Serializable for bool {
    fn serialize_len(&self) -> usize {
        std::mem::size_of::<u8>()
    }

    fn serialize(&self) -> Vec<u8> {
        let byte = if *self { 1u8 } else { 0u8 };
        byte.serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let byte = if *self { 1u8 } else { 0u8 };
        byte.serialize_into(target)
    }
}

impl Serializable for usize {
    fn serialize_len(&self) -> usize {
        std::mem::size_of::<u64>()
    }

    fn serialize(&self) -> Vec<u8> {
        (*self as u64).serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        (*self as u64).serialize_into(target)
    }
}

impl Serializable for isize {
    fn serialize_len(&self) -> usize {
        std::mem::size_of::<i64>()
    }

    fn serialize(&self) -> Vec<u8> {
        (*self as i64).serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        (*self as i64).serialize_into(target)
    }
}

/// Serialize fixed-length arrays without any checks. It is the job of
/// the deserializing code to make sure this works.
impl<T, const T_COUNT: usize> Serializable for [T; T_COUNT]
where
    T: Serializable,
{
    fn serialize_len(&self) -> usize {
        self.iter()
            .fold(0, |size, item| size + item.serialize_len())
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("Buffer should be exactly the right size");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let mut builder = BufBuilder::using(target);

        for item in self.iter() {
            builder.put(item)?;
        }

        Ok(builder.cursor())
    }
}

/// Serialize variable-length vectors with a prefixed length, then the
/// size of the values being serialized, followed by the buffer of
/// values being serialized.
///
/// +--------------------------+---------------+----------------+-----+
/// | number of elements (u64) | first element | second element | ... |
/// +--------------------------+---------------+----------------+-----+
impl<T> Serializable for &[T]
where
    T: Serializable + Sized,
{
    fn serialize_len(&self) -> usize {
        self.len().serialize_len()
            + self
                .iter()
                .fold(0, |size, item| size + item.serialize_len())
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("Buffer should be exactly the right size");

        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let mut builder = BufBuilder::using(target);
        builder.put(&self.len())?;

        for item in self.iter() {
            builder.put(item)?;
        }

        Ok(builder.cursor())
    }
}

impl<T> Serializable for Vec<T>
where
    T: Serializable,
{
    fn serialize_len(&self) -> usize {
        self.as_slice().serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        self.as_slice().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_slice().serialize_into(target)
    }
}

impl Serializable for &str {
    fn serialize_len(&self) -> usize {
        self.as_bytes().serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        self.as_bytes().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_bytes().serialize_into(target)
    }
}

impl Serializable for String {
    fn serialize_len(&self) -> usize {
        self.as_bytes().serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        self.as_bytes().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_bytes().serialize_into(target)
    }
}

impl<T> Serializable for Option<T>
where
    T: Serializable,
{
    fn serialize_len(&self) -> usize {
        1 + match self {
            Some(value) => value.serialize_len(),
            None => 0,
        }
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("Buffer should be exactly the right size");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let mut builder = BufBuilder::using(target);

        match self {
            Some(value) => builder.put(&true)?.put(value)?,
            None => builder.put(&false)?,
        };

        Ok(builder.cursor())
    }
}

impl<T, U> Serializable for (T, U)
where
    T: Serializable,
    U: Serializable,
{
    fn serialize_len(&self) -> usize {
        self.0.serialize_len() + self.1.serialize_len()
    }
    fn serialize(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self.serialize_len()];
        self.serialize_into(&mut buffer)
            .expect("Exact sized buffer");
        buffer
    }
    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.0)?
            .put(&self.1)?
            .cursor())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_bool() {
        let true_serialized = true.serialize();
        let false_serialized = false.serialize();

        assert_eq!(true_serialized, vec![0x01]);
        assert_eq!(false_serialized, vec![0x00]);
    }

    #[test]
    fn serialize_u32() {
        const INITIAL: u32 = 0xDEADBEEF;
        let serialized = INITIAL.serialize();

        assert_eq!(serialized, vec![0xEF, 0xBE, 0xAD, 0xDE]);
    }

    #[test]
    fn serialize_i32() {
        const INITIAL: i32 = 0x0000BEEF;
        let serialized = INITIAL.serialize();

        assert_eq!(serialized, vec![0xEF, 0xBE, 0x00, 0x00]);
    }

    #[test]
    fn serialize_usize() {
        const INITIAL: usize = 0xDEADBEEF;
        let serialized = INITIAL.serialize();

        assert_eq!(
            serialized,
            vec![0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn serialize_isize() {
        const INITIAL: isize = 0xDEADBEEF;
        let serialized = INITIAL.serialize();

        assert_eq!(
            serialized,
            vec![0xEF, 0xBE, 0xAD, 0xDE, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn serialize_vec_u32() {
        let initial: Vec<u32> = vec![0xDEADBEEF, 0xBEEFDEAD, 0x12345678];
        let serialized = initial.serialize();

        assert_eq!(
            serialized,
            vec![
                0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Number of elements
                0xEF, 0xBE, 0xAD, 0xDE, // First element
                0xAD, 0xDE, 0xEF, 0xBE, // Second element
                0x78, 0x56, 0x34, 0x12, // Third element
            ]
        );
    }

    #[test]
    fn serialize_string() {
        let serialized = String::from("Hello, world").serialize();
        assert_eq!(
            serialized,
            vec![
                12, 0, 0, 0, 0, 0, 0, 0, // -
                72, 101, 108, 108, 111, 44, 32, 119, 111, 114, 108, 100, // "Hello, world"
            ]
        );
    }

    #[test]
    fn serialize_fixed_array_u32() {
        const INITIAL: [u32; 3] = [0xDEADBEEF, 0xBEEFDEAD, 0x12345678];
        let serialized = INITIAL.serialize();

        assert_eq!(
            serialized,
            vec![
                0xEF, 0xBE, 0xAD, 0xDE, // First element
                0xAD, 0xDE, 0xEF, 0xBE, // Second element
                0x78, 0x56, 0x34, 0x12, // Third element
            ]
        );
    }
}
