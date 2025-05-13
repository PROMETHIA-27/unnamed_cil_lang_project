use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell, UnsafeCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

use variadics_please::all_tuples_with_size;

use super::TypelessId;

#[derive(Default)]
pub struct Tables {
    pub tables: boxcar::Vec<Box<dyn DynTable>>,
    pub ty_map: RefCell<HashMap<TypeId, usize>>,
}

impl Index<TypeId> for Tables {
    type Output = dyn DynTable;

    fn index(&self, index: TypeId) -> &Self::Output {
        let index = self.ty_map.borrow()[&index];
        &*self.tables[index]
    }
}

impl IndexMut<TypeId> for Tables {
    fn index_mut(&mut self, index: TypeId) -> &mut Self::Output {
        let index = self.ty_map.borrow()[&index];
        &mut **self.tables.get_mut(index).unwrap()
    }
}

impl Tables {
    pub fn get_typed_table_ref<T: 'static>(&self) -> &Table<T> {
        let table = &self[TypeId::of::<T>()];
        (table as &dyn Any).downcast_ref::<Table<T>>().unwrap()
    }

    pub fn get_typed_table<T: 'static>(&mut self) -> &mut Table<T> {
        let table = &mut self[TypeId::of::<T>()];
        (table as &mut dyn Any).downcast_mut::<Table<T>>().unwrap()
    }
}

pub struct Table<T> {
    pub rows: Vec<UnsafeCell<T>>,
    pub dependencies: Vec<Dependencies>,
    pub revision: Vec<Revision>,
}

impl<T> Table<T> {
    pub fn new() -> Table<T> {
        Table {
            rows: vec![],
            dependencies: vec![],
            revision: vec![],
        }
    }
}

pub trait DynTable: Any {
    fn dependencies_ref(&self) -> &Vec<Dependencies>;

    fn revision_ref(&self) -> &Vec<Revision>;
}

impl<T: 'static> DynTable for Table<T> {
    fn dependencies_ref(&self) -> &Vec<Dependencies> {
        &self.dependencies
    }

    fn revision_ref(&self) -> &Vec<Revision> {
        &self.revision
    }
}

// TODO: this could be a Vec type that doesn't allocate for small counts (e.g. smallvec)
pub struct Dependencies(pub Vec<TypelessId>);

impl Dependencies {
    fn new() -> Self {
        Dependencies(vec![])
    }
}

#[derive(Clone, Copy)]
pub struct Revision {
    // the last time this item changed
    pub last_changed: u32,
    // the last time we verified that this item is up-to-date
    pub last_verified: u32,
}

impl Revision {
    pub fn new(revision: u32) -> Self {
        Self {
            last_changed: revision,
            last_verified: revision,
        }
    }
}
