//! A tiny helpdesk: a JSON API and a console command on top of `laravel-ticket`.

pub mod console;
pub mod handlers;
pub mod models;
pub mod testing;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(laravel_ticket::TicketServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.api(handlers::routes);
        })
}
