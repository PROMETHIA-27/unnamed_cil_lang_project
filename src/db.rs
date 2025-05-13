#![allow(unused)]

use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

use variadics_please::all_tuples_with_size;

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
        &self.tables.get_typed_table_ref::<T>().rows[id.index()]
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
        table.rows.push(value);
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
        *table.rows.get_mut(id.index()).unwrap() = value;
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

pub struct Query<'db> {
    db: &'db mut Database,
    memo_key: MemoKey,
}

impl<'db> Query<'db> {
    #[inline]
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
        self.db.query(query, args)
    }

    #[inline]
    pub fn get<T: 'static>(&self, id: Id<T>) -> &T {
        self.db.get(id)
    }

    fn finish<T: 'static>(mut self, value: T) -> Id<T> {
        if let Some(id) = self.db.memo.read(&self.memo_key, |_, v| *v) {
            let table = self.db.tables.get_typed_table::<T>();
            *table.rows.get_mut(id.index()).unwrap() = value;
            self.memo_key.arguments.clear();
            self.db.typeless_id_vec_pool.push(self.memo_key.arguments);
            id.typed().unwrap()
        } else {
            let id = self.db.insert(value, &self.memo_key.arguments[..]);
            self.db.rev_memo.upsert(id.typeless(), self.memo_key.query);
            assert!(self.db.memo.insert(self.memo_key, id.typeless()).is_ok());
            id
        }
    }
}

#[derive(Hash, PartialEq, Eq)]
struct MemoKey {
    query: TypeId,
    // TODO: This could be a smallvec (or equivalent)
    arguments: Vec<TypelessId>,
}

struct Memoized {
    id: TypelessId,
    revision: Revision,
}

type QueryCompute = Rc<dyn QueryFunction>;
type QueryCache = Rc<scc::HashMap<TypeId, QueryCompute>>;

#[derive(Default)]
struct Tables {
    tables: boxcar::Vec<Box<dyn DynTable>>,
    ty_map: RefCell<HashMap<TypeId, usize>>,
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
    fn get_typed_table_ref<T: 'static>(&self) -> &Table<T> {
        let table = &self[TypeId::of::<T>()];
        (table as &dyn Any).downcast_ref::<Table<T>>().unwrap()
    }

    fn get_typed_table<T: 'static>(&mut self) -> &mut Table<T> {
        let table = &mut self[TypeId::of::<T>()];
        (table as &mut dyn Any).downcast_mut::<Table<T>>().unwrap()
    }
}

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

struct Table<T> {
    rows: Vec<T>,
    dependencies: Vec<Dependencies>,
    revision: Vec<Revision>,
}

impl<T> Table<T> {
    fn new() -> Table<T> {
        Table {
            rows: vec![],
            dependencies: vec![],
            revision: vec![],
        }
    }
}

trait DynTable: Any {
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
struct Dependencies(Vec<TypelessId>);

impl Dependencies {
    fn new() -> Self {
        Dependencies(vec![])
    }
}

#[derive(Clone, Copy)]
struct Revision {
    // the last time this item changed
    last_changed: u32,
    // the last time we verified that this item is up-to-date
    last_verified: u32,
}

impl Revision {
    fn new(revision: u32) -> Self {
        Self {
            last_changed: revision,
            last_verified: revision,
        }
    }
}

pub struct QueryBox<T, F> {
    f: F,
    _phantom: PhantomData<fn(T)>,
}

pub trait QueryFunction {
    fn invoke(&self, db: &mut Database, args: &[TypelessId]) -> TypelessId;
}

pub trait IntoQueryBox<T> {
    type Query: QueryFunction;
    type ArgIds;
    type TypelessArgs;
    type Result;

    fn strip_args(args: Self::ArgIds) -> Self::TypelessArgs;

    fn into_query(self) -> Self::Query;
}

macro_rules! typed_ids {
    ($index:expr, $db:expr, $arguments:expr,) => {};

    ($index:expr, $db:expr, $arguments:expr, $T:ident, $id:ident, $($restT:ident, $restt:ident,)*) => {
        let $id = $arguments[$index].typed::<$T>().unwrap();
        typed_ids!($index + 1, $db, $arguments, $($restT, $restt,)*);
    };
}

macro_rules! impl_query_function {
    ( $N:expr, $(($T:ident, $id:ident, $t:ident)),* ) => {
        impl<$($T,)* R, F> QueryFunction for QueryBox<($($T,)*), F>
        where
            $(
                $T: 'static,
            )*
            R: 'static,
            F: IntoQueryBox<($($T,)*)>,
            F: Fn(&mut Query, $(Id<$T>,)*) -> R + 'static
        {
            fn invoke(&self, db: &mut Database, args: &[TypelessId]) -> TypelessId {
                let mut arguments = db.typeless_id_vec_pool.pop().unwrap_or_default();
                arguments.extend_from_slice(args);

                typed_ids!(0, db, arguments, $($T, $id,)*);

                let memo_key = MemoKey {
                    query: TypeId::of::<F>(),
                    arguments,
                };
                let mut query = Query { db, memo_key };

                let value = (self.f)(&mut query, $($id),*);

                query.finish(value).typeless()
            }
        }

        impl<F, $($T,)* R> IntoQueryBox<($($T,)*)> for F
        where
            $(
                $T: 'static,
            )*
            R: 'static,
            F: Fn(&mut Query, $(Id<$T>,)*) -> R + 'static,
        {
            type Query = QueryBox<($($T,)*), F>;
            type ArgIds = ($(Id<$T>,)*);
            type TypelessArgs = [TypelessId; $N];
            type Result = R;

            fn strip_args(($($id,)*): Self::ArgIds) -> Self::TypelessArgs {
                [$($id.typeless(),)*]
            }

            fn into_query(self) -> Self::Query {
                QueryBox {
                    f: self,
                    _phantom: PhantomData,
                }
            }
        }
    };
}

all_tuples_with_size!(impl_query_function, 0, 15, T, id, t);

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
}
