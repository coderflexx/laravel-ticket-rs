use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Ticket;
use crate::owner::HasTickets;

/// A message posted on a ticket.
///
/// `user_id` holds the key of the user who wrote it. To load that user, query your own model
/// with it, such as `User::find(message.user_id)`.
#[model]
pub struct Message {
    pub id: i64,
    pub user_id: i64,
    pub ticket_id: i64,
    pub message: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub ticket: BelongsTo<Ticket>,
}

impl Message {
    /// Messages written by `author`, a user or a user ID.
    pub fn written_by(author: impl HasTickets) -> Condition {
        Message::user_id.eq(author.ticket_owner_id())
    }
}

/// Builds a message with random text on a new ticket, from an author with a random ID.
#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        create!(Message {
            user_id: fake.number(1..=1_000_000_i64),
            ticket: Ticket::factory(),
            message: fake.paragraph(),
        })
    }
}
