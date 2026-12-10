use rtrb::{Consumer, Producer, PushError, RingBuffer};

pub struct SimpleConsumer<T>(Consumer<T>);
impl<T> SimpleConsumer<T> {
    fn new(rx: Consumer<T>) -> Self {
        Self(rx)
    }

    /// Retrieve an item from the buffer.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop().ok()
    }

    /// Yield up to n items (fewer if <= n items are present). Zero allocation.
    #[inline]
    pub fn pop_limit(&mut self, n: usize) -> impl Iterator<Item = T> + '_ {
        let n = self.0.slots().min(n);
        self.0.read_chunk(n).expect("n <= slots").into_iter()
    }

    /// Strict and generally unrecommended, returns none unless atleast n items are available.
    #[inline]
    pub fn pop_exact(&mut self, n: usize) -> Option<impl Iterator<Item = T> + '_> {
        self.0.read_chunk(n).ok().map(|chunk| chunk.into_iter())
    }
}

pub struct SimpleProducer<T>(Producer<T>);
impl<T> SimpleProducer<T> {
    fn new(tx: Producer<T>) -> Self {
        Self(tx)
    }

    /// Push the item into the buffer, in the event the buffer if full,
    /// logs a warning and returns the item.
    #[inline]
    pub fn push(&mut self, item: T) -> Result<(), T> {
        self.0.push(item).map_err(|PushError::Full(v)| {eprintln!("ring buffer is full"); v})
    }
}

pub fn bounded<T>(capacity: usize) -> (SimpleProducer<T>, SimpleConsumer<T>) {
    let (tx, rx) = RingBuffer::new(capacity);
    (SimpleProducer::new(tx), SimpleConsumer::new(rx))
}