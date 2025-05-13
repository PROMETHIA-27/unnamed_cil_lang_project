use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

use variadics_please::all_tuples_with_size;

use super::memo::MemoKey;
use super::query::Query;
use super::{Database, Id, TypelessId};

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

pub type QueryCompute = Rc<dyn QueryFunction>;
pub type QueryCache = Rc<scc::HashMap<TypeId, QueryCompute>>;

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
