//! `/api/...` routes that open, list, answer, label, and close tickets.

use laravel::model::create;
use laravel::prelude::*;
use laravel_ticket::prelude::*;
use serde::Serialize;

use crate::models::User;

pub fn routes(route: &mut Router) {
    route.post("/users", store_user);
    route.post("/tickets", open_ticket);
    route.get("/tickets/open", open_tickets);
    route.get("/tickets/{ticket}", show_ticket);
    route.post("/tickets/{ticket}/messages", reply);
    route.post("/tickets/{ticket}/labels", label);
    route.post("/tickets/{ticket}/close", close);
    route.post("/tickets/{ticket}/assign/{agent}", assign);
}

#[laravel::input]
#[validate(anyone)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email)]
    pub email: String,
}

/// `POST /api/users`
pub async fn store_user(Valid(input): Valid<NewUser>) -> laravel::Result<Json<User>> {
    Ok(Json(
        create!(User {
            name: input.name,
            email: input.email
        })
        .await?,
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewTicket {
    #[validate(exists(User::id))]
    pub user_id: i64,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub message: Option<String>,
    #[serde(default)]
    pub priority: Priority,
}

/// `POST /api/tickets`
pub async fn open_ticket(Valid(input): Valid<NewTicket>) -> laravel::Result<Json<Ticket>> {
    let owner = User::find_or_fail(input.user_id).await?;
    let ticket = create!(Ticket {
        user_id: owner.id,
        title: input.title,
        message: input.message,
        priority: input.priority,
    })
    .await?;

    Ok(Json(ticket))
}

/// `GET /api/tickets/open`: open tickets, high priority first.
pub async fn open_tickets() -> laravel::Result<Json<Vec<Ticket>>> {
    let tickets = Ticket::query()
        .filter(Ticket::opened())
        .in_order_of(
            Ticket::priority,
            [Priority::High, Priority::Normal, Priority::Low],
        )
        .order_by(Ticket::id)
        .get()
        .await?;

    Ok(Json(tickets))
}

/// `GET /api/tickets/{ticket}`: the ticket with its messages and labels.
pub async fn show_ticket(Params(id): Params<i64>) -> laravel::Result<Json<Ticket>> {
    let ticket = Ticket::query()
        .with((Ticket::messages, Ticket::labels))
        .find_or_fail(id)
        .await?;

    Ok(Json(ticket))
}

#[laravel::input]
#[validate(anyone)]
pub struct Reply {
    #[validate(exists(User::id))]
    pub user_id: i64,
    #[validate(required)]
    pub message: String,
}

/// `POST /api/tickets/{ticket}/messages`: the owner and the assignee may reply.
///
/// The author comes from `user_id` in the body, so this check only keeps honest clients honest.
/// A real application reads the author from `Authenticated<User>`, and then the same check is an
/// authorization rule.
pub async fn reply(ticket: Ticket, Valid(input): Valid<Reply>) -> laravel::Result<Json<Message>> {
    let author = User::find_or_fail(input.user_id).await?;
    let allowed = ticket.user_id == author.id || ticket.assigned_to == Some(author.id);
    laravel::abort_if(!allowed, 403)?;
    laravel::abort_if(ticket.is_locked(), 409)?;

    Ok(Json(ticket.message_as_user(&author, &input.message).await?))
}

#[laravel::input]
#[validate(anyone)]
pub struct Labels {
    #[validate(required, max_items(10))]
    pub names: Vec<String>,
}

/// `POST /api/tickets/{ticket}/labels`: adds labels by name, creating missing ones.
pub async fn label(
    ticket: Ticket,
    Valid(input): Valid<Labels>,
) -> laravel::Result<Json<Vec<Label>>> {
    let mut ids = Vec::new();
    for name in &input.names {
        let label = Label::first_or_create(
            Label::name.eq(name),
            create!(Label {
                slug: name.to_lowercase(),
                ..
            }),
        )
        .await?;
        ids.push(label.id);
    }
    ticket.sync_labels_without_detaching(ids).await?;

    Ok(Json(ticket.labels().get().await?))
}

/// `POST /api/tickets/{ticket}/close`
pub async fn close(mut ticket: Ticket) -> laravel::Result<Json<Ticket>> {
    ticket.close_as_resolved().await?.mark_as_locked().await?;

    Ok(Json(ticket))
}

#[derive(Serialize)]
pub struct Assigned {
    pub ticket: i64,
    pub agent: i64,
    pub agent_open_tickets: u64,
}

/// `POST /api/tickets/{ticket}/assign/{agent}`
pub async fn assign(Params((id, agent)): Params<(i64, i64)>) -> laravel::Result<Json<Assigned>> {
    let mut ticket = Ticket::find_or_fail(id).await?;
    let agent = User::find_or_fail(agent).await?;
    ticket.assign_to(&agent).await?;

    let agent_open_tickets = agent
        .assigned_tickets()
        .filter(Ticket::opened())
        .count()
        .await?;

    Ok(Json(Assigned {
        ticket: ticket.id,
        agent: agent.id,
        agent_open_tickets,
    }))
}
