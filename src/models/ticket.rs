use laravel::db::{self, Condition};
use laravel::model::{
    BelongsToMany, Draft, Faker, HasMany, Hooks, IntoCreate, IntoKeys, SyncChanges, create,
    factory, model,
};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::enums::{Priority, Status};
use crate::models::{Category, Label, Message};
use crate::owner::HasTickets;

/// A support ticket opened by a user.
///
/// `user_id` holds the key of the user who opened it and `assigned_to` the key of the agent
/// working on it, if any. Both point at your application's users table; see
/// [`HasTickets`](crate::HasTickets).
///
/// A new ticket gets a version 7 UUID in `uuid` unless you set one yourself.
#[model(hooks)]
pub struct Ticket {
    pub id: i64,
    pub uuid: Option<Uuid>,
    pub user_id: i64,
    pub title: String,
    pub message: Option<String>,
    #[default]
    pub priority: Priority,
    #[default]
    pub status: Status,
    #[default]
    pub is_resolved: bool,
    #[default]
    pub is_locked: bool,
    pub assigned_to: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub messages: HasMany<Message>,
    #[belongs_to_many]
    pub categories: BelongsToMany<Category>,
    #[belongs_to_many]
    pub labels: BelongsToMany<Label>,
}

/// Scopes: conditions to pass to `filter`, such as
/// `Ticket::query().filter(Ticket::opened() & Ticket::with_high_priority())`.
impl Ticket {
    /// Tickets whose status is [`Status::Open`].
    pub fn opened() -> Condition {
        Ticket::status.eq(Status::Open)
    }

    /// Tickets whose status is [`Status::Closed`].
    pub fn closed() -> Condition {
        Ticket::status.eq(Status::Closed)
    }

    /// Tickets whose status is [`Status::Archived`].
    pub fn archived() -> Condition {
        Ticket::status.eq(Status::Archived)
    }

    /// Tickets whose status is anything but [`Status::Archived`].
    pub fn unarchived() -> Condition {
        Ticket::status.ne(Status::Archived)
    }

    /// Tickets marked as resolved.
    pub fn resolved() -> Condition {
        Ticket::is_resolved.eq(true)
    }

    /// Tickets not marked as resolved.
    pub fn unresolved() -> Condition {
        Ticket::is_resolved.eq(false)
    }

    /// Locked tickets.
    pub fn locked() -> Condition {
        Ticket::is_locked.eq(true)
    }

    /// Tickets that aren't locked.
    pub fn unlocked() -> Condition {
        Ticket::is_locked.eq(false)
    }

    /// Tickets with the given priority.
    pub fn with_priority(priority: Priority) -> Condition {
        Ticket::priority.eq(priority)
    }

    /// Tickets with [`Priority::Low`].
    pub fn with_low_priority() -> Condition {
        Self::with_priority(Priority::Low)
    }

    /// Tickets with [`Priority::Normal`].
    pub fn with_normal_priority() -> Condition {
        Self::with_priority(Priority::Normal)
    }

    /// Tickets with [`Priority::High`].
    pub fn with_high_priority() -> Condition {
        Self::with_priority(Priority::High)
    }

    /// Tickets opened by `owner`.
    pub fn owned_by(owner: impl HasTickets) -> Condition {
        Ticket::user_id.eq(owner.ticket_owner_id())
    }

    /// Tickets assigned to `agent`.
    pub fn assigned_to_owner(agent: impl HasTickets) -> Condition {
        Ticket::assigned_to.eq(agent.ticket_owner_id())
    }
}

/// Status changes. Each method saves the change and returns the ticket, so calls chain:
/// `ticket.archive().await?.mark_as_locked().await?`.
impl Ticket {
    /// Sets the status to [`Status::Archived`].
    pub async fn archive(&mut self) -> laravel::Result<&mut Self> {
        self.update().status(Status::Archived).await?;
        Ok(self)
    }

    /// Same as [`archive`](Self::archive).
    pub async fn mark_as_archived(&mut self) -> laravel::Result<&mut Self> {
        self.archive().await
    }

    /// Sets the status to [`Status::Closed`].
    pub async fn close(&mut self) -> laravel::Result<&mut Self> {
        self.update().status(Status::Closed).await?;
        Ok(self)
    }

    /// Sets the status to [`Status::Open`].
    pub async fn reopen(&mut self) -> laravel::Result<&mut Self> {
        self.update().status(Status::Open).await?;
        Ok(self)
    }

    /// Marks the ticket as resolved.
    pub async fn mark_as_resolved(&mut self) -> laravel::Result<&mut Self> {
        self.update().is_resolved(true).await?;
        Ok(self)
    }

    /// Locks the ticket.
    pub async fn mark_as_locked(&mut self) -> laravel::Result<&mut Self> {
        self.update().is_locked(true).await?;
        Ok(self)
    }

    /// Unlocks the ticket.
    pub async fn mark_as_unlocked(&mut self) -> laravel::Result<&mut Self> {
        self.update().is_locked(false).await?;
        Ok(self)
    }

    /// Closes the ticket and marks it as resolved, in one write.
    pub async fn close_as_resolved(&mut self) -> laravel::Result<&mut Self> {
        self.update()
            .status(Status::Closed)
            .is_resolved(true)
            .await?;
        Ok(self)
    }

    /// Closes the ticket and marks it as unresolved, in one write.
    pub async fn close_as_unresolved(&mut self) -> laravel::Result<&mut Self> {
        self.update()
            .status(Status::Closed)
            .is_resolved(false)
            .await?;
        Ok(self)
    }

    /// Reopens the ticket and marks it as unresolved, in one write.
    pub async fn reopen_as_unresolved(&mut self) -> laravel::Result<&mut Self> {
        self.update()
            .status(Status::Open)
            .is_resolved(false)
            .await?;
        Ok(self)
    }

    /// Sets the priority.
    pub async fn make_priority(&mut self, priority: Priority) -> laravel::Result<&mut Self> {
        self.update().priority(priority).await?;
        Ok(self)
    }

    /// Sets the priority to [`Priority::Low`].
    pub async fn make_priority_as_low(&mut self) -> laravel::Result<&mut Self> {
        self.make_priority(Priority::Low).await
    }

    /// Sets the priority to [`Priority::Normal`].
    pub async fn make_priority_as_normal(&mut self) -> laravel::Result<&mut Self> {
        self.make_priority(Priority::Normal).await
    }

    /// Sets the priority to [`Priority::High`].
    pub async fn make_priority_as_high(&mut self) -> laravel::Result<&mut Self> {
        self.make_priority(Priority::High).await
    }

    /// Assigns the ticket to `agent`, a user or a user ID.
    pub async fn assign_to(&mut self, agent: impl HasTickets) -> laravel::Result<&mut Self> {
        self.update().assigned_to(agent.ticket_owner_id()).await?;
        Ok(self)
    }

    /// Removes the ticket's assignee.
    pub async fn unassign(&mut self) -> laravel::Result<&mut Self> {
        self.update().assigned_to(None::<i64>).await?;
        Ok(self)
    }
}

/// Messages, categories, and labels.
impl Ticket {
    /// Adds a message to the ticket, written by `author` (a user or a user ID).
    ///
    /// In a handler, pass the signed-in user: `ticket.message_as_user(&*user, "Thanks!")` with
    /// `user: Authenticated<User>`.
    pub async fn message_as_user(
        &self,
        author: impl HasTickets,
        message: &str,
    ) -> laravel::Result<Message> {
        self.messages()
            .create()
            .user_id(author.ticket_owner_id())
            .message(message)
            .await
    }

    /// Links labels to the ticket. Accepts a label, a label ID, or an array, `Vec`, or slice of
    /// either.
    pub async fn attach_labels<K: IntoKeys<Label>>(&self, labels: K) -> laravel::Result<()> {
        self.labels().attach(labels).await
    }

    /// Unlinks labels from the ticket and returns how many links it removed.
    pub async fn detach_labels<K: IntoKeys<Label>>(&self, labels: K) -> laravel::Result<u64> {
        self.labels().detach(labels).await
    }

    /// Links the ticket to exactly `labels`, unlinking any others.
    pub async fn sync_labels<K: IntoKeys<Label>>(
        &self,
        labels: K,
    ) -> laravel::Result<SyncChanges<i64>> {
        self.labels().sync(labels).await
    }

    /// Links `labels` to the ticket and keeps the labels it already had.
    ///
    /// The sync and the relinking run in one transaction on the default connection.
    pub async fn sync_labels_without_detaching<K: IntoKeys<Label> + Clone>(
        &self,
        labels: K,
    ) -> laravel::Result<SyncChanges<i64>> {
        let relation = self.labels();
        db::transaction(async |_| {
            let mut changes = relation.sync(labels.clone()).await?;
            if !changes.detached.is_empty() {
                relation
                    .attach(std::mem::take(&mut changes.detached))
                    .await?;
            }
            Ok(changes)
        })
        .await
    }

    /// Links categories to the ticket. Accepts a category, a category ID, or an array, `Vec`,
    /// or slice of either.
    pub async fn attach_categories<K: IntoKeys<Category>>(
        &self,
        categories: K,
    ) -> laravel::Result<()> {
        self.categories().attach(categories).await
    }

    /// Unlinks categories from the ticket and returns how many links it removed.
    pub async fn detach_categories<K: IntoKeys<Category>>(
        &self,
        categories: K,
    ) -> laravel::Result<u64> {
        self.categories().detach(categories).await
    }

    /// Links the ticket to exactly `categories`, unlinking any others.
    pub async fn sync_categories<K: IntoKeys<Category>>(
        &self,
        categories: K,
    ) -> laravel::Result<SyncChanges<i64>> {
        self.categories().sync(categories).await
    }

    /// Links `categories` to the ticket and keeps the categories it already had.
    ///
    /// The sync and the relinking run in one transaction on the default connection.
    pub async fn sync_categories_without_detaching<K: IntoKeys<Category> + Clone>(
        &self,
        categories: K,
    ) -> laravel::Result<SyncChanges<i64>> {
        let relation = self.categories();
        db::transaction(async |_| {
            let mut changes = relation.sync(categories.clone()).await?;
            if !changes.detached.is_empty() {
                relation
                    .attach(std::mem::take(&mut changes.detached))
                    .await?;
            }
            Ok(changes)
        })
        .await
    }
}

impl Hooks for Ticket {
    async fn creating(ticket: &mut Draft<Self>) -> laravel::Result<()> {
        if ticket.get(Ticket::uuid).and_then(Option::as_ref).is_none() {
            ticket.set(Ticket::uuid, Some(laravel::str::uuid7()));
        }

        Ok(())
    }
}

/// Questions about a ticket's state.
///
/// These live in a trait because `#[model]` already defines `Ticket::is_resolved` and
/// `Ticket::is_locked` as typed columns, and an inherent method can't share their names. Import
/// the trait (or `laravel_ticket::prelude::*`) and call them as methods: `ticket.is_resolved()`.
pub trait InteractsWithTickets {
    /// Whether the status is [`Status::Open`].
    fn is_open(&self) -> bool;
    /// Whether the status is anything but [`Status::Open`], so archived tickets count as closed.
    fn is_closed(&self) -> bool {
        !self.is_open()
    }
    /// Whether the status is [`Status::Archived`].
    fn is_archived(&self) -> bool;
    /// Whether the ticket is marked as resolved.
    fn is_resolved(&self) -> bool;
    /// Whether the ticket isn't marked as resolved.
    fn is_unresolved(&self) -> bool {
        !self.is_resolved()
    }
    /// Whether the ticket is locked.
    fn is_locked(&self) -> bool;
    /// Whether the ticket isn't locked.
    fn is_unlocked(&self) -> bool {
        !self.is_locked()
    }
}

impl InteractsWithTickets for Ticket {
    fn is_open(&self) -> bool {
        self.status == Status::Open
    }

    fn is_archived(&self) -> bool {
        self.status == Status::Archived
    }

    fn is_resolved(&self) -> bool {
        self.is_resolved
    }

    fn is_locked(&self) -> bool {
        self.is_locked
    }
}

/// Builds tickets with a random title and message for an owner with a random ID. Override
/// `user_id` with the owner you need: `create!(Ticket::factory() { user_id: user.id })`.
#[factory(Ticket)]
pub struct TicketFactory;

impl TicketFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Ticket> {
        create!(Ticket {
            user_id: fake.number(1..=1_000_000_i64),
            title: fake.sentence(),
            message: fake.sentence(),
        })
    }
}
