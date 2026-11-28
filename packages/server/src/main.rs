mod mcp;
mod routes;

use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use routes::AppState;
use exameow_core::config::ConfigStore;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let config_store = ConfigStore::new("ExameowServer").unwrap_or_else(|_| {
        eprintln!("Warning: could not init config store, using transient store");
        ConfigStore::new("ExameowServerTransient").unwrap()
    });
    let state = Arc::new(AppState { config_store });

    let mcp_service = if mcp::enabled() {
        Some(mcp::build(
            state.config_store.clone(),
            env!("CARGO_PKG_VERSION"),
        ))
    } else {
        None
    };

    let static_dir =
        std::env::var("STATIC_DIR").unwrap_or_else(|_| "frontend/dist".to_string());

    let app = Router::new()
        .route("/api/models", get(routes::get_models))
        .route("/api/generate", post(routes::generate_exam_handler))
        .route("/api/import/document", post(routes::import_document_questions))
        .route("/api/answer", post(routes::answer_handler))
        .route("/api/judge", post(routes::judge_handler))
        .route("/api/explain", post(routes::explain_handler))
        .route("/api/chat", post(routes::chat_handler))
        .route("/api/export", get(routes::export_handler))
        .route("/api/export/xlsx", post(routes::export_xlsx_handler))
        .route("/api/config/save", post(routes::save_config_handler))
        .route("/api/config/load", get(routes::load_config_handler))
        .route("/api/config/server", get(routes::server_config_info_handler))
        .fallback_service(ServeDir::new(&static_dir))
        .with_state(state);

    let app = match mcp_service {
        Some(service) => {
            println!("MCP endpoint enabled at /mcp (bearer token: MCP_TOKEN or MCP_TOKEN_FILE)");
            app.merge(exameow_mcp::router(service))
        }
        None => app,
    };

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .unwrap();
    println!("Exameow server running on http://127.0.0.1:{port}");
    // Connect info lets the MCP layer tell loopback apart from LAN clients.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap();
}
