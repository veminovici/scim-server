use axum::{
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::{info, Level};
use tracing_subscriber;

mod handlers;
mod models;
mod service;

use handlers::*;
use service::ScimService;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting SCIM Server...");

    // Create the SCIM service
    let service = Arc::new(ScimService::new());

    // Build the application routes
    let app = Router::new()
        // Service Provider Configuration
        .route("/ServiceProviderConfig", get(get_service_provider_config))
        
        // Schemas
        .route("/Schemas", get(get_schemas))
        
        // Resource Types
        .route("/ResourceTypes", get(get_resource_types))
        
        // Users
        .route("/Users", post(create_user))
        .route("/Users", get(list_users))
        .route("/Users/.search", post(search_users))
        .route("/Users/:id", get(get_user))
        .route("/Users/:id", put(update_user))
        .route("/Users/:id", delete(delete_user))
        
        // Groups
        .route("/Groups", post(create_group))
        .route("/Groups", get(list_groups))
        .route("/Groups/.search", post(search_groups))
        .route("/Groups/:id", get(get_group))
        .route("/Groups/:id", put(update_group))
        .route("/Groups/:id", delete(delete_group))
        
        // Health check
        .route("/health", get(health_check))
        
        // Add middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods(Any)
                        .allow_headers(Any),
                ),
        )
        .with_state(service);

    // Start the server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind to address");

    info!("SCIM Server listening on http://0.0.0.0:3000");
    info!("Available endpoints:");
    info!("  GET  /ServiceProviderConfig - Service provider configuration");
    info!("  GET  /Schemas - List available schemas");
    info!("  GET  /ResourceTypes - List resource types");
    info!("  POST /Users - Create user");
    info!("  GET  /Users - List users");
    info!("  POST /Users/.search - Search users");
    info!("  GET  /Users/:id - Get user by ID");
    info!("  PUT  /Users/:id - Update user");
    info!("  DELETE /Users/:id - Delete user");
    info!("  POST /Groups - Create group");
    info!("  GET  /Groups - List groups");
    info!("  POST /Groups/.search - Search groups");
    info!("  GET  /Groups/:id - Get group by ID");
    info!("  PUT  /Groups/:id - Update group");
    info!("  DELETE /Groups/:id - Delete group");
    info!("  GET  /health - Health check");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}

async fn health_check() -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "service": "scim-server"
    })))
}
