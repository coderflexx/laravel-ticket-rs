//! The test application: the real configuration on a SQLite database that each test copies.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    let database = format!(
        "sqlite://{}/target/helpdesk_test.sqlite?mode=rwc",
        env!("CARGO_MANIFEST_DIR")
    );

    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", database.as_str()),
        ])
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}
