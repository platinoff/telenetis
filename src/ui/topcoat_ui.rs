//! Topcoat UI shell (feature `topcoat-ui`, default on).
//!
//! Topcoat owns the listener and serves the static UI pages; the existing
//! axum app stays mounted inside via `TowerRoute`. Because the app is normally
//! served with `into_make_service_with_connect_info` and the proxy POST gate
//! reads `ConnectInfo`, a bridge layer copies Topcoat's `RemoteAddr` into
//! `ConnectInfo` so the gate keeps its semantics.

use std::future::Future;

use axum::{
    extract::{ConnectInfo, Request},
    middleware::Next as AxumNext,
    response::Response,
};
use topcoat::{
    context::Cx,
    router::{
        header, page, response::response_headers, tower::TowerRoute, Body, HeaderValue, Layer,
        LayerFuture, Next, Path, RemoteAddr, Router as TopcoatRouter,
    },
    view::{view, NodeViewParts, PartsWriter, View},
};

const BOARD_HTML: &str = include_str!("templates/board.html");

/// Initial `<body>` class from the source document, so the Topcoat page keeps
/// the same platform marker the axum page ships on first paint.
fn body_class(html: &str) -> &str {
    html.find("<body")
        .and_then(|i| {
            let tag = &html[i..];
            let tag = &tag[..tag.find('>')?];
            let start = tag.find("class=\"")? + "class=\"".len();
            let rest = &tag[start..];
            Some(&rest[..rest.find('"')?])
        })
        .unwrap_or_default()
}

/// Queues `Cache-Control: no-store` on `/board`, matching the axum `page()`
/// helper: the Telegram WebView caches aggressively and would keep showing a
/// stale page after a redeploy.
struct BoardNoStore;

impl Layer for BoardNoStore {
    fn path(&self) -> Option<&Path> {
        Some(Path::new("/board"))
    }

    fn handle<'a>(&'a self, cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
        Box::pin(async move {
            response_headers(cx)
                .append(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            next.run(cx, body).await
        })
    }
}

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
    let class = body_class(BOARD_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body class=(class)>(RawHtml(body.to_string()))</body>
        </html>
    })
}

/// Copies Topcoat `RemoteAddr` into axum `ConnectInfo` when missing.
async fn bridge_remote_addr(mut req: Request, next: AxumNext) -> Response {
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
        .layer(BoardNoStore)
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
