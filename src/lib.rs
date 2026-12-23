//! Fjell reader, store and collection contracts with a verified copy operation.
#![forbid(unsafe_code)]

use fjell_types::{Error, Item, Key, Result};
/// Readers may perform I/O. The mutable borrow also supports transaction-scoped clients.
pub trait Reader {
    fn get(&mut self, key: &Key) -> Result<Option<Item>>;
}

impl<R: Reader + ?Sized> Reader for &mut R {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        (**self).get(key)
    }
}

pub trait Collection: Store {
    /// List direct children in token order. Pass None to list primary items only.
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>>;
}

pub trait Store: Reader {
    fn create(&mut self, item: &Item) -> Result<()>;
    /// Conditional full replacement. Key changes are never updates.
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()>;
    /// Conditional hard delete. There is no cascade.
    fn remove(&mut self, expected: &Item) -> Result<()>;
}

impl<S: Store + ?Sized> Store for &mut S {
    fn create(&mut self, item: &Item) -> Result<()> {
        (**self).create(item)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        (**self).replace(expected, replacement)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        (**self).remove(expected)
    }
}

/// Copy a complete item, verify both sides and retain the original.
/// Returns false for an identical retry. Requires authoritative reads.
pub fn copy_verified(
    source: &mut dyn Reader,
    destination: &mut dyn Store,
    key: &Key,
) -> Result<bool> {
    let original = source.get(key)?.ok_or(Error::Conflict)?;
    if original.key() != key {
        return Err(Error::Conflict);
    }
    let created = match destination.create(&original) {
        Ok(()) => true,
        Err(Error::Duplicate) => false,
        Err(e) => return Err(e),
    };
    if destination.get(key)?.as_ref() != Some(&original)
        || source.get(key)?.as_ref() != Some(&original)
    {
        return Err(Error::Conflict);
    }
    Ok(created)
}
