#![doc = include_str!("../README.md")]

pub mod enums;
pub mod models;
mod owner;
mod provider;

pub use enums::{Priority, Status, Visibility};
pub use models::{
    Category, CategoryFactory, InteractsWithTickets, Label, LabelFactory, Message, MessageFactory,
    Ticket, TicketFactory,
};
pub use owner::HasTickets;
pub use provider::{TicketServiceProvider, migrations};

/// Imports the models, enums, and traits most code needs: `use laravel_ticket::prelude::*;`.
pub mod prelude {
    pub use crate::{
        Category, HasTickets, InteractsWithTickets, Label, Message, Priority, Status, Ticket,
        TicketServiceProvider, Visibility,
    };
}
