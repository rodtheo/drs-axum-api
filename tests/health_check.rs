// `tokio::test` is the testing equivalent of `tokio::main`.
// It also spares you from having to specify the `#[test]` attribute.
//
// You can inspect what code gets generated using
// `cargo expand --test health_check` (<- name of the test file)
use serde::Deserialize;


#[derive(Deserialize, PartialEq, Debug)]
struct MyApiResponse {
    status: String,
    message: String,
}

#[tokio::test]
async fn health_check_works() {
    // Arrange
    spawn_app().await;
    // We need to bring in `reqwest`
    // to perform HTTP requests against our application.
    let client = reqwest::Client::new();
    // Act
    let response = client
    .get("http://0.0.0.0:3000/health_check")
    .send()
    .await
    .expect("Failed to execute request.");
    // Assert

    let api_response: MyApiResponse = response
    .json()
    .await
    .expect("Failed to parse JSON response.");

    // assert!(response.status().is_server_error());
    assert_eq!(api_response, MyApiResponse {
        status: "ok".to_string(),
        message: "Server is running".to_string(),
    });
    // assert_eq!(Some(0), response.content_length());
}

async fn spawn_app() {
    // We bind to port 0 to let the OS assign us a random available port.
    let server = drs_axum_api::run().await.expect("Failed to bind address");
    let _ = tokio::spawn(server.into_future());
}