use laravel::console::{Console, command};
use laravel_ticket::prelude::*;

/// Print how many tickets are open, closed, and archived.
#[command("tickets:stats")]
pub async fn stats(console: &mut Console) -> laravel::Result<()> {
    let open = Ticket::query().filter(Ticket::opened()).count().await?;
    let closed = Ticket::query().filter(Ticket::closed()).count().await?;
    let archived = Ticket::query().filter(Ticket::archived()).count().await?;
    let high = Ticket::query()
        .filter(Ticket::opened() & Ticket::with_high_priority())
        .count()
        .await?;
    let messages = Message::query().count().await?;

    console.line(format!("open: {open} ({high} high priority)"));
    console.line(format!("closed: {closed}"));
    console.line(format!("archived: {archived}"));
    console.line(format!("messages: {messages}"));

    Ok(())
}
