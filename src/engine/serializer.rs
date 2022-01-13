use super::serdes_error::Error;

/// Interface allows for more generic function signatures.
pub trait Serializable: Sized {
    fn serialize(&self) -> Vec<u8>;

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error>;
}

/// Macro rules to make it easier to propagate serialization across multiple types.
macro_rules! impl_serializable {
    ($t:ty) => {
        impl Serializable for $t {
            fn serialize(&self) -> Vec<u8> {
                self.to_le_bytes().to_vec()
            }

            fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
                target
                    .get_mut(0..std::mem::size_of::<$t>())
                    .ok_or(Error::OutOfBounds)
                    .map(|buf| {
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

/// Serialize boolean values as single-bytes.
impl Serializable for bool {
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
    fn serialize(&self) -> Vec<u8> {
        (*self as u64).serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        (*self as u64).serialize_into(target)
    }
}

impl Serializable for isize {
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
    fn serialize(&self) -> Vec<u8> {
        let t_size = std::mem::size_of::<T>();
        let buf_capacity = t_size * T_COUNT;

        let mut buffer = Vec::with_capacity(buf_capacity);
        buffer.resize(buf_capacity, 0);

        // This shouldn't ever panic because we just created a buffer that
        // was big enough.
        self.serialize_into(&mut buffer).unwrap();

        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let t_size = std::mem::size_of::<T>();
        let buf_capacity = t_size * T_COUNT;

        let buffer = target.get_mut(0..buf_capacity).ok_or(Error::OutOfBounds)?;

        self.iter().enumerate().for_each(|(index, item)| {
            let start = t_size * index;
            let end = start + t_size;

            buffer[start..end].copy_from_slice(&item.serialize());
        });

        Ok(buffer.len())
    }
}

/// Serialize variable-length vectors with a prefixed length, then the
/// size of the values being serialized, followed by the buffer of
/// values being serialized.
///
/// +--------------------------+-------------------------+----------+
/// | number of elements (u64) | size of 1 element (u64) | bytes... |
/// +--------------------------+-------------------------+----------+
impl<T> Serializable for &[T]
where
    T: Serializable + Sized,
{
    fn serialize(&self) -> Vec<u8> {
        const U_SIZE: usize = std::mem::size_of::<usize>();
        let t_size = std::mem::size_of::<T>();
        let t_count = self.len();
        let buf_capacity = t_size * t_count + 2 * U_SIZE;

        let mut buffer = Vec::with_capacity(buf_capacity);
        buffer.resize(buf_capacity, 0);

        self.serialize_into(&mut buffer).unwrap();

        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        const U_SIZE: usize = std::mem::size_of::<usize>();
        let t_size = std::mem::size_of::<T>();
        let t_count = self.len();
        let buf_capacity = t_size * t_count + 2 * U_SIZE;

        let mut buffer = target.get_mut(0..buf_capacity).ok_or(Error::OutOfBounds)?;

        buffer[0..U_SIZE].copy_from_slice(&t_count.serialize());
        buffer[U_SIZE..2 * U_SIZE].copy_from_slice(&t_size.serialize());
        self.iter().enumerate().for_each(|(index, item)| {
            let start = (t_size * index + 2 * U_SIZE);
            let end = start + t_size;
            buffer[start..end].copy_from_slice(&item.serialize());
        });

        Ok(buffer.len())
    }
}

impl<T> Serializable for Vec<T>
where
    T: Serializable,
{
    fn serialize(&self) -> Vec<u8> {
        self.as_slice().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_slice().serialize_into(target)
    }
}

impl Serializable for &str {
    fn serialize(&self) -> Vec<u8> {
        self.as_bytes().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_bytes().serialize_into(target)
    }
}

impl Serializable for String {
    fn serialize(&self) -> Vec<u8> {
        self.as_bytes().serialize()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        self.as_bytes().serialize_into(target)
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
                0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Size of each element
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
                1, 0, 0, 0, 0, 0, 0, 0, // -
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
