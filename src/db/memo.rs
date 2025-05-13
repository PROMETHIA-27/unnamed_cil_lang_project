use std::any::{Any, TypeId};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

use variadics_please::all_tuples_with_size;

use super::TypelessId;
use super::tables::Revision;

#[derive(Hash, PartialEq, Eq)]
pub struct MemoKey {
    pub query: TypeId,
    // TODO: This could be a smallvec (or equivalent)
    pub arguments: Vec<TypelessId>,
}

pub struct Memoized {
    id: TypelessId,
    revision: Revision,
}
