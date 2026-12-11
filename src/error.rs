use core::fmt;

/// The queue was full. Contains the item that couldn't be pushed.
pub struct Full<T>(pub T);
impl<T> Full<T> {
    pub fn into_inner(self) -> T { self.0 }
}
// Manual impls so that `.unwrap()` / `?` work even when `T: !Debug`.
impl<T> fmt::Debug for Full<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("Full(..)") }
}
impl<T> fmt::Display for Full<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("queue is full") }
}
impl<T> core::error::Error for Full<T> {}