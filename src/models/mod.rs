//! The package's models: [`Ticket`], [`Message`], [`Category`], and [`Label`], each with a
//! factory for tests and seeders.

mod category;
mod label;
mod message;
mod ticket;

pub use category::{Category, CategoryFactory};
pub use label::{Label, LabelFactory};
pub use message::{Message, MessageFactory};
pub use ticket::{InteractsWithTickets, Ticket, TicketFactory};
