use crossbeam_queue::ArrayQueue;

pub struct Producer<T>(crossbeam_queue::ArrayQueue<T>);
pub struct Consumer<T>(rtrb::Consumer<T>);