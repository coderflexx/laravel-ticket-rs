//! Ports of the PHP package's `TicketRelationsTest`, `CategoryTest`, `LabelTest`, and
//! `MessageTest`, from both `tests/Feature` and `tests/Unit`.

mod common;

use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_ticket::prelude::*;
use serde_json::json;

use common::User;

#[laravel::test(app = common::create)]
async fn it_creates_a_ticket_with_an_associated_user(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Ticket::factory() { title: "IT Support", user_id: user.id }).await?;

    assert_eq!(user.tickets().count().await?, 1);
    assert_eq!(
        user.tickets().first().await?.map(|ticket| ticket.title),
        Some("IT Support".to_owned())
    );

    let loaded = User::query()
        .with(User::tickets)
        .find_or_fail(user.id)
        .await?;
    assert_eq!(
        loaded.tickets.len(),
        1,
        "an application's `#[has_many]` relation works too"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_associates_labels_to_a_ticket(_app: Application) -> laravel::Result<()> {
    let labels = Label::factory().count(3).create().await?;
    let ticket = Ticket::factory().create().await?;

    ticket.attach_labels(&labels).await?;

    assert_eq!(ticket.labels().count().await?, 3);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_syncs_labels_to_a_ticket(_app: Application) -> laravel::Result<()> {
    let labels = Label::factory().count(2).create().await?;
    let ticket = Ticket::factory().create().await?;

    ticket.sync_labels(&labels).await?;

    assert_eq!(ticket.labels().count().await?, 2);

    let others = Label::factory().count(1).create().await?;
    let changes = ticket.sync_labels(&others).await?;

    assert_eq!(changes.detached.len(), 2);
    assert_eq!(ticket.labels().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_syncs_labels_to_a_ticket_without_detaching(_app: Application) -> laravel::Result<()> {
    let labels = Label::factory().count(3).create().await?;
    let ticket = Ticket::factory().create().await?;
    ticket.attach_labels(&labels).await?;

    let others = Label::factory().count(2).create().await?;
    let changes = ticket.sync_labels_without_detaching(&others).await?;

    assert_eq!(changes.attached.len(), 2);
    assert!(changes.detached.is_empty());
    assert_eq!(ticket.labels().count().await?, 5);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_associates_categories_to_a_ticket(_app: Application) -> laravel::Result<()> {
    let categories = Category::factory().count(3).create().await?;
    let ticket = Ticket::factory().create().await?;

    let ids: Vec<i64> = categories.iter().map(|category| category.id).collect();
    ticket.attach_categories(ids).await?;

    assert_eq!(ticket.categories().count().await?, 3);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_syncs_categories_to_a_ticket(_app: Application) -> laravel::Result<()> {
    let categories = Category::factory().count(2).create().await?;
    let ticket = Ticket::factory().create().await?;

    ticket.sync_categories(&categories).await?;

    assert_eq!(ticket.categories().count().await?, 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_syncs_categories_to_a_ticket_without_detaching(
    _app: Application,
) -> laravel::Result<()> {
    let categories = Category::factory().count(3).create().await?;
    let ticket = Ticket::factory().create().await?;
    ticket.attach_categories(&categories).await?;

    let others = Category::factory().count(2).create().await?;
    ticket.sync_categories_without_detaching(&others).await?;

    assert_eq!(ticket.categories().count().await?, 5);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_create_a_message_by_another_user(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let another = User::factory().create().await?;
    let ticket = create!(Ticket::factory() { user_id: user.id }).await?;

    ticket
        .message_as_user(&another, "How are you today?")
        .await?;

    let messages = ticket.messages().get().await?;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].user_id, another.id);
    assert_eq!(another.messages().count().await?, 1);
    assert_eq!(user.messages().count().await?, 0);

    Ok(())
}

/// `POST /tickets/{ticket}/messages`: the signed-in user replies to a ticket.
async fn reply(
    Authenticated(user): Authenticated<User>,
    ticket: Ticket,
) -> laravel::Result<String> {
    let message = ticket.message_as_user(&user, "How are you today?").await?;

    Ok(message.id.to_string())
}

fn app_with_routes() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/tickets/{ticket}/messages", reply);
            });
        })
        .create()
}

#[laravel::test(app = app_with_routes)]
async fn it_creates_a_message_as_the_authenticated_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let ticket = Ticket::factory().create().await?;

    app.post(format!("/tickets/{}/messages", ticket.id))
        .acting_as(&user)
        .await
        .assert_ok();

    let messages = ticket.messages().get().await?;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].user_id, user.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_store_a_category(app: Application) -> laravel::Result<()> {
    Ticket::factory().create().await?;

    create!(Category::factory() { name: "Support", slug: "supoort" }).await?;

    app.assert_database_has(
        "categories",
        json!({ "name": "Support", "slug": "supoort" }),
    )
    .await;
    assert_eq!(Category::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_attach_and_detach_a_category_from_its_side(
    _app: Application,
) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let ticket = Ticket::factory().create().await?;

    category.tickets().attach(&ticket).await?;
    assert_eq!(category.tickets().count().await?, 1);

    category.tickets().detach(&ticket).await?;
    assert_eq!(category.tickets().count().await?, 0);

    ticket.attach_categories(&category).await?;
    assert_eq!(ticket.detach_categories(&category).await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_gets_categories_by_visibility(_app: Application) -> laravel::Result<()> {
    Category::factory()
        .count(10)
        .state(|category, _| category.is_visible(true))
        .create()
        .await?;
    Category::factory()
        .count(9)
        .state(|category, _| category.is_visible(false))
        .create()
        .await?;

    assert_eq!(Category::query().count().await?, 19);
    assert_eq!(
        Category::query()
            .filter(Category::visible())
            .count()
            .await?,
        10
    );
    assert_eq!(
        Category::query().filter(Category::hidden()).count().await?,
        9
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_store_a_label(app: Application) -> laravel::Result<()> {
    Ticket::factory().create().await?;

    create!(Label::factory() { name: "Support", slug: "supoort" }).await?;

    app.assert_database_has("labels", json!({ "name": "Support", "slug": "supoort" }))
        .await;
    assert_eq!(Label::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_attach_and_detach_a_label_from_its_side(_app: Application) -> laravel::Result<()> {
    let label = Label::factory().create().await?;
    let ticket = Ticket::factory().create().await?;

    label.tickets().attach(&ticket).await?;
    assert_eq!(label.tickets().count().await?, 1);

    label.tickets().detach(&ticket).await?;
    assert_eq!(label.tickets().count().await?, 0);

    ticket.attach_labels(&label).await?;
    assert_eq!(ticket.detach_labels(&label).await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_gets_labels_by_visibility(_app: Application) -> laravel::Result<()> {
    Label::factory()
        .count(7)
        .state(|label, _| label.is_visible(true))
        .create()
        .await?;
    Label::factory()
        .count(6)
        .state(|label, _| label.is_visible(false))
        .create()
        .await?;

    assert_eq!(Label::query().count().await?, 13);
    assert_eq!(Label::query().filter(Label::visible()).count().await?, 7);
    assert_eq!(Label::query().filter(Label::hidden()).count().await?, 6);
    assert_eq!(
        Label::query()
            .filter(Label::with_visibility(Visibility::Visible))
            .count()
            .await?,
        7
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_store_a_message(app: Application) -> laravel::Result<()> {
    let ticket = create!(Ticket::factory() { title: "Laravel is cool!" }).await?;

    let message =
        create!(Message::factory() { ticket: &ticket, message: "Message from a ticket" }).await?;

    app.assert_database_has(
        "messages",
        json!({ "ticket_id": ticket.id, "message": "Message from a ticket" }),
    )
    .await;
    assert_eq!(Message::query().count().await?, 1);
    assert_eq!(message.ticket.title, "Laravel is cool!");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_move_a_message_to_another_ticket(_app: Application) -> laravel::Result<()> {
    let mut message = Message::factory().create().await?;
    let ticket = create!(Ticket::factory() { title: "Can you create a message?" }).await?;

    update!(message { ticket: &ticket }).await?;

    assert_eq!(message.ticket.title, "Can you create a message?");
    assert_eq!(message.ticket_id, ticket.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_message_can_be_associated_to_a_user(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Oussama" }).await?;
    let mut message = Message::factory().create().await?;

    update!(message { user_id: user.id }).await?;

    let author = User::find_or_fail(message.user_id).await?;
    assert_eq!(author.name, "Oussama");
    assert_eq!(user.messages().count().await?, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deleting_a_ticket_removes_its_messages_and_links(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;
    ticket.message_as_user(1, "Hello").await?;
    ticket
        .attach_labels(&Label::factory().create().await?)
        .await?;
    ticket
        .attach_categories(&Category::factory().create().await?)
        .await?;

    ticket.delete().await?;

    app.assert_database_empty("messages").await;
    app.assert_database_empty("label_ticket").await;
    app.assert_database_empty("category_ticket").await;

    Ok(())
}
