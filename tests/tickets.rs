//! Ports of the PHP package's `tests/Feature/TicketTest.php` and `tests/Unit/TicketTest.php`.

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_ticket::prelude::*;
use serde_json::json;

use common::User;

async fn tickets_with(count: usize, status: Status) -> laravel::Result<Vec<Ticket>> {
    Ticket::factory()
        .count(count)
        .state(move |ticket, _| ticket.status(status))
        .create()
        .await
}

#[laravel::test(app = common::create)]
async fn it_can_store_a_ticket(app: Application) -> laravel::Result<()> {
    create!(Ticket::factory() {
        title: "IT Support",
        message: "Another Issue as always",
    })
    .await?;

    app.assert_database_has(
        "tickets",
        json!({ "title": "IT Support", "message": "Another Issue as always" }),
    )
    .await;
    assert_eq!(Ticket::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_uses_the_database_defaults_for_new_tickets(_app: Application) -> laravel::Result<()> {
    let ticket = create!(Ticket {
        user_id: 1,
        title: "Printer"
    })
    .await?;

    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.priority, Priority::Low);
    assert!(ticket.is_unresolved());
    assert!(ticket.is_unlocked());
    assert_eq!(ticket.assigned_to, None);
    assert!(ticket.uuid.is_some(), "a new ticket gets a UUID");

    let other = create!(Ticket {
        user_id: 1,
        title: "Scanner"
    })
    .await?;
    assert_ne!(ticket.uuid, other.uuid);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_filters_tickets_by_status(_app: Application) -> laravel::Result<()> {
    tickets_with(3, Status::Open).await?;
    tickets_with(7, Status::Closed).await?;
    tickets_with(6, Status::Archived).await?;

    assert_eq!(Ticket::query().count().await?, 16);
    assert_eq!(Ticket::query().filter(Ticket::opened()).count().await?, 3);
    assert_eq!(Ticket::query().filter(Ticket::closed()).count().await?, 7);
    assert_eq!(Ticket::query().filter(Ticket::archived()).count().await?, 6);
    assert_eq!(
        Ticket::query().filter(Ticket::unarchived()).count().await?,
        10
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_filters_tickets_by_resolved_status(_app: Application) -> laravel::Result<()> {
    Ticket::factory()
        .count(2)
        .state(|ticket, _| ticket.is_resolved(true))
        .create()
        .await?;
    Ticket::factory()
        .count(10)
        .state(|ticket, _| ticket.is_resolved(false))
        .create()
        .await?;

    assert_eq!(Ticket::query().count().await?, 12);
    assert_eq!(Ticket::query().filter(Ticket::resolved()).count().await?, 2);
    assert_eq!(
        Ticket::query().filter(Ticket::unresolved()).count().await?,
        10
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_filters_tickets_by_locked_status(_app: Application) -> laravel::Result<()> {
    Ticket::factory()
        .count(3)
        .state(|ticket, _| ticket.is_locked(true))
        .create()
        .await?;
    Ticket::factory()
        .count(9)
        .state(|ticket, _| ticket.is_locked(false))
        .create()
        .await?;

    assert_eq!(Ticket::query().count().await?, 12);
    assert_eq!(Ticket::query().filter(Ticket::locked()).count().await?, 3);
    assert_eq!(Ticket::query().filter(Ticket::unlocked()).count().await?, 9);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_filters_tickets_by_priority(_app: Application) -> laravel::Result<()> {
    for (count, priority) in [
        (7, Priority::Low),
        (5, Priority::Normal),
        (15, Priority::High),
    ] {
        Ticket::factory()
            .count(count)
            .state(move |ticket, _| ticket.priority(priority))
            .create()
            .await?;
    }

    assert_eq!(Ticket::query().count().await?, 27);
    assert_eq!(
        Ticket::query()
            .filter(Ticket::with_low_priority())
            .count()
            .await?,
        7
    );
    assert_eq!(
        Ticket::query()
            .filter(Ticket::with_normal_priority())
            .count()
            .await?,
        5
    );
    assert_eq!(
        Ticket::query()
            .filter(Ticket::with_high_priority())
            .count()
            .await?,
        15
    );
    assert_eq!(
        Ticket::query()
            .filter(Ticket::with_priority(Priority::Normal))
            .count()
            .await?,
        5
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_combines_scopes(_app: Application) -> laravel::Result<()> {
    create!(Ticket::factory() { status: Status::Open, priority: Priority::High }).await?;
    create!(Ticket::factory() { status: Status::Open, priority: Priority::Low }).await?;
    create!(Ticket::factory() { status: Status::Closed, priority: Priority::High }).await?;

    let urgent = Ticket::query()
        .filter(Ticket::opened() & Ticket::with_high_priority())
        .count()
        .await?;

    assert_eq!(urgent, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_close_the_ticket(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { status: Status::Open }).await?;

    ticket.close().await?;

    assert_eq!(ticket.status, Status::Closed);
    assert_eq!(
        Ticket::find_or_fail(ticket.id).await?.status,
        Status::Closed
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_reopen_the_ticket(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { status: Status::Closed }).await?;

    ticket.reopen().await?;

    assert_eq!(ticket.status, Status::Open);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_check_if_the_ticket_is_open_closed_or_archived(
    _app: Application,
) -> laravel::Result<()> {
    let ticket = create!(Ticket::factory() { status: Status::Open }).await?;
    let archived = create!(Ticket::factory() { status: Status::Archived }).await?;
    let closed = create!(Ticket::factory() { status: Status::Closed }).await?;

    assert!(ticket.is_open());
    assert!(closed.is_closed());
    assert!(archived.is_archived());
    assert!(
        archived.is_closed(),
        "an archived ticket isn't open, so it counts as closed"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_check_if_the_ticket_is_resolved_or_unresolved(
    _app: Application,
) -> laravel::Result<()> {
    let ticket = create!(Ticket::factory() { is_resolved: true }).await?;
    let another = create!(Ticket::factory() { is_resolved: false }).await?;

    assert!(ticket.is_resolved());
    assert!(another.is_unresolved());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_archived(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { status: Status::Open }).await?;

    ticket.mark_as_archived().await?;

    assert!(ticket.is_archived());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_resolved(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { is_resolved: false }).await?;

    ticket.mark_as_resolved().await?;

    assert!(ticket.is_resolved());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_locked(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { is_locked: false }).await?;

    ticket.mark_as_locked().await?;

    assert!(ticket.is_locked());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_unlocked(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { is_locked: true }).await?;

    ticket.mark_as_unlocked().await?;

    assert!(ticket.is_unlocked());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_closed_and_resolved(_app: Application) -> laravel::Result<()> {
    let mut ticket =
        create!(Ticket::factory() { is_resolved: false, status: Status::Open }).await?;

    ticket.close_as_resolved().await?;

    assert!(ticket.is_resolved());
    assert!(ticket.is_closed());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_closed_and_unresolved(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { is_resolved: true, status: Status::Open }).await?;

    ticket.close_as_unresolved().await?;

    assert!(ticket.is_unresolved());
    assert!(ticket.is_closed());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_mark_a_ticket_as_reopened_and_unresolved(_app: Application) -> laravel::Result<()> {
    let mut ticket =
        create!(Ticket::factory() { is_resolved: true, status: Status::Closed }).await?;

    ticket.reopen_as_unresolved().await?;

    assert!(ticket.is_unresolved());
    assert!(ticket.is_open());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_keeps_the_lock_state_when_reopening(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { is_locked: false }).await?;
    let locked = create!(Ticket::factory() { is_locked: true }).await?;

    ticket.reopen_as_unresolved().await?;

    assert!(ticket.is_unlocked());
    assert!(locked.is_locked());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_ensures_ticket_methods_are_chainable(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { status: Status::Open, is_locked: false }).await?;

    ticket.archive().await?.mark_as_locked().await?;

    assert!(ticket.is_archived());
    assert!(ticket.is_locked());

    let stored = Ticket::find_or_fail(ticket.id).await?;
    assert!(stored.is_archived() && stored.is_locked());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_delete_a_ticket(_app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    ticket.delete().await?;

    assert_eq!(Ticket::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_assign_a_ticket_to_a_user_using_the_user_model(
    _app: Application,
) -> laravel::Result<()> {
    let mut ticket = Ticket::factory().create().await?;
    let agent = User::factory().create().await?;

    ticket.assign_to(&agent).await?;

    assert_eq!(ticket.assigned_to, Some(agent.id));
    assert_eq!(agent.assigned_tickets().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_assign_a_ticket_to_a_user_using_the_user_id(
    _app: Application,
) -> laravel::Result<()> {
    let mut ticket = Ticket::factory().create().await?;
    let agent = User::factory().create().await?;

    ticket.assign_to(agent.id).await?;

    assert_eq!(ticket.assigned_to, Some(agent.id));

    ticket.unassign().await?;

    assert_eq!(ticket.assigned_to, None);
    assert_eq!(agent.assigned_tickets().count().await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_change_the_ticket_priority(_app: Application) -> laravel::Result<()> {
    let mut ticket = create!(Ticket::factory() { priority: Priority::High }).await?;

    ticket.make_priority_as_low().await?;
    assert_eq!(ticket.priority, Priority::Low);

    ticket.make_priority_as_normal().await?;
    assert_eq!(ticket.priority, Priority::Normal);

    ticket.make_priority_as_high().await?;
    assert_eq!(ticket.priority, Priority::High);

    assert_eq!(
        Ticket::find_or_fail(ticket.id).await?.priority,
        Priority::High
    );

    Ok(())
}

#[laravel::test]
fn enums_store_their_php_values() {
    assert_eq!(Status::Open.as_str(), "open");
    assert_eq!(Status::Closed.as_str(), "closed");
    assert_eq!(Status::Archived.as_str(), "archived");
    assert_eq!(Priority::Low.as_str(), "low");
    assert_eq!(Priority::Normal.as_str(), "normal");
    assert_eq!(Priority::High.as_str(), "high");
    assert!(Visibility::Visible.is_visible());
    assert_eq!(Visibility::from(false), Visibility::Hidden);
}
