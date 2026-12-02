use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Sends `body` to `uri` and returns the `id` of the record it created.
async fn store(app: &Application, uri: &str, body: Value) -> i64 {
    let response = app.post(uri).json(body).await.assert_ok().json();

    response["id"].as_i64().expect("the response has an id")
}

#[laravel::test(app = app::testing::create)]
async fn a_ticket_goes_from_open_to_closed(app: Application) {
    let owner = store(
        &app,
        "/api/users",
        json!({ "name": "Taylor", "email": "taylor@example.com" }),
    )
    .await;
    let agent = store(
        &app,
        "/api/users",
        json!({ "name": "Agent", "email": "agent@example.com" }),
    )
    .await;
    let ticket = store(
        &app,
        "/api/tickets",
        json!({ "user_id": owner, "title": "Printer on fire", "priority": "high" }),
    )
    .await;

    app.post(format!("/api/tickets/{ticket}/assign/{agent}"))
        .await
        .assert_ok();
    app.post(format!("/api/tickets/{ticket}/messages"))
        .json(json!({ "user_id": agent, "message": "On it." }))
        .await
        .assert_ok();
    app.post(format!("/api/tickets/{ticket}/labels"))
        .json(json!({ "names": ["Hardware"] }))
        .await
        .assert_ok();

    let shown = app
        .get(format!("/api/tickets/{ticket}"))
        .await
        .assert_ok()
        .json();
    assert_eq!(shown["priority"], "high");
    assert_eq!(shown["assigned_to"], agent);
    assert_eq!(shown["messages"].as_array().map(Vec::len), Some(1));
    assert_eq!(shown["labels"][0]["name"], "Hardware");

    app.post(format!("/api/tickets/{ticket}/close"))
        .await
        .assert_ok();
    app.assert_database_has(
        "tickets",
        json!({ "id": ticket, "status": "closed", "is_resolved": true, "is_locked": true }),
    )
    .await;

    app.post(format!("/api/tickets/{ticket}/messages"))
        .json(json!({ "user_id": owner, "message": "Thanks" }))
        .await
        .assert_status(409);
}

#[laravel::test(app = app::testing::create)]
async fn only_the_owner_and_the_assignee_may_reply(app: Application) {
    let owner = store(
        &app,
        "/api/users",
        json!({ "name": "Owner", "email": "owner@example.com" }),
    )
    .await;
    let stranger = store(
        &app,
        "/api/users",
        json!({ "name": "Stranger", "email": "stranger@example.com" }),
    )
    .await;
    let ticket = store(
        &app,
        "/api/tickets",
        json!({ "user_id": owner, "title": "Help" }),
    )
    .await;

    app.post(format!("/api/tickets/{ticket}/messages"))
        .json(json!({ "user_id": stranger, "message": "Hi" }))
        .await
        .assert_status(403);
}

#[laravel::test(app = app::testing::create)]
async fn invalid_tickets_are_rejected(app: Application) {
    app.post("/api/tickets")
        .json(json!({ "user_id": 999_999, "title": "" }))
        .await
        .assert_status(422);
}
