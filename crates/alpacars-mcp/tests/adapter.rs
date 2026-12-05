//! Checks the HTTP requests the alpacars-backed gateway sends, against a mock Alpaca.
//! When an alpacars upgrade changes behavior, these are the tests that catch it.

use alpacars_mcp::adapter::AlpacarsGateway;
use alpacars_mcp_core::{params::*, GatewayError, MarketDataGateway, TradingGateway};
use serde_json::{json, Value};
use wiremock::{
    matchers::{body_partial_json, method, path, query_param},
    Mock, MockServer, Request, ResponseTemplate,
};

const ORDER_JSON: &str = r#"{
  "id": "61e69015-8549-4bfd-b9c3-01e75843f47d",
  "client_order_id": "eb9e2aaa-f71a-4f51-b5b4-52a6c565dad4",
  "created_at": "2021-03-16T18:38:01.942282Z",
  "updated_at": "2021-03-16T18:38:01.942282Z",
  "submitted_at": "2021-03-16T18:38:01.937734Z",
  "filled_at": null, "expired_at": null, "canceled_at": null, "failed_at": null,
  "replaced_at": null, "replaced_by": null, "replaces": null,
  "asset_id": "904837e3-3b76-47ec-b432-046db621571b",
  "symbol": "AAPL", "asset_class": "us_equity", "notional": null,
  "qty": "1", "filled_qty": "0", "filled_avg_price": null,
  "order_class": "bracket", "order_type": "limit", "type": "limit", "side": "buy",
  "time_in_force": "gtc", "limit_price": "150", "stop_price": null,
  "status": "accepted", "extended_hours": false, "legs": null,
  "trail_percent": null, "trail_price": null, "hwm": null
}"#;

async fn setup() -> (MockServer, AlpacarsGateway) {
    let server = MockServer::start().await;
    let gw = AlpacarsGateway::with_base_urls("key", "secret", &server.uri(), &server.uri())
        .expect("gateway");
    (server, gw)
}

#[tokio::test]
async fn submit_bracket_order_sends_expected_body() {
    let (server, gw) = setup().await;
    Mock::given(method("POST"))
        .and(path("/v2/orders"))
        .and(body_partial_json(json!({
            "symbol": "AAPL",
            "side": "buy",
            "type": "limit",
            "qty": "1",
            "limit_price": "150",
            "time_in_force": "gtc",
            "order_class": "bracket",
            "take_profit": { "limit_price": "170" },
            "stop_loss": { "stop_price": "140" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_string(ORDER_JSON))
        .expect(1)
        .mount(&server)
        .await;

    let out = gw
        .submit_order(&SubmitOrderParams {
            symbol: "AAPL".into(),
            side: Some(OrderSide::Buy),
            order_type: Some(OrderType::Limit),
            time_in_force: Some(TimeInForce::Gtc),
            qty: Some("1".into()),
            limit_price: Some("150".into()),
            take_profit_limit_price: Some("170".into()),
            stop_loss_stop_price: Some("140".into()),
            ..Default::default()
        })
        .await
        .expect("submit");
    assert_eq!(out["symbol"], "AAPL");
    assert_eq!(out["status"], "accepted");
}

#[tokio::test]
async fn notional_market_order_omits_qty() {
    let (server, gw) = setup().await;
    Mock::given(method("POST"))
        .and(path("/v2/orders"))
        .respond_with(ResponseTemplate::new(200).set_body_string(ORDER_JSON))
        .mount(&server)
        .await;

    gw.submit_order(&SubmitOrderParams {
        symbol: "AAPL".into(),
        side: Some(OrderSide::Sell),
        notional: Some("250".into()),
        ..Default::default()
    })
    .await
    .unwrap();

    let body: Value = server.received_requests().await.unwrap()[0]
        .body_json()
        .unwrap();
    assert_eq!(body["notional"], "250");
    assert_eq!(body["type"], "market");
    assert_eq!(body["side"], "sell");
    assert_eq!(body["time_in_force"], "day");
    assert!(body.get("qty").is_none(), "{body}");
    assert!(body.get("order_class").is_none(), "{body}");
}

fn event_order() -> SubmitOrderParams {
    SubmitOrderParams {
        symbol: "KXFEDDECISION-26DEC-H0".into(),
        side: Some(OrderSide::Buy),
        order_type: Some(OrderType::Limit),
        time_in_force: Some(TimeInForce::Gtd),
        qty: Some("10".into()),
        limit_price: Some("0.42".into()),
        event_outcome: Some(EventOutcome::Yes),
        expires_at: Some("2026-12-31T21:00:00Z".into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn event_contract_gtd_order_sends_outcome_and_expiry() {
    let (server, gw) = setup().await;
    Mock::given(method("POST"))
        .and(path("/v2/orders"))
        .and(body_partial_json(json!({
            "symbol": "KXFEDDECISION-26DEC-H0",
            "side": "buy",
            "type": "limit",
            "qty": "10",
            "limit_price": "0.42",
            "time_in_force": "gtd",
            "event_outcome": "yes",
            "expires_at": "2026-12-31T21:00:00Z"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_string(ORDER_JSON))
        .expect(1)
        .mount(&server)
        .await;

    gw.submit_order(&event_order()).await.expect("submit");
}

#[tokio::test]
async fn bad_expires_at_is_an_input_error() {
    let (server, gw) = setup().await;
    let mut p = event_order();
    p.expires_at = Some("new year's eve".into());
    let err = gw.submit_order(&p).await.unwrap_err();
    assert!(
        matches!(&err, GatewayError::InvalidInput(m) if m.contains("expires_at")),
        "{err:?}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn api_errors_map_to_gateway_errors() {
    let (server, gw) = setup().await;
    Mock::given(method("GET"))
        .and(path("/v2/account"))
        .respond_with(
            ResponseTemplate::new(403)
                .set_body_json(json!({ "code": 40310000, "message": "forbidden" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/clock"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({ "code": 40110000, "message": "bad key" })),
        )
        .mount(&server)
        .await;

    match gw.get_account().await {
        Err(GatewayError::Api {
            status: 403,
            message,
            ..
        }) => assert_eq!(message, "forbidden"),
        other => panic!("unexpected {other:?}"),
    }
    assert!(matches!(gw.get_clock().await, Err(GatewayError::Auth(_))));
}

#[tokio::test]
async fn invalid_inputs_fail_before_any_request() {
    let (server, gw) = setup().await;
    let err = gw.cancel_order("not-a-uuid").await.unwrap_err();
    assert!(matches!(err, GatewayError::InvalidInput(_)), "{err:?}");
    let err = gw
        .get_orders(&GetOrdersParams {
            after: Some("last tuesday".into()),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(err, GatewayError::InvalidInput(_)), "{err:?}");
    let err = gw
        .get_account_activities(&AccountActivitiesParams {
            activity_types: Some(vec!["NOT_A_TYPE".into()]),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(err, GatewayError::InvalidInput(_)), "{err:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn get_orders_maps_filters_to_query() {
    let (server, gw) = setup().await;
    Mock::given(method("GET"))
        .and(path("/v2/orders"))
        .and(query_param("status", "closed"))
        .and(query_param("symbols", "AAPL,MSFT"))
        .and(query_param("direction", "asc"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[]"))
        .expect(1)
        .mount(&server)
        .await;

    let out = gw
        .get_orders(&GetOrdersParams {
            status: Some(OrderStatusFilter::Closed),
            symbols: Some(vec!["AAPL".into(), "MSFT".into()]),
            direction: Some(SortDirection::Asc),
            limit: Some(5),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(out, json!([]));
}

#[tokio::test]
async fn stock_bars_fetch_one_page_and_return_the_token() {
    let (server, gw) = setup().await;
    // A next_page_token is present, but the gateway must not follow it.
    Mock::given(method("GET"))
        .and(path("/v2/stocks/bars"))
        .and(query_param("symbols", "AAPL"))
        .and(query_param("timeframe", "15Min"))
        .and(query_param("limit", "2"))
        .and(query_param("feed", "iex"))
        .and(query_param("adjustment", "split,spin-off"))
        .and(query_param("start", "2026-01-02T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bars": { "AAPL": [
                { "t": "2026-01-02T14:30:00Z", "o": 1.0, "h": 2.0, "l": 0.5, "c": 1.5, "v": 100, "n": 3, "vw": 1.2 },
                { "t": "2026-01-02T14:45:00Z", "o": 1.5, "h": 2.5, "l": 1.0, "c": 2.0, "v": 200, "n": 4, "vw": 1.8 }
            ]},
            "next_page_token": "abc"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let out = gw
        .get_stock_bars(&StockBarsParams {
            symbols: vec!["AAPL".into()],
            timeframe: Some("15min".into()),
            start: Some("2026-01-02T00:00:00Z".into()),
            limit: Some(2),
            feed: Some(StockFeed::Iex),
            adjustment: Some(vec![Adjustment::Split, Adjustment::SpinOff]),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(out["next_page_token"], "abc");
    assert_eq!(out["bars"]["AAPL"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn news_and_option_chain_are_single_page() {
    let (server, gw) = setup().await;
    Mock::given(method("GET"))
        .and(path("/v1beta1/news"))
        .and(query_param("symbols", "TSLA"))
        .and(query_param("limit", "3"))
        .and(query_param("page_token", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "news": [], "next_page_token": "p3"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1beta1/options/snapshots/AAPL"))
        .and(query_param("type", "call"))
        .and(query_param("feed", "indicative"))
        .and(query_param("expiration_date", "2026-01-16"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "snapshots": {}, "next_page_token": "more"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let news = gw
        .get_news(&NewsParams {
            symbols: Some(vec!["TSLA".into()]),
            limit: Some(3),
            page_token: Some("p2".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(news["next_page_token"], "p3");

    let chain = gw
        .get_option_chain(&OptionChainParams {
            underlying_symbol: "AAPL".into(),
            contract_type: Some(ContractType::Call),
            feed: Some(OptionsFeed::Indicative),
            expiration_date: Some("2026-01-16".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(chain["next_page_token"], "more");

    let err = gw
        .get_option_chain(&OptionChainParams {
            underlying_symbol: "../v2/account".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(err, GatewayError::InvalidInput(_)));
}

#[tokio::test]
async fn cancel_order_reports_the_request() {
    let (server, gw) = setup().await;
    let id = "61e69015-8549-4bfd-b9c3-01e75843f47d";
    Mock::given(method("DELETE"))
        .and(path(format!("/v2/orders/{id}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let out = gw.cancel_order(id).await.unwrap();
    assert_eq!(out["status"], "cancel_requested");
}

#[tokio::test]
async fn crypto_bars_use_v1beta3_us_location() {
    let (server, gw) = setup().await;
    Mock::given(method("GET"))
        .and(path("/v1beta3/crypto/us/bars"))
        .and(query_param("symbols", "BTC/USD"))
        .and(query_param("timeframe", "1Day"))
        .respond_with(|_: &Request| {
            ResponseTemplate::new(200).set_body_json(json!({ "bars": {}, "next_page_token": null }))
        })
        .expect(1)
        .mount(&server)
        .await;
    gw.get_crypto_bars(&CryptoBarsParams {
        symbols: vec!["BTC/USD".into()],
        ..Default::default()
    })
    .await
    .unwrap();
}
