use super::UniversalRecordIterator;
use crate::storage::{StorageReceiver, StorageRequest};

/// The `Processor` provides the virtual machine's stack and accumulator,
/// which are used when executing the process's instructions.
#[derive(Debug)]
pub struct Processor<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> {
    stack: Vec<UniversalRecordIterator<TStorageRequester>>,
    acc: Option<UniversalRecordIterator<TStorageRequester>>,
}

// TODO: Support registers, so values can be move not into the stack.
impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Processor<TStorageRequester>
{
    /// Create a new processor.
    pub fn new() -> Self {
        Self {
            stack: vec![],
            acc: None,
        }
    }

    /// Pushes the accumulator's value onto the stack, and resets the accumulator to `None`.
    pub fn push(mut self) -> Self {
        match self.acc {
            None => self,
            Some(acc) => {
                let mut stack = self.stack;
                stack.push(acc);
                Self { stack, acc: None }
            }
        }
    }

    /// Pops a value off the stack and puts it into the accumulator. If the stack is empty,
    /// then this resets the accumulator to `None`. Note that any value in the accumulator
    /// will be discarded.
    pub fn pop(mut self) -> Self {
        let mut stack = self.stack;
        let acc = stack.pop();
        Self { stack, acc }
    }

    /// Transfers the value from the accumulator into the given reference. If the
    /// accumulator is `None`, then so will `target`. Any value in `target` will
    /// be discarded.
    pub fn take(mut self, target: &mut Option<UniversalRecordIterator<TStorageRequester>>) -> Self {
        *target = self.acc;
        Self {
            stack: self.stack,
            acc: None,
        }
    }

    /// Transfers the provided value into the accumulator. Any value that may
    /// have existed on the accumulator will be erased.
    pub fn put(mut self, acc: impl Into<UniversalRecordIterator<TStorageRequester>>) -> Self {
        let stack = self.stack;
        Self {
            stack,
            acc: Some(acc.into()),
        }
    }

    /// Resets the accumulator to `None`.
    pub fn zero(mut self) -> Self {
        Self {
            stack: self.stack,
            acc: None,
        }
    }
}
