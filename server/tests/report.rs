mod common;
use common::*;

#[tokio::test]
async fn report_counts_what_the_child_did_this_week() {
    let (app, db) = setup_with_db().await;
    let token = register(&app).await;

    let (s, empty) = call(&app, "GET", "/api/v1/report/weekly?tz=420", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(empty["enough_data"], false);
    assert_eq!(empty["metrics"].as_array().unwrap().len(), 5);
    assert_eq!(empty["day_labels"].as_array().unwrap().len(), 7);

    for kind in ["routine_activity_done", "routine_activity_done", "calm_done", "story_read", "aac_spoken"] {
        call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": kind }]))).await;
    }
    // Something from three weeks ago must not count.
    sqlx::query("INSERT INTO events (user_id, kind, created_at) VALUES (1, 'calm_done', unixepoch() - 21 * 86400)").execute(&db).await.unwrap();

    let (_, r) = call(&app, "GET", "/api/v1/report/weekly?tz=420", Some(&token), None).await;
    let total = |kind: &str| r["metrics"].as_array().unwrap().iter().find(|m| m["kind"] == kind).unwrap()["total"].as_u64().unwrap();
    assert_eq!((total("routine_activity_done"), total("calm_done"), total("story_read"), total("emotion_done"), total("aac_spoken")), (2, 1, 1, 0, 1));
    assert_eq!(r["enough_data"], true);
    // Everything just happened, so it's on the last (today) bar.
    let routine = r["metrics"][2]["per_day"].as_array().unwrap();
    assert_eq!(routine[6], 2);
    assert!(routine[..6].iter().all(|n| n == 0));
}

#[tokio::test]
async fn report_is_private_and_validates_the_timezone() {
    let app = setup().await;
    let token = register(&app).await;
    call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done" }]))).await;

    let mut other = nam();
    other["email"] = json!("other@aura.test");
    let (_, reg) = call(&app, "POST", "/api/v1/auth/register", None, Some(other)).await;
    let (_, r) = call(&app, "GET", "/api/v1/report/weekly", Some(reg["token"].as_str().unwrap()), None).await;
    assert_eq!(r["metrics"][3]["total"], 0);

    assert_eq!(call(&app, "GET", "/api/v1/report/weekly?tz=900", Some(&token), None).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, "GET", "/api/v1/report/weekly?tz=abc", Some(&token), None).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, "GET", "/api/v1/report/weekly", None, None).await.0, StatusCode::UNAUTHORIZED);
}
