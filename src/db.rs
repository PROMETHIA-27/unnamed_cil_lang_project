#![allow(unused)]

use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Cell, Ref, RefCell, UnsafeCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;
use std::sync::{LazyLock, OnceLock};

use impls::{IntoQueryBox, QueryCache};
use memo::MemoKey;
use tables::{Dependencies, Revision, Table, Tables};
use variadics_please::all_tuples_with_size;

mod impls;
mod memo;
mod query;
mod tables;

pub use query::Query;

use crate::parsing::{Ast, Expr};

// TODO: Reuse allocations throughout the module, don't allocate every query for example
pub struct Database {
    // TODO: the hashing function for this could be something like AHash for performance
    tables: Tables,
    memo: scc::HashMap<MemoKey, TypelessId>,
    rev_memo: scc::HashMap<TypelessId, TypeId>,
    queue: VecDeque<TypelessId>,
    dependency_cache: Vec<TypelessId>,
    typeless_id_vec_pool: Vec<Vec<TypelessId>>,
    revision: u32,
    queries: QueryCache,
}

// TODO: unwraps into expects
impl Database {
    pub fn new() -> Self {
        Database {
            tables: Tables::default(),
            memo: scc::HashMap::default(),
            rev_memo: scc::HashMap::default(),
            queue: VecDeque::default(),
            dependency_cache: Vec::default(),
            typeless_id_vec_pool: Vec::default(),
            revision: 0,
            queries: QueryCache::default(),
        }
    }

    pub fn root<T: 'static>(&mut self, value: T) -> Id<T> {
        self.tables
            .ty_map
            .borrow_mut()
            .entry(TypeId::of::<T>())
            .or_insert_with(|| self.tables.tables.push(Box::new(Table::<T>::new())));
        self.insert(value, &[])
    }

    pub fn update<T: 'static>(&mut self, id: Id<T>, value: T) {
        self.revision += 1;
        self.update_internal(id.typeless(), value);
    }

    pub fn query<Q, A, const ARG_ARITY: usize>(
        &mut self,
        query: Q,
        args: Q::ArgIds,
    ) -> Id<Q::Result>
    where
        Q: 'static,
        A: 'static,
        Q: IntoQueryBox<A, TypelessArgs = [TypelessId; ARG_ARITY]>,
    {
        let qbox = match self
            .queries
            .read(&TypeId::of::<Q>(), |key, qbox| qbox.clone())
        {
            Some(qbox) => qbox,
            None => {
                self.queries
                    .insert(TypeId::of::<Q>(), Rc::new(query.into_query()))
                    .ok()
                    .unwrap();
                self.queries
                    .read(&TypeId::of::<Q>(), |k, v| v.clone())
                    .unwrap()
            }
        };

        let args = Q::strip_args(args);
        let mut arguments = self.typeless_id_vec_pool.pop().unwrap_or_default();
        arguments.extend_from_slice(&args);

        let mut memo_key = MemoKey {
            query: TypeId::of::<Q>(),
            arguments,
        };
        if let Some(value) = self.memo.read(&memo_key, |_, v| *v) {
            self.verify(value);
            memo_key.arguments.clear();
            self.typeless_id_vec_pool.push(memo_key.arguments);
            return value.typed().unwrap();
        }

        qbox.invoke(self, &args).typed().unwrap()
    }

    pub fn get<T: 'static>(&self, id: Id<T>) -> &T {
        // # SAFETY
        // we have an immutable reference to the DB, so this is valid (any borrows through the UnsafeCell borrow from the entire DB)
        unsafe { self.tables.get_typed_table_ref::<T>().rows[id.index()].as_ref_unchecked() }
    }

    pub fn get_mut<T: 'static>(&mut self, id: Id<T>) -> &mut T {
        self.tables.get_typed_table::<T>().rows[id.index()].get_mut()
    }

    pub fn get_disjoint<'db, Id: IdTuple>(&'db mut self, id: Id) -> Option<Id::Output<'db>> {
        id.borrow_mut(self)
    }

    fn insert<T: 'static>(&mut self, value: T, deps: &[TypelessId]) -> Id<T> {
        if !self.tables.ty_map.borrow().contains_key(&TypeId::of::<T>()) {
            let index = self.tables.tables.push(Box::new(Table::<T>::new()));
            self.tables
                .ty_map
                .borrow_mut()
                .insert(TypeId::of::<T>(), index);
        }

        let table = self.tables.get_typed_table::<T>();

        let index = u32::try_from(table.rows.len()).unwrap();
        table.rows.push(UnsafeCell::new(value));
        table.revision.push(Revision::new(self.revision));
        assert_eq!(table.revision.len() - 1, index as usize);
        table.dependencies.push(Dependencies(deps.to_vec()));
        assert_eq!(table.dependencies.len() - 1, index as usize);

        Id {
            index,
            _phantom: PhantomData,
        }
    }

    fn update_internal<T: 'static>(&mut self, id: TypelessId, value: T) {
        let table = self.tables.get_typed_table::<T>();
        *table.rows.get_mut(id.index()).unwrap() = UnsafeCell::new(value);
        *table.revision.get_mut(id.index()).unwrap() = Revision::new(self.revision);
    }

    fn verify(&mut self, id: TypelessId) {
        let mut queue = std::mem::take(&mut self.queue);

        self.collect_pending_updates(&mut queue, id);

        while let Some(id) = queue.pop_front() {
            let mut dep_cache = std::mem::take(&mut self.dependency_cache);
            dep_cache.extend_from_slice(&self.tables[id.type_id].dependencies_ref()[id.index()].0);

            let query_id = self.rev_memo.read(&id, |_, q| *q).unwrap();

            let queries = self.queries.clone();
            let id = queries
                .read(&query_id, |_, query| query.invoke(self, &dep_cache[..]))
                .unwrap();

            dep_cache.clear();
            self.dependency_cache = dep_cache;
        }

        self.queue = queue;
    }

    /// Returns whether this node needs an update
    // TODO: Refactor this recursive function into a manual stack-based iterative method
    fn collect_pending_updates(&self, queue: &mut VecDeque<TypelessId>, id: TypelessId) -> bool {
        // if verified this revision, early out
        // else, call recursively on dependencies.
        // if any dependency needed to update, then this needs to update.
        // if a dependency changed more recently than this changed, then this needs to update
        let revision = self.tables[id.type_id].revision_ref()[id.index()];
        if revision.last_verified == self.revision {
            return false;
        }

        let dependencies = &self.tables[id.type_id].dependencies_ref()[id.index()];
        let mut need_update = false;
        for &dependency in &dependencies.0 {
            need_update |= self.collect_pending_updates(queue, dependency);
            need_update |= self.tables[dependency.type_id].revision_ref()[dependency.index()]
                .last_changed
                > revision.last_changed;
        }

        if need_update {
            queue.push_back(id);
        }

        need_update
    }
}

pub struct Id<T> {
    index: u32,
    _phantom: PhantomData<T>,
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T: 'static> Id<T> {
    fn typeless(self) -> TypelessId {
        TypelessId {
            index: self.index,
            type_id: TypeId::of::<T>(),
        }
    }

    fn index(self) -> usize {
        usize::try_from(self.index).unwrap()
    }
}

impl<T1: 'static, T2: 'static> PartialEq<Id<T2>> for Id<T1> {
    fn eq(&self, other: &Id<T2>) -> bool {
        TypeId::of::<T1>() == TypeId::of::<T2>() && self.index == other.index
    }
}

impl<T: 'static> Eq for Id<T> {}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct TypelessId {
    index: u32,
    type_id: TypeId,
}

impl TypelessId {
    fn typed<T: 'static>(self) -> Option<Id<T>> {
        if self.type_id == TypeId::of::<T>() {
            Some(Id {
                index: self.index,
                _phantom: PhantomData,
            })
        } else {
            None
        }
    }

    fn index(self) -> usize {
        usize::try_from(self.index).unwrap()
    }
}

pub trait IdTuple: Sized {
    type Output<'db>;

    fn borrow_mut<'db>(self, db: &'db mut Database) -> Option<Self::Output<'db>>;
}

#[cfg(test)]
mod test {
    use crate::db::{Database, Id, Query};

    #[test]
    fn simple() {
        struct Source(&'static str);

        fn src_len(query: &mut Query, src: Id<Source>) -> (usize,) {
            (query.db.get(src).0.len(),)
        }

        let mut db = Database::new();

        let src = db.root(Source("foo"));
        let len_id = db.query(src_len, (src,));
        assert_eq!(db.get(len_id).0, 3);

        let len_id = db.query(src_len, (src,));
        assert_eq!(db.get(len_id).0, 3);

        db.update(src, Source("foobar"));
        let len_id = db.query(src_len, (src,));
        assert_eq!(db.get(len_id).0, 6);

        fn len_to_str(query: &mut Query, src: Id<Source>) -> String {
            let len = query.query(src_len, (src,));
            query.db.get(len).0.to_string()
        }

        let str_id = db.query(len_to_str, (src,));
        assert_eq!(db.get(str_id), "6");

        let goobed: &std::cell::Cell<bool> = Box::leak(Box::new(std::cell::Cell::new(true)));
        let goob = |query: &mut Query, _: Id<()>, _: Id<()>| {
            let opposite = !goobed.get();
            goobed.replace(opposite);
        };
        let unit = db.root(());

        db.query(goob, (unit, unit));
        db.query(goob, (unit, unit));

        assert!(!goobed.get());
    }

    #[test]
    fn disjoint_cant_overlap() {
        let mut db = Database::new();
        let n = db.root(12);
        assert!(db.get_disjoint((n, n)).is_none());
    }
}
