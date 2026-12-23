fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_core::{Reader, Store, copy_verified};
use fjell_types::{Error, Item, Key, Result};
#[derive(Default)]
struct Slot(Option<Item>);
impl Reader for Slot {
    fn get(&mut self, _: &Key) -> Result<Option<Item>> {
        Ok(self.0.clone())
    }
}
impl Store for Slot {
    fn create(&mut self, item: &Item) -> Result<()> {
        if self.0.is_some() {
            return Err(Error::Duplicate);
        }
        self.0 = Some(item.clone());
        Ok(())
    }
    fn replace(&mut self, _: &Item, _: &Item) -> Result<()> {
        panic!("must not replace")
    }
    fn remove(&mut self, _: &Item) -> Result<()> {
        panic!("must not remove")
    }
}
#[test]
fn copy_and_retry() -> Result<()> {
    let items = rows();
    let row = &items[2];
    let mut src = Slot(Some(row.clone()));
    let mut dest = Slot(None);
    let key = row.key();
    assert!(copy_verified(&mut src, &mut dest, key)?);
    assert!(!copy_verified(&mut src, &mut dest, key)?);
    dest.0 = Some(row.with_field("revision", 2.into())?);
    assert!(matches!(
        copy_verified(&mut src, &mut dest, key),
        Err(Error::Conflict)
    ));
    assert_eq!(src.0.as_ref(), Some(row));
    assert_eq!(dest.0.as_ref().unwrap().data()["revision"], 2);
    Ok(())
}
#[test]
fn missing_or_mismatch() {
    for value in [None, Some(rows()[0].clone())] {
        let mut dest = Slot(None);
        assert!(matches!(
            copy_verified(&mut Slot(value), &mut dest, rows()[2].key()),
            Err(Error::Conflict)
        ));
        assert!(dest.0.is_none());
    }
}
#[test]
fn source_changes_during_copy() {
    struct Once(Option<Item>);
    impl Reader for Once {
        fn get(&mut self, _: &Key) -> Result<Option<Item>> {
            Ok(self.0.take())
        }
    }
    let item = rows()[2].clone();
    let mut dest = Slot(None);
    assert!(matches!(
        copy_verified(&mut Once(Some(item.clone())), &mut dest, item.key()),
        Err(Error::Conflict)
    ));
    assert_eq!(dest.0, Some(item));
}
