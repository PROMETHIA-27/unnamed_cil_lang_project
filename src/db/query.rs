use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell, UnsafeCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

use variadics_please::all_tuples_with_size;

use super::impls::IntoQueryBox;
use super::memo::MemoKey;
use super::{Database, Id, IdTuple, TypelessId};

pub struct Query<'db> {
    pub db: &'db mut Database,
    pub memo_key: MemoKey,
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

    pub fn get_disjoint<'q, Id: IdTuple>(&'q mut self, id: Id) -> Option<Id::Output<'q>> {
        id.borrow_mut(self.db)
    }

    /// # WARNING!!!
    /// Mutations via this method are not tracked. Thus any meaningful changes in state should
    /// not be performed using it, as a query recomputation will not take the changes into account
    /// and could lead to confusing bugs.
    ///
    /// An example of where this method is useful is in "idempotent" mutations; for example,
    /// getting an interned ID/string for a given value. This operation has the *potential* to mutate
    /// an intern store, but will always return the same ID for a given value, so it may as well be
    /// immutable.
    ///
    /// Gets a mutable reference to a value in the Database.
    #[inline]
    pub fn get_mut<T: 'static>(&mut self, id: Id<T>) -> &mut T {
        self.db.get_mut(id)
    }

    pub(super) fn finish<T: 'static>(mut self, value: T) -> Id<T> {
        if let Some(id) = self.db.memo.read(&self.memo_key, |_, v| *v) {
            let table = self.db.tables.get_typed_table::<T>();
            *table.rows.get_mut(id.index()).unwrap() = UnsafeCell::new(value);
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
