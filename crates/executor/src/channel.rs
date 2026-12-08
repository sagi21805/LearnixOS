use alloc::boxed::Box;
use core::{
    alloc::Allocator,
    async_iter::AsyncIterator,
    pin::Pin,
    task::{Context, Poll},
};

use sync::spsc::{Consumer, Producer, SpscRingBuffer};

use crate::WakerSlot;

/// A ring buffer that an interrupt handler fills and one task drains.
///
/// The handler sends through the [`Sender`], which wakes the task. The
/// task reads the [`Receiver`] as an [`AsyncIterator`], so it sleeps
/// while the buffer is empty.
pub struct Channel<T: Copy> {
    buffer: SpscRingBuffer<T>,
    waker: WakerSlot,
}

impl<T: Copy> Channel<T> {
    /// A channel over `buf`, which it keeps for good.
    ///
    /// # Panics
    ///
    /// When the length of `buf` isn't a power of two.
    #[track_caller]
    pub fn new<A: Allocator + 'static>(buf: Box<[T], A>) -> Self {
        Self {
            buffer: SpscRingBuffer::new(buf),
            waker: WakerSlot::new(),
        }
    }

    /// The interrupt's half and the task's half.
    pub fn split(&mut self) -> (Sender<'_, T>, Receiver<'_, T>) {
        let (producer, consumer) = self.buffer.split();
        let waker = &self.waker;
        (Sender { producer, waker }, Receiver { consumer, waker })
    }
}

/// The interrupt's half of a [`Channel`].
pub struct Sender<'a, T: Copy> {
    producer: Producer<'a, T>,
    waker: &'a WakerSlot,
}

impl<T: Copy> Sender<'_, T> {
    /// Queues `item` and wakes the receiver, returning `None` when the
    /// buffer is full and `item` is dropped.
    ///
    /// It wakes the receiver even when the buffer is full, so the
    /// receiver drains it.
    pub fn send(&mut self, item: T) -> Option<()> {
        let sent = self.producer.push(item);
        self.waker.wake();
        sent
    }
}

/// The task's half of a [`Channel`], which yields each item the sender
/// queued, in order.
///
/// It never ends, because nothing closes the channel.
pub struct Receiver<'a, T: Copy> {
    consumer: Consumer<'a, T>,
    waker: &'a WakerSlot,
}

impl<T: Copy> AsyncIterator for Receiver<'_, T> {
    type Item = T;

    /// Registers the waker before it pops, so an item sent between the
    /// two still finds the waker.
    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<T>> {
        self.waker.register(cx.waker());
        match self.consumer.pop() {
            Some(item) => Poll::Ready(Some(item)),
            None => Poll::Pending,
        }
    }
}
