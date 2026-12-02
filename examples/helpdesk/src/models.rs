use laravel::model::{HasMany, model};
use laravel::time::Timestamp;
use laravel_ticket::{HasTickets, Ticket};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub tickets: HasMany<Ticket>,
}

impl HasTickets for User {
    fn ticket_owner_id(&self) -> i64 {
        self.id
    }
}
