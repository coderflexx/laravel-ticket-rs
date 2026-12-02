//! The service provider that installs the package into an application.

use laravel::container::Registrar;
use laravel::db::Migrations;
use laravel::foundation::ServiceProvider;

/// Registers the package's migrations, which create the `tickets`, `messages`, `categories`,
/// `labels`, `category_ticket`, and `label_ticket` tables.
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_ticket::TicketServiceProvider);
///     })
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct TicketServiceProvider;

impl ServiceProvider for TicketServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

/// Returns the package's migrations.
///
/// The provider registers them for you. Call this only when you want to register them yourself,
/// for example with `with_migrations` in a test application that doesn't load the provider.
pub fn migrations() -> Migrations {
    laravel::db::migrations!("database/migrations")
}
