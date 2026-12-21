use app::mcp::{handle, handle_line};
use app::models::{Category, EventKind, JobApplication, Status, TimelineEvent};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Call a tool the way an assistant does, and return what it answers.
async fn call(tool: &str, arguments: Value) -> (Value, bool) {
    let response = handle(&json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments },
    }))
    .await
    .expect("a response");

    assert_eq!(response["id"], 7);

    let result = &response["result"];
    let failed = result["isError"] == json!(true);

    if failed {
        (result["content"][0]["text"].clone(), true)
    } else {
        assert_eq!(
            serde_json::from_str::<Value>(result["content"][0]["text"].as_str().expect("text"))
                .ok()
                .as_ref(),
            Some(&result["structuredContent"])
        );

        (result["structuredContent"].clone(), false)
    }
}

async fn ok(tool: &str, arguments: Value) -> Value {
    let (result, failed) = call(tool, arguments).await;

    assert!(!failed, "{tool} failed: {result}");

    result
}

async fn refused(tool: &str, arguments: Value) -> String {
    let (message, failed) = call(tool, arguments).await;

    assert!(failed, "{tool} should have been refused: {message}");

    message.as_str().expect("message").to_owned()
}

#[laravel::test]
async fn a_client_can_connect_and_discover_the_tools(_app: Application) {
    let hello = handle(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } },
    }))
    .await
    .expect("a response");

    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(hello["result"]["serverInfo"]["name"], "job-tracker");
    assert!(hello["result"]["capabilities"]["tools"].is_object());

    let newer = handle(
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "2099-01-01" } }),
    )
    .await
    .expect("a response");

    assert_eq!(newer["result"]["protocolVersion"], "2025-11-25");

    assert_eq!(
        handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).await,
        None
    );
    assert_eq!(
        handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }))
            .await
            .expect("a response")["result"],
        json!({})
    );

    let listed = handle(&json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }))
        .await
        .expect("a response");
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools.iter().filter_map(|tool| tool["name"].as_str()).collect();

    assert_eq!(
        names,
        [
            "search_applications",
            "get_application",
            "add_application",
            "update_application",
            "add_timeline_event",
            "list_categories",
            "get_insights",
        ]
    );
    assert!(
        tools
            .iter()
            .all(|tool| tool["inputSchema"]["type"] == "object" && tool["description"].is_string())
    );
}

#[laravel::test]
async fn malformed_and_unknown_requests_get_protocol_errors(_app: Application) {
    assert_eq!(
        handle_line("{ not json").await.expect("a response")["error"]["code"],
        -32700
    );

    let unknown = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "resources/list" }))
        .await
        .expect("a response");

    assert_eq!(unknown["error"]["code"], -32601);

    let no_tool =
        handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "drop_everything" } }))
            .await
            .expect("a response");

    assert_eq!(no_tool["error"]["code"], -32602);

    let batch = handle_line(
        r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"}]"#,
    )
    .await
    .expect("a response");

    assert_eq!(batch.as_array().map(Vec::len), Some(1));
}

#[laravel::test]
async fn an_application_can_be_added_and_found(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-03-10T09:00:00Z".parse::<laravel::time::Timestamp>()?);

    let added = ok(
        "add_application",
        json!({
            "company_name": "  Acme Robotics ",
            "position": "Senior Backend Engineer",
            "category": "Remote roles",
            "work_mode": "remote",
            "salary": "€85k–100k",
            "job_url": "https://example.com/jobs/1",
            "notes": "Referred by a former colleague.",
        }),
    )
    .await;

    assert_eq!(added["company_name"], "Acme Robotics");
    assert_eq!(added["status"], "applied");
    assert_eq!(added["applied_on"], "2026-03-10");
    assert_eq!(added["category"], "Remote roles");
    assert_eq!(
        added["url"],
        format!("http://localhost:8000/applications/{}", added["id"])
    );

    let stored = JobApplication::find_or_fail(added["id"].as_i64().expect("id")).await?;

    assert_eq!(stored.status, Status::Applied);
    assert!(
        Category::first_where(Category::name.eq("Remote roles"))
            .await?
            .is_some()
    );

    let saved = ok(
        "add_application",
        json!({ "company_name": "Globex", "position": "Engineer", "status": "saved" }),
    )
    .await;

    assert_eq!(saved["applied_on"], Value::Null);

    let found = ok("search_applications", json!({ "query": "colleague acme" })).await;

    assert_eq!(found["total"], 1);
    assert_eq!(found["applications"][0]["id"], added["id"]);
    assert_eq!(found["applications"][0]["category"], "Remote roles");

    assert_eq!(ok("search_applications", json!({})).await["total"], 2);
    assert_eq!(
        ok("search_applications", json!({ "status": "saved" })).await["applications"][0]["company_name"],
        "Globex"
    );
    assert_eq!(
        ok("search_applications", json!({ "category": "remote roles", "limit": 1 })).await["returned"],
        1
    );

    let details = ok("get_application", json!({ "id": added["id"] })).await;

    assert_eq!(details["notes"], "Referred by a former colleague.");
    assert_eq!(details["timeline"], json!([]));

    Ok(())
}

#[laravel::test]
async fn bad_arguments_are_explained_to_the_assistant(_app: Application) -> laravel::Result<()> {
    assert!(
        refused("add_application", json!({ "position": "Engineer" }))
            .await
            .contains("`company_name` is required")
    );
    assert!(
        refused(
            "add_application",
            json!({ "company_name": "Acme", "position": "Engineer", "status": "hired" })
        )
        .await
        .contains("Use one of: saved, applied")
    );
    assert!(
        refused(
            "add_application",
            json!({ "company_name": "Acme", "position": "Engineer", "applied_on": "next week" })
        )
        .await
        .contains("YYYY-MM-DD")
    );
    assert!(
        refused("get_application", json!({ "id": 999 }))
            .await
            .contains("no application with the id 999")
    );
    assert!(
        refused("search_applications", json!({ "category": "Nowhere" }))
            .await
            .contains("no category called")
    );

    assert_eq!(JobApplication::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn timeline_events_are_recorded_and_move_the_status(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-03-10T09:00:00Z".parse::<laravel::time::Timestamp>()?);

    let acme = create!(JobApplication {
        company_name: "Acme",
        position: "Engineer"
    })
    .await?;

    let recorded = ok(
        "add_timeline_event",
        json!({ "application_id": acme.id, "kind": "technical_interview", "title": "System design", "details": "Rate limiter design.", "date": "2026-03-08" }),
    )
    .await;

    assert_eq!(recorded["application"]["status"], "interviewing");
    assert_eq!(recorded["application"]["status_changed"], true);

    let today = ok(
        "add_timeline_event",
        json!({ "application_id": acme.id, "kind": "note", "details": "Sent a thank-you email." }),
    )
    .await;

    assert_eq!(today["event"]["date"], "2026-03-10");
    assert_eq!(today["event"]["details"], "Sent a thank-you email.");
    assert_eq!(today["application"]["status_changed"], false);

    assert!(
        refused(
            "add_timeline_event",
            json!({ "application_id": acme.id, "kind": "status_change" })
        )
        .await
        .contains("not a valid kind")
    );

    let details = ok("get_application", json!({ "id": acme.id })).await;

    assert_eq!(details["timeline"][0]["kind"], "technical_interview");
    assert_eq!(details["timeline"][0]["details"], "Rate limiter design.");
    assert_eq!(details["timeline"].as_array().map(Vec::len), Some(2));

    assert_eq!(
        ok("search_applications", json!({ "query": "rate limiter" })).await["applications"][0]["interviews"],
        1
    );

    Ok(())
}

#[laravel::test]
async fn an_update_changes_only_what_is_given(_app: Application) -> laravel::Result<()> {
    let acme = create!(JobApplication {
        company_name: "Acme",
        position: "Engineer",
        salary: "€80k",
        notes: "Keep me",
    })
    .await?;

    let updated = ok(
        "update_application",
        json!({ "id": acme.id, "salary": "", "location": "Dublin", "status": "offer", "starred": true }),
    )
    .await;

    assert_eq!(updated["salary"], Value::Null);
    assert_eq!(updated["location"], "Dublin");
    assert_eq!(updated["notes"], "Keep me");
    assert_eq!(updated["status"], "offer");
    assert_eq!(updated["starred"], true);
    assert_eq!(updated["timeline"][0]["kind"], "status_change");
    assert_eq!(updated["timeline"][0]["title"], "Applied → Offer");

    assert!(
        refused("update_application", json!({ "id": acme.id, "company_name": " " }))
            .await
            .contains("cannot be empty")
    );
    assert!(
        refused(
            "update_application",
            json!({ "id": acme.id, "work_mode": "moon", "location": "Lisbon" })
        )
        .await
        .contains("not a valid work_mode")
    );

    let stored = JobApplication::find_or_fail(acme.id).await?;

    assert_eq!(stored.company_name, "Acme");
    assert_eq!(stored.location.as_deref(), Some("Dublin"));
    assert_eq!(
        TimelineEvent::query()
            .filter(TimelineEvent::kind.eq(EventKind::StatusChange))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn categories_and_insights_can_be_read(_app: Application) -> laravel::Result<()> {
    let category = create!(Category { name: "Abroad" }).await?;

    create!(JobApplication {
        company_name: "Acme",
        position: "Engineer",
        category_id: category.id
    })
    .await?;
    create!(JobApplication {
        company_name: "Globex",
        position: "Engineer",
        status: Status::Rejected
    })
    .await?;

    let categories = ok("list_categories", json!({})).await;

    assert_eq!(
        categories["categories"],
        json!([{ "name": "Abroad", "description": null, "applications": 1 }])
    );

    let insights = ok("get_insights", json!({})).await;

    assert_eq!(insights["totals"]["total"], 2);
    assert_eq!(insights["totals"]["rejected"], 1);

    Ok(())
}
