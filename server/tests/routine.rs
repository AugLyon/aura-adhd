mod common;
use common::*;

const MORNING: &str = "/api/v1/routine?period=morning";

#[tokio::test]
async fn new_account_gets_the_sample_routine() {
    let app = setup().await;
    let token = register(&app).await;

    let (s, list) = call(&app, "GET", MORNING, Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    let names: Vec<_> = list.as_array().unwrap().iter().map(|a| a["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Gấp chăn", "Đánh răng", "Ăn sáng", "Đi học"]);
    let brush: u64 = list[1]["steps"].as_array().unwrap().iter().map(|s| s["duration_secs"].as_u64().unwrap()).sum();
    assert_eq!(brush, 180);

    let (_, noon) = call(&app, "GET", "/api/v1/routine?period=noon", Some(&token), None).await;
    assert_eq!(noon.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn put_replaces_the_period_and_keeps_order() {
    let app = setup().await;
    let token = register(&app).await;
    let (_, mut list) = call(&app, "GET", MORNING, Some(&token), None).await;

    // Brushing 2 → 3 minutes (total 3 → 4), and move "Ăn sáng" after "Đi học".
    list[1]["steps"][1]["duration_secs"] = json!(180);
    let arr = list.as_array_mut().unwrap();
    arr.swap(2, 3);
    let (s, saved) = call(&app, "PUT", MORNING, Some(&token), Some(list.clone())).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(saved, list);

    let (_, again) = call(&app, "GET", MORNING, Some(&token), None).await;
    assert_eq!(again, list);
    let total: u64 = again[1]["steps"].as_array().unwrap().iter().map(|s| s["duration_secs"].as_u64().unwrap()).sum();
    assert_eq!(total, 240);
    assert_eq!(again[3]["name"], "Ăn sáng");

    // Other periods are untouched.
    let (_, evening) = call(&app, "GET", "/api/v1/routine?period=evening", Some(&token), None).await;
    assert_eq!(evening.as_array().unwrap().len(), 3);

    // Empty list clears the period.
    let (s, empty) = call(&app, "PUT", MORNING, Some(&token), Some(json!([]))).await;
    assert_eq!((s, empty), (StatusCode::OK, json!([])));
}

#[tokio::test]
async fn put_rejects_invalid_activities() {
    let app = setup().await;
    let token = register(&app).await;
    let (_, list) = call(&app, "GET", MORNING, Some(&token), None).await;
    let cases = [
        ("name", json!("  ")),
        ("start_time", json!("25:00")),
        ("icon", json!("rocket")),
        ("steps", json!([])),
    ];
    for (field, value) in cases {
        let mut bad = list.clone();
        bad[0][field] = value.clone();
        let (s, _) = call(&app, "PUT", MORNING, Some(&token), Some(bad)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{field} = {value}");
    }
    let mut long = list.clone();
    long[0]["steps"][0]["duration_secs"] = json!(3601);
    assert_eq!(call(&app, "PUT", MORNING, Some(&token), Some(long)).await.0, StatusCode::BAD_REQUEST);

    // Failed saves leave the stored routine as it was.
    let (_, after) = call(&app, "GET", MORNING, Some(&token), None).await;
    assert_eq!(after, list);
}

#[tokio::test]
async fn routine_is_private_and_needs_a_valid_period() {
    let app = setup().await;
    let token = register(&app).await;
    assert_eq!(call(&app, "GET", MORNING, None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, "GET", "/api/v1/routine?period=night", Some(&token), None).await.0, StatusCode::BAD_REQUEST);

    // A second family does not see or change the first one's routine.
    let mut other = nam();
    other["email"] = json!("other@aura.test");
    let (_, reg) = call(&app, "POST", "/api/v1/auth/register", None, Some(other)).await;
    let other_token = reg["token"].as_str().unwrap();
    call(&app, "PUT", MORNING, Some(other_token), Some(json!([]))).await;
    let (_, mine) = call(&app, "GET", MORNING, Some(&token), None).await;
    assert_eq!(mine.as_array().unwrap().len(), 4);
}
