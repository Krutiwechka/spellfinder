use spells_core::{ApiClient, Health, Spells, Traits};
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

#[tokio::test]
async fn health_returns_ok() {
    let server = MockServer::start().await;
    server
        .register(
            Mock::given(method("GET"))
                .and(path("/api/v1/health"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(
                        serde_json::from_str::<Health>(include_str!(
                            "../../../contract/examples/health.json"
                        ))
                        .unwrap(),
                    ),
                ),
        )
        .await;
    let client = ApiClient::build(server.uri());
    let health = client.health().await.unwrap();
    assert_eq!(
        health,
        Health {
            status: "ok".to_string()
        }
    );
}
#[tokio::test]
async fn list_triats_returns_items_from_contract() {
    let server = MockServer::start().await;
    server
        .register(
            Mock::given(method("GET"))
                .and(path("/api/v1/traits"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(
                        serde_json::from_str::<Traits>(include_str!(
                            "../../../contract/examples/traits.json"
                        ))
                        .unwrap(),
                    ),
                ),
        )
        .await;
    let client = ApiClient::build(server.uri());
    let traits = client.list_traits().await.unwrap();
    assert_eq!(
        traits,
        serde_json::from_str::<Traits>(include_str!("../../../contract/examples/traits.json"))
            .unwrap()
            .items
    );
}
#[tokio::test]
async fn list_spells_returns_items_from_contract() {
    let server = MockServer::start().await;
    server
        .register(
            Mock::given(method("GET"))
                .and(path("/api/v1/spells"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(
                        serde_json::from_str::<Spells>(include_str!(
                            "../../../contract/examples/spells.json"
                        ))
                        .unwrap(),
                    ),
                ),
        )
        .await;
    let client = ApiClient::build(server.uri());
    let spells = client.list_spells().await.unwrap();
    assert_eq!(
        spells,
        serde_json::from_str::<Spells>(include_str!("../../../contract/examples/spells.json"))
            .unwrap()
            .items
    );
}
