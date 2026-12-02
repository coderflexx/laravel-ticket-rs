# Helpdesk example

A minimal Laravel Rust application that installs `laravel-ticket` from the parent directory. It registers `TicketServiceProvider`, runs the package's migrations next to its own `users` migration, and uses the package from a JSON API and a console command.

Run it from this directory:

```bash
cargo run -- key:generate
```

```bash
cargo run -- migrate --force
```

```bash
cargo run
```

The server listens on `127.0.0.1:8000`. Set `SERVER_PORT` to use another port. Then try the API:

```bash
curl -X POST localhost:8000/api/users -H 'Content-Type: application/json' -d '{"name":"Ada","email":"ada@example.com"}'
```

```bash
curl -X POST localhost:8000/api/tickets -H 'Content-Type: application/json' -d '{"user_id":1,"title":"Printer on fire","priority":"high"}'
```

```bash
cargo run -- tickets:stats
```

| Route | Does |
| --- | --- |
| `POST /api/users` | Creates a user |
| `POST /api/tickets` | Opens a ticket for `user_id` |
| `GET /api/tickets/open` | Lists open tickets, high priority first |
| `GET /api/tickets/{ticket}` | Shows a ticket with its messages and labels |
| `POST /api/tickets/{ticket}/messages` | Adds a message from the owner or the assignee, unless the ticket is locked |
| `POST /api/tickets/{ticket}/labels` | Adds labels by name and keeps the existing ones |
| `POST /api/tickets/{ticket}/assign/{agent}` | Assigns the ticket |
| `POST /api/tickets/{ticket}/close` | Closes, resolves, and locks the ticket |

The routes take a `user_id` in the body instead of a signed-in user, and they have no authentication, to keep the example short. Anyone who can reach the server can act as any user, read any ticket, and close or reassign it, so don't deploy it as is. A real application reads the user from `Authenticated<User>` and checks what that user may do on each route.

`cargo test` runs the same flow against a SQLite copy for each test.
