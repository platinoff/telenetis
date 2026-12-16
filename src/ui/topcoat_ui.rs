//! Topcoat UI shell (feature `topcoat-ui`, default off).
//!
//! Topcoat owns the listener and serves the static UI pages; the existing
//! axum app stays mounted inside via `TowerRoute`. Because the app is normally
//! served with `into_make_service_with_connect_info` and the proxy POST gate
//! reads `ConnectInfo`, a bridge layer copies Topcoat's `RemoteAddr` into
//! `ConnectInfo` so the gate keeps its semantics.

use std::future::Future;

use axum::{
    extract::{ConnectInfo, Request},
    middleware::Next,
    response::Response,
};
use topcoat::{
    context::Cx,
    router::{page, tower::TowerRoute, RemoteAddr, Router as TopcoatRouter},
    view::{view, NodeViewParts, PartsWriter, View},
};

const BOARD_HTML: &str = include_str!("templates/board.html");

/// Trusted raw HTML node: renders repo-owned markup verbatim.
/// Never pass user input through this (XSS).
struct RawHtml(String);

impl NodeViewParts for RawHtml {
    fn into_view_parts(self, _cx: &Cx, parts: &mut PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Splits the UI document into `<head>` inner and `<body>` inner content.
fn split_doc(html: &str) -> (&str, &str) {
    let head_open = html.find("<head>").map(|i| i + "<head>".len()).unwrap_or(0);
    let head_close = html.find("</head>").unwrap_or(html.len());
    let body_open = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(html.len());
    let body_close = html.find("</body>").unwrap_or(html.len());
    (&html[head_open..head_close], &html[body_open..body_close])
}

#[page("/board")]
async fn board(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, body) = split_doc(BOARD_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body>(RawHtml(body.to_string()))</body>
        </html>
    })
}

/// Copies Topcoat `RemoteAddr` into axum `ConnectInfo` when missing.
async fn bridge_remote_addr(mut req: Request, next: Next) -> Response {
    if req
        .extensions()
        .get::<ConnectInfo<std::net::SocketAddr>>()
        .is_none()
    {
        if let Some(remote) = req.extensions().get::<RemoteAddr>() {
            let addr = remote.0;
            req.extensions_mut().insert(ConnectInfo(addr));
        }
    }
    next.run(req).await
}

/// Topcoat outer router with the existing axum app mounted inside.
pub fn topcoat_router(app: axum::Router) -> TopcoatRouter {
    let app = app.layer(axum::middleware::from_fn(bridge_remote_addr));
    TopcoatRouter::builder()
        .page(board)
        .route(TowerRoute::any("/{*rest}", app))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_board_document() {
        let (head, body) = split_doc(BOARD_HTML);
        assert!(head.contains("<title>") || head.contains("<meta"));
        assert!(!head.contains("<body"));
        assert!(!body.contains("</body>"));
    }
}
