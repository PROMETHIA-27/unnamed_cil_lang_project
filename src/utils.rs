#[macro_export]
macro_rules! tri {
    ( $($stmts:stmt);* $(;)? ) => {
        (|| { $($stmts)* })()
    }
}

pub trait CloneErrorExt<T, E> {
    fn clone_err(self) -> Result<T, E>;
}

impl<'t, T, E: Clone> CloneErrorExt<&'t T, E> for Result<&'t T, &E> {
    fn clone_err(self) -> Result<&'t T, E> {
        self.map_err(Clone::clone)
    }
}

pub trait CloneResultExt<'r, T, E> {
    fn clone_err(self) -> Result<&'r T, E>;
}

impl<'r, T, E: Clone> CloneResultExt<'r, T, E> for &'r Result<T, E> {
    fn clone_err(self) -> Result<&'r T, E> {
        self.as_ref().clone_err()
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn try_block() {
        let x = tri! {
            if 2 < 1 {
                Err(1)?
            } else if 1 <= 2 {
                Err(2)?
            } else {
                Ok(())
            }
        };

        assert_eq!(x, Err(2));
    }
}
