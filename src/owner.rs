//! The trait that connects your application's users to their tickets.

use laravel::db::Builder;

use crate::models::{Message, Ticket};

/// A model that can open tickets, write messages, and be assigned tickets, usually your
/// application's `User`.
///
/// The package can't name your `User` model, so tickets store the owner's key in `user_id` (and
/// the agent's key in `assigned_to`) and this trait turns a user into that key. Implement
/// [`ticket_owner_id`](Self::ticket_owner_id) and the other methods come for free:
///
/// ```ignore
/// use laravel_ticket::HasTickets;
///
/// impl HasTickets for User {
///     fn ticket_owner_id(&self) -> i64 {
///         self.id
///     }
/// }
///
/// let open = user.tickets().filter(Ticket::opened()).count().await?;
/// ```
///
/// The trait is also implemented for `i64`, so any method taking `impl HasTickets` accepts a
/// raw user ID as well as a user.
pub trait HasTickets {
    /// Returns the key stored in `tickets.user_id`, `tickets.assigned_to`, and
    /// `messages.user_id` for this owner.
    fn ticket_owner_id(&self) -> i64;

    /// Returns a query for the tickets this owner opened.
    fn tickets(&self) -> Builder<Ticket> {
        Ticket::query().filter(Ticket::owned_by(self.ticket_owner_id()))
    }

    /// Returns a query for the tickets assigned to this owner.
    fn assigned_tickets(&self) -> Builder<Ticket> {
        Ticket::query().filter(Ticket::assigned_to_owner(self.ticket_owner_id()))
    }

    /// Returns a query for the messages this owner wrote, on any ticket.
    fn messages(&self) -> Builder<Message> {
        Message::query().filter(Message::written_by(self.ticket_owner_id()))
    }
}

impl HasTickets for i64 {
    fn ticket_owner_id(&self) -> i64 {
        *self
    }
}

impl<T: HasTickets + ?Sized> HasTickets for &T {
    fn ticket_owner_id(&self) -> i64 {
        (**self).ticket_owner_id()
    }
}
