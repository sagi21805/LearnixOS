use core::{
    async_iter::AsyncIterator,
    pin::Pin,
    task::{Context, Poll, ready},
};

/// Handles each item an async iterator yields.
pub trait Handle<Item> {
    fn handle(&mut self, item: Item);
}

/// A task that hands every item of `items` to `handler`, and finishes
/// when `items` ends.
///
/// Each poll handles every item that is ready, then sleeps until
/// `items` wakes it.
pub struct ForEach<I: AsyncIterator + Unpin, H: Handle<I::Item> + Unpin> {
    items: I,
    handler: H,
}

impl<I: AsyncIterator + Unpin, H: Handle<I::Item> + Unpin> ForEach<I, H> {
    pub fn new(items: I, handler: H) -> Self { Self { items, handler } }
}

impl<I: AsyncIterator + Unpin, H: Handle<I::Item> + Unpin> Future
    for ForEach<I, H>
{
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        while let Some(item) =
            ready!(Pin::new(&mut this.items).poll_next(cx))
        {
            this.handler.handle(item);
        }
        Poll::Ready(())
    }
}
