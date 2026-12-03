# Laravel Ticket for Laravel Rust

Support tickets for [Laravel Rust](https://laravel.com/rust) applications. Users open tickets, agents answer them with messages, and you sort tickets with categories and labels. Tickets have a status (open, closed, archived), a priority (low, normal, high), resolved and locked flags, and an optional assignee.

This crate is the Rust port of [coderflexx/laravel-ticket](https://github.com/coderflexx/laravel-ticket). It uses the same table names, columns, and stored values as the PHP package with its default configuration. Its migrations create the tables from scratch, though, so they can't run on a database the PHP package already migrated.

## Installation

Add the crate to your application from its GitHub release:

```bash
cargo add laravel-ticket --git https://github.com/coderflexx/laravel-ticket-rs --tag v0.1.0
```

The repository is private for now, so Cargo needs your GitHub access to fetch it. Run `gh auth setup-git` once, then set `net.git-fetch-with-cli = true` in `~/.cargo/config.toml` so Cargo uses those credentials.

The crate needs a database driver from `laravel-rust`, and it enables SQLite by default so it compiles on its own. If your application uses PostgreSQL or MySQL, turn the default off and pick your driver instead:

```toml
[dependencies]
laravel-ticket = { version = "0.1", default-features = false, features = ["postgres"] }
```

The features are `sqlite`, `postgres`, and `mysql`. Each one turns on the matching `database-*` feature of `laravel-rust`.

Register the service provider in `src/app.rs`:

```rust,ignore
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_ticket::TicketServiceProvider);
    })
```

Then run your migrations:

```bash
laravel migrate
```

The provider registers six migrations, which run together with your own in filename order. They create the `tickets`, `messages`, `categories`, `labels`, `category_ticket`, and `label_ticket` tables. Deleting a ticket deletes its messages and its category and label links.

## Configuration

The package has no configuration file. The PHP package let you rename its tables and swap its model classes; in Laravel Rust a model's table is fixed when it compiles and its migrations are embedded in the binary, so the table names above are the ones you get.

If you want to register the migrations yourself, for example in a test application that doesn't load the provider, call `laravel_ticket::migrations()`:

```rust,ignore
Application::configure()
    .with_migrations(laravel_ticket::migrations())
```

## Connecting your users

Tickets store the key of the user who opened them in `user_id`, and the key of the agent working on them in `assigned_to`. The package can't name your `User` model, so you tell it how to read a user's key by implementing `HasTickets`:

```rust,ignore
use laravel_ticket::HasTickets;

impl HasTickets for User {
    fn ticket_owner_id(&self) -> i64 {
        self.id
    }
}
```

That gives every user three queries:

```rust,ignore
let mine = user.tickets().get().await?;
let assigned = user.assigned_tickets().count().await?;
let written = user.messages().count().await?;
```

You may also declare the relationship on your model so you can eager-load it:

```rust,ignore
use laravel::model::{HasMany, model};
use laravel_ticket::Ticket;

#[model]
pub struct User {
    pub id: i64,
    // ...
    #[has_many]
    pub tickets: HasMany<Ticket>,
}

let user = User::query().with(User::tickets).find_or_fail(id).await?;
```

`HasTickets` is also implemented for `i64`, so any method that takes a user accepts a user ID too.

## Usage

Import the prelude to get the models, enums, and traits:

```rust,ignore
use laravel_ticket::prelude::*;
```

### Creating tickets

Tickets are ordinary Laravel Rust models, so you create them with `create!`. `priority`, `status`, `is_resolved`, and `is_locked` have database defaults (low, open, false, false), so you can leave them out. A new ticket also gets a UUID in `uuid`, which you can use in public URLs instead of the numeric ID:

```rust,ignore
use laravel::model::create;

let ticket = create!(Ticket {
    user_id: user.id,
    title: "The printer is on fire",
    message: "Please send help.",
    priority: Priority::High,
})
.await?;
```

### Filtering tickets

Each scope returns a condition for `filter`, and conditions combine with `&`, `|`, and `!`:

```rust,ignore
let urgent = Ticket::query()
    .filter(Ticket::opened() & Ticket::with_high_priority())
    .get()
    .await?;
```

| Scope | Matches |
| --- | --- |
| `Ticket::opened()`, `closed()`, `archived()`, `unarchived()` | Tickets by status |
| `Ticket::resolved()`, `unresolved()` | Tickets by the resolved flag |
| `Ticket::locked()`, `unlocked()` | Tickets by the locked flag |
| `Ticket::with_priority(Priority::Normal)` | Tickets with that priority |
| `Ticket::with_low_priority()`, `with_normal_priority()`, `with_high_priority()` | Shortcuts for the three priorities |
| `Ticket::owned_by(&user)`, `assigned_to_owner(&agent)` | Tickets a user opened, or that are assigned to them |
| `Category::visible()`, `hidden()`, `with_visibility(Visibility::Hidden)`, and the same on `Label` | Categories and labels by visibility |

### Changing a ticket

Each method saves the change right away and returns the ticket, so you can chain them:

```rust,ignore
ticket.archive().await?.mark_as_locked().await?;
```

The methods are `close`, `reopen`, `archive` (or `mark_as_archived`), `mark_as_resolved`, `mark_as_locked`, `mark_as_unlocked`, `close_as_resolved`, `close_as_unresolved`, `reopen_as_unresolved`, `make_priority(priority)`, `make_priority_as_low`, `make_priority_as_normal`, and `make_priority_as_high`.

To ask about a ticket's state, use the methods of the `InteractsWithTickets` trait, which the prelude imports:

```rust,ignore
if ticket.is_open() && ticket.is_unlocked() {
    // ...
}
```

The trait has `is_open`, `is_closed`, `is_archived`, `is_resolved`, `is_unresolved`, `is_locked`, and `is_unlocked`. As in the PHP package, `is_closed` is true for any ticket that isn't open, archived ones included.

### Assigning tickets

Pass a user or a user ID:

```rust,ignore
ticket.assign_to(&agent).await?;
ticket.assign_to(42).await?;
ticket.unassign().await?;
```

### Messages

`message_as_user` adds a message written by the given user. In a handler, pass the signed-in user. The package doesn't decide who may write on a ticket, so check that in your handler or a policy. This one lets the ticket's owner and its assignee reply:

```rust,ignore
use laravel::auth::Authenticated;

pub async fn reply(Authenticated(user): Authenticated<User>, ticket: Ticket) -> laravel::Result<Redirect> {
    let allowed = ticket.user_id == user.id || ticket.assigned_to == Some(user.id);
    laravel::abort_if(!allowed, 403)?;

    ticket.message_as_user(&user, "We are on it.").await?;

    Ok(Redirect::back())
}
```

A ticket's messages are a regular relationship, so you can query them or eager-load them:

```rust,ignore
let messages = ticket.messages().get().await?;
let ticket = Ticket::query().with(Ticket::messages).find_or_fail(id).await?;
```

### Categories and labels

Attach, detach, and sync accept a model, a key, or an array, `Vec`, or slice of either:

```rust,ignore
ticket.attach_labels(&labels).await?;
ticket.detach_labels(label.id).await?;
ticket.sync_labels([1, 2, 3]).await?;
ticket.sync_labels_without_detaching(&new_labels).await?;

ticket.attach_categories(&category).await?;
ticket.sync_categories(&categories).await?;
ticket.sync_categories_without_detaching([4, 5]).await?;
```

The sync methods return the keys they attached and detached. The relationships work from the other side too: `category.tickets().attach(&ticket)` and `label.tickets().count()`.

## Testing your application

Every model has a factory, so your tests can create tickets in one line:

```rust,ignore
use laravel::model::create;

let ticket = create!(Ticket::factory() { user_id: user.id, status: Status::Closed }).await?;
let labels = Label::factory().count(3).create().await?;
let message = create!(Message::factory() { ticket: &ticket }).await?;
```

The ticket and message factories pick a random `user_id`, so set it when the test cares about the owner.

## Differences from the PHP package

Most of the PHP API carries over with Rust names (`markAsResolved` becomes `mark_as_resolved`). These parts changed because Rust or Laravel Rust works differently:

- **Table names and model classes are fixed.** See [Configuration](#configuration).
- **There is no ambient current user.** PHP's `$ticket->message('...')` read the user from `auth()`. Laravel Rust gives you the signed-in user in the handler, so you pass it to `message_as_user`.
- **`user()`, `assignedToUser()`, and `$message->user` aren't relationships on the package's models**, because the package can't name your `User` model. Use `HasTickets`, an `#[has_many]` field on your own model, or `User::find(message.user_id)`.
- **Priorities are an enum.** `with_priority` takes a `Priority`, so a typo such as `"hgih"` is a compile error rather than an empty result. A row holding a value outside low, normal, and high fails to load.
- **`is_resolved()` and `is_locked()` live in the `InteractsWithTickets` trait.** The model already has typed columns named `is_resolved` and `is_locked`, and Rust doesn't let a method share their names on the model itself.
- **`syncLabels($ids, false)` is `sync_labels_without_detaching`.** It runs in a transaction on the default connection.
- **New tickets get a UUID.** The PHP package left `uuid` empty.
- **`assigned_to` is part of the `create_tickets_table` migration** instead of a later migration, and the join tables have foreign keys and a unique index on each pair.

## Example application

[`examples/helpdesk`](examples/helpdesk) is a small Laravel Rust application that installs this crate by path. It registers the provider, runs the migrations, and uses tickets, messages, labels, and assignment from a JSON API and a `tickets:stats` console command. Its README shows how to run it.

## Running the package's tests

```bash
cargo test
```

The tests use SQLite, so they need no database server. Each test gets its own copy of a migrated database.

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
