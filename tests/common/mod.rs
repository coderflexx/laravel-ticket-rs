//! A small application for the tests: the package's provider, a `users` table, and a `User`
//! model that owns tickets, on a SQLite database that `refresh_database` copies for each test.

#![allow(
    dead_code,
    reason = "each test binary uses a different part of this module"
)]

use laravel::Application;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{self, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel_ticket::{HasTickets, Ticket, TicketServiceProvider};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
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

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            password: "password",
        })
    }
}

pub fn configure() -> ApplicationBuilder {
    let database = format!(
        "sqlite://{}/laravel_ticket.sqlite?mode=rwc",
        env!("CARGO_TARGET_TMPDIR")
    );

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", database.as_str()),
        ])
        .with_providers(|providers| {
            providers.add(TicketServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("tests/database/migrations"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}
