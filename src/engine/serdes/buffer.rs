use crate::engine::serdes::{Deserializable, Serializable};
use std::ops::{Index, Range};

/// Allocate a variable-length buffer with a specific size.
pub fn create_buffer(len: usize) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(len);
    buffer.resize(len, 0);
    buffer
}

/// Safely acquire a buffer-slice with bounds-checking and a standard error message.
pub fn get_buffer(buffer: &[u8], range: Range<usize>) -> Result<&[u8], super::Error> {
    buffer.get(range).ok_or(super::Error::OutOfBounds)
}

/// Safely acquire a mutable buffer-slice with bounds-checking and a standard error message.
pub fn get_buffer_mut(buffer: &mut [u8], range: Range<usize>) -> Result<&mut [u8], super::Error> {
    buffer.get_mut(range).ok_or(super::Error::OutOfBounds)
}

/// Fills values into a buffer with an auto-incrementing cursor to track the insertion location.
pub struct Builder<'a> {
    cursor: usize,
    buffer: &'a mut [u8],
}

impl<'a> Builder<'a> {
    pub fn using(buffer: &'a mut [u8]) -> Self {
        Self { buffer, cursor: 0 }
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn put<T: Serializable>(&mut self, element: &T) -> Result<&mut Self, super::Error> {
        self.cursor += element.serialize_into(get_buffer_mut(
            &mut self.buffer,
            self.cursor..self.cursor + element.serialize_len(),
        )?)?;
        Ok(self)
    }
}

/// Read values from a buffer with an auto-incrementing cursor to track the read location.
pub struct Reader<'a> {
    cursor: usize,
    buffer: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn using(buffer: &'a [u8]) -> Self {
        Self { buffer, cursor: 0 }
    }

    pub fn read_into<T: Deserializable + Serializable>(
        &mut self,
        target: &mut T,
    ) -> Result<&mut Self, super::Error> {
        let len = target.serialize_len();
        target.deserialize_from(get_buffer(self.buffer, self.cursor..len)?)?;
        self.cursor += len;
        Ok(self)
    }

    pub fn read<T: Deserializable + Serializable>(&mut self) -> Result<T, super::Error> {
        let t = T::deserialize(&self.buffer[self.cursor..])?;
        self.cursor += t.serialize_len();
        Ok(t)
    }
}
