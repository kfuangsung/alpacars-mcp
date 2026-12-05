use alpacars::trading::requests::{
    ClosePositionRequest, GetAccountActivitiesRequest, GetCalendarRequest,
    GetOptionContractsRequest, GetOrdersRequest, GetPortfolioHistoryRequest, OrderRequest,
    ReplaceOrderRequest, StopLossRequest, TakeProfitRequest,
};
use alpacars_mcp_core::{params::*, GatewayError, GatewayResult, TradingGateway};
use async_trait::async_trait;
use serde_json::json;

use super::{convert::*, AlpacarsGateway};

#[async_trait]
impl TradingGateway for AlpacarsGateway {
    async fn get_account(&self) -> GatewayResult {
        json(self.trading.get_account().await)
    }

    async fn get_positions(&self) -> GatewayResult {
        json(self.trading.get_all_positions().await)
    }

    async fn get_position(&self, symbol_or_asset_id: &str) -> GatewayResult {
        json(self.trading.get_open_position(symbol_or_asset_id).await)
    }

    async fn get_orders(&self, p: &GetOrdersParams) -> GatewayResult {
        let req = GetOrdersRequest {
            status: opt_wire(p.status.as_ref())?,
            limit: p.limit,
            after: opt_timestamp("after", p.after.as_ref())?,
            until: opt_timestamp("until", p.until.as_ref())?,
            direction: opt_wire(p.direction.as_ref())?,
            nested: p.nested,
            symbols: p.symbols.as_deref().map(csv),
            side: opt_wire(p.side.as_ref())?,
            ..Default::default()
        };
        json(self.trading.get_orders(Some(&req)).await)
    }

    async fn get_order(&self, p: &GetOrderParams) -> GatewayResult {
        match (&p.order_id, &p.client_order_id) {
            (Some(id), _) => {
                let id = uuid("order_id", id)?;
                json(self.trading.get_order_by_id(&id, None).await)
            }
            (None, Some(client_id)) => json(self.trading.get_order_by_client_id(client_id).await),
            (None, None) => Err(GatewayError::InvalidInput(
                "give `order_id` or `client_order_id`".into(),
            )),
        }
    }

    async fn get_asset(&self, symbol_or_asset_id: &str) -> GatewayResult {
        json(self.trading.get_asset(symbol_or_asset_id).await)
    }

    async fn get_clock(&self) -> GatewayResult {
        json(self.trading.get_clock().await)
    }

    async fn get_calendar(&self, p: &GetCalendarParams) -> GatewayResult {
        let req = GetCalendarRequest {
            start: opt_date("start", p.start.as_ref())?,
            end: opt_date("end", p.end.as_ref())?,
            ..Default::default()
        };
        json(self.trading.get_calendar(Some(&req)).await)
    }

    async fn get_portfolio_history(&self, p: &PortfolioHistoryParams) -> GatewayResult {
        let req = GetPortfolioHistoryRequest {
            period: p.period.clone(),
            timeframe: opt_wire(p.timeframe.as_ref())?,
            start: opt_timestamp("start", p.start.as_ref())?,
            end: opt_timestamp("end", p.end.as_ref())?,
            ..Default::default()
        };
        json(self.trading.get_portfolio_history(Some(&req)).await)
    }

    async fn get_account_activities(&self, p: &AccountActivitiesParams) -> GatewayResult {
        let activity_types = p
            .activity_types
            .as_ref()
            .map(|types| {
                types
                    .iter()
                    .map(|t| wire_str(&t.to_ascii_uppercase()))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let req = GetAccountActivitiesRequest {
            activity_types,
            date: opt_date("date", p.date.as_ref())?,
            after: opt_timestamp("after", p.after.as_ref())?,
            until: opt_timestamp("until", p.until.as_ref())?,
            direction: opt_wire(p.direction.as_ref())?,
            page_size: p.page_size,
            page_token: p.page_token.clone(),
            ..Default::default()
        };
        json(self.trading.get_account_activities(Some(&req)).await)
    }

    async fn get_watchlists(&self) -> GatewayResult {
        json(self.trading.get_watchlists().await)
    }

    async fn get_option_contracts(&self, p: &OptionContractsParams) -> GatewayResult {
        let req = GetOptionContractsRequest {
            underlying_symbols: Some(csv(&p.underlying_symbols)),
            expiration_date: opt_date("expiration_date", p.expiration_date.as_ref())?,
            expiration_date_gte: opt_date("expiration_date_gte", p.expiration_date_gte.as_ref())?,
            expiration_date_lte: opt_date("expiration_date_lte", p.expiration_date_lte.as_ref())?,
            contract_type: opt_wire(p.contract_type.as_ref())?,
            strike_price_gte: p.strike_price_gte.clone(),
            strike_price_lte: p.strike_price_lte.clone(),
            limit: p.limit,
            page_token: p.page_token.clone(),
            ..Default::default()
        };
        json(self.trading.get_option_contracts(&req).await)
    }

    async fn submit_order(&self, p: &SubmitOrderParams) -> GatewayResult {
        let side = p
            .side
            .as_ref()
            .ok_or_else(|| GatewayError::InvalidInput("`side` is required".into()))?;
        let side = wire(side)?;
        let mut order = match (&p.qty, &p.notional) {
            (Some(qty), _) => OrderRequest::market(&p.symbol, side, qty),
            (None, Some(notional)) => OrderRequest::market_notional(&p.symbol, side, notional),
            (None, None) => {
                return Err(GatewayError::InvalidInput(
                    "give `qty` or `notional`".into(),
                ))
            }
        };
        order.order_type = wire(&p.order_type())?;
        order.time_in_force = wire(&p.time_in_force())?;
        order.limit_price = p.limit_price.clone();
        order.stop_price = p.stop_price.clone();
        order.trail_price = p.trail_price.clone();
        order.trail_percent = p.trail_percent.clone();
        order.extended_hours = p.extended_hours;
        order.client_order_id = p.client_order_id.clone();
        order.event_outcome = opt_wire(p.event_outcome.as_ref())?;
        order.expires_at = opt_timestamp("expires_at", p.expires_at.as_ref())?;

        order.take_profit =
            p.take_profit_limit_price
                .clone()
                .map(|limit_price| TakeProfitRequest {
                    limit_price,
                    ..Default::default()
                });
        order.stop_loss = p
            .stop_loss_stop_price
            .clone()
            .map(|stop_price| StopLossRequest {
                stop_price,
                limit_price: p.stop_loss_limit_price.clone(),
                ..Default::default()
            });
        order.order_class = match (&order.take_profit, &order.stop_loss) {
            (Some(_), Some(_)) => Some(wire_str("bracket")?),
            (Some(_), None) | (None, Some(_)) => Some(wire_str("oto")?),
            (None, None) => None,
        };
        json(self.trading.submit_order(&order).await)
    }

    async fn replace_order(&self, p: &ReplaceOrderParams) -> GatewayResult {
        let id = uuid("order_id", &p.order_id)?;
        let req = ReplaceOrderRequest {
            qty: p.qty.clone(),
            time_in_force: opt_wire(p.time_in_force.as_ref())?,
            limit_price: p.limit_price.clone(),
            stop_price: p.stop_price.clone(),
            trail: p.trail.clone(),
            client_order_id: p.client_order_id.clone(),
            ..Default::default()
        };
        json(self.trading.replace_order_by_id(&id, &req).await)
    }

    async fn cancel_order(&self, order_id: &str) -> GatewayResult {
        let id = uuid("order_id", order_id)?;
        self.trading.cancel_order_by_id(&id).await.map_err(error)?;
        Ok(json!({ "order_id": order_id, "status": "cancel_requested" }))
    }

    async fn cancel_all_orders(&self) -> GatewayResult {
        json(self.trading.cancel_orders().await)
    }

    async fn close_position(&self, p: &ClosePositionParams) -> GatewayResult {
        let req = ClosePositionRequest {
            qty: p.qty.clone(),
            percentage: p.percentage.clone(),
            ..Default::default()
        };
        json(
            self.trading
                .close_position(&p.symbol_or_asset_id, Some(&req))
                .await,
        )
    }

    async fn close_all_positions(&self, p: &CloseAllPositionsParams) -> GatewayResult {
        json(self.trading.close_all_positions(p.cancel_orders).await)
    }
}
