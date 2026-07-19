//! HTTP server for Gibraltar-Code Web UI
//!
//! Provides REST API endpoints and serves the web dashboard.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use super::{discovery::{SessionDiscovery, DiscoveryConfig}, storage};

/// Server configuration
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub ui_path: Option<PathBuf>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            ui_path: Some(PathBuf::from("ui/dist")),
        }
    }
}

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub storage_dir: PathBuf,
    pub discovery: Arc<SessionDiscovery>,
}

impl AppState {
    pub fn new() -> anyhow::Result<Self> {
        let storage_dir = storage::get_gibraltar_code_dir()?;
        let discovery = Arc::new(SessionDiscovery::new(storage_dir.clone(), DiscoveryConfig::default()));
        Ok(Self {
            storage_dir,
            discovery,
        })
    }
}

/// API error response
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
    pub message: String,
}

impl ApiError {
    pub fn new(error: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            error: error.into(),
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.error.as_str() {
            "not_found" => StatusCode::NOT_FOUND,
            "bad_request" => StatusCode::BAD_REQUEST,
            "conflict" => StatusCode::CONFLICT,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(self)).into_response()
    }
}

/// Run the HTTP server
pub async fn run_server(config: ServerConfig) -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gibraltar-code=info,tower_http=debug".into()),
        )
        .init();

    let app_state = AppState::new()?;

    // Build router with API routes
    let api_routes = Router::new()
        // Sessions
        .route("/sessions", get(list_sessions))
        .route("/sessions/{id}", get(get_session))
        .route("/sessions/{id}", delete(delete_session))
        // Messages
        .route("/messages", get(list_messages))
        .route("/messages", post(send_message))
        .route("/messages/{id}", get(get_message))
        .route("/messages/{id}", delete(delete_message))
        // Tasks
        .route("/tasks", get(list_tasks))
        .route("/tasks", post(create_task))
        .route("/tasks/{id}", get(get_task))
        .route("/tasks/{id}", patch(update_task))
        .route("/tasks/{id}", delete(delete_task))
        // State
        .route("/state", get(list_state))
        .route("/state/{key}", get(get_state_value))
        .route("/state/{key}", put(set_state_value))
        .route("/state/{key}", delete(delete_state_value))
        // Locks
        .route("/locks", get(list_locks))
        .route("/barriers", get(list_barriers))
        // Status
        .route("/status", get(get_status))
        .route("/health", get(health_check))
        // Enterprise
        .route("/enterprise", get(get_enterprise_info))
        .route("/enterprise/sync", post(trigger_sync))
        .route("/enterprise/register", post(register_trial));

    let mut app = Router::new()
        .nest("/api", api_routes)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);

    // Add static file serving if UI path exists
    if let Some(ui_path) = &config.ui_path {
        if ui_path.exists() {
            let serve_dir = ServeDir::new(ui_path)
                .not_found_service(ServeFile::new(ui_path.join("index.html")));
            app = app.fallback_service(serve_dir);
            tracing::info!("Serving UI from {:?}", ui_path);
        } else {
            tracing::warn!("UI path {:?} does not exist, skipping static file serving", ui_path);
        }
    }

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!("Starting Gibraltar-Code server on http://{}", addr);

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C signal handler");
    tracing::info!("Shutdown signal received");
}

// =============================================================================
// Session Handlers
// =============================================================================

#[derive(Debug, Serialize)]
struct SessionResponse {
    id: String,
    name: String,
    project_dir: String,
    registered_at: String,
    last_heartbeat: String,
    health: String,
    capabilities: Vec<String>,
    pid: Option<u32>,
    uptime_seconds: i64,
    message_count: usize,
    task_count: usize,
}

async fn list_sessions(State(state): State<AppState>) -> Result<Json<Vec<SessionResponse>>, ApiError> {
    let sessions = state
        .discovery
        .discover_all()
        .map_err(|e: anyhow::Error| ApiError::new("internal_error", e.to_string()))?;

    let responses: Vec<SessionResponse> = sessions
        .into_iter()
        .map(|s| SessionResponse {
            id: s.name.clone(),
            name: s.name.clone(),
            project_dir: state.storage_dir.to_string_lossy().to_string(),
            registered_at: s.last_heartbeat.to_rfc3339(),
            last_heartbeat: s.last_heartbeat.to_rfc3339(),
            health: format!("{:?}", s.health).to_lowercase(),
            capabilities: vec![],
            pid: s.pid,
            uptime_seconds: s.uptime_seconds,
            message_count: s.message_count,
            task_count: s.task_count,
        })
        .collect();

    Ok(Json(responses))
}

async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SessionResponse>, ApiError> {
    let sessions = state
        .discovery
        .discover_all()
        .map_err(|e: anyhow::Error| ApiError::new("internal_error", e.to_string()))?;

    let session = sessions
        .into_iter()
        .find(|s| s.name == id)
        .ok_or_else(|| ApiError::new("not_found", "Session not found"))?;

    Ok(Json(SessionResponse {
        id: session.name.clone(),
        name: session.name.clone(),
        project_dir: state.storage_dir.to_string_lossy().to_string(),
        registered_at: session.last_heartbeat.to_rfc3339(),
        last_heartbeat: session.last_heartbeat.to_rfc3339(),
        health: format!("{:?}", session.health).to_lowercase(),
        capabilities: vec![],
        pid: session.pid,
        uptime_seconds: session.uptime_seconds,
        message_count: session.message_count,
        task_count: session.task_count,
    }))
}

async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let session_file = state.storage_dir.join("sessions").join(format!("{}.json", id));
    if session_file.exists() {
        std::fs::remove_file(&session_file)
            .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    }
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================================
// Message Handlers
// =============================================================================

#[derive(Debug, Serialize, Deserialize)]
struct MessageResponse {
    id: String,
    from: String,
    to: String,
    content: String,
    timestamp: String,
    read: bool,
    priority: Option<String>,
    thread_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MessageFilters {
    to: Option<String>,
    from: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SendMessageRequest {
    to: String,
    content: String,
    priority: Option<String>,
    thread_id: Option<String>,
}

async fn list_messages(
    State(state): State<AppState>,
    Query(filters): Query<MessageFilters>,
) -> Result<Json<Vec<MessageResponse>>, ApiError> {
    let messages_dir = state.storage_dir.join("messages");
    if !messages_dir.exists() {
        return Ok(Json(vec![]));
    }

    let mut messages = Vec::new();
    for entry in std::fs::read_dir(&messages_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?
    {
        let entry = entry.map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if entry.path().extension().map_or(false, |ext| ext == "json") {
            let content = std::fs::read_to_string(entry.path())
                .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
            if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&content) {
                let to = msg.get("to").and_then(|v| v.as_str()).unwrap_or("");
                let from = msg.get("from").and_then(|v| v.as_str()).unwrap_or("");

                // Apply filters
                if let Some(ref filter_to) = filters.to {
                    if to != filter_to {
                        continue;
                    }
                }
                if let Some(ref filter_from) = filters.from {
                    if from != filter_from {
                        continue;
                    }
                }

                messages.push(MessageResponse {
                    id: msg.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    from: from.to_string(),
                    to: to.to_string(),
                    content: msg.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    timestamp: msg.get("timestamp").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    read: msg.get("read").and_then(|v| v.as_bool()).unwrap_or(false),
                    priority: msg.get("priority").and_then(|v| v.as_str()).map(String::from),
                    thread_id: msg.get("thread_id").and_then(|v| v.as_str()).map(String::from),
                });
            }
        }
    }

    // Sort by timestamp descending
    messages.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    Ok(Json(messages))
}

async fn get_message(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<MessageResponse>, ApiError> {
    let message_file = state.storage_dir.join("messages").join(format!("{}.json", id));
    if !message_file.exists() {
        return Err(ApiError::new("not_found", "Message not found"));
    }

    let content = std::fs::read_to_string(&message_file)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    let msg: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok(Json(MessageResponse {
        id: msg.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        from: msg.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        to: msg.get("to").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        content: msg.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        timestamp: msg.get("timestamp").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        read: msg.get("read").and_then(|v| v.as_bool()).unwrap_or(false),
        priority: msg.get("priority").and_then(|v| v.as_str()).map(String::from),
        thread_id: msg.get("thread_id").and_then(|v| v.as_str()).map(String::from),
    }))
}

async fn send_message(
    State(state): State<AppState>,
    Json(req): Json<SendMessageRequest>,
) -> Result<(StatusCode, Json<MessageResponse>), ApiError> {
    let id = uuid::Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().to_rfc3339();
    let priority = req.priority.clone().unwrap_or_else(|| "normal".to_string());

    let message = serde_json::json!({
        "id": id,
        "from": "web-ui",
        "to": req.to,
        "content": req.content,
        "timestamp": timestamp,
        "read": false,
        "priority": priority,
        "thread_id": req.thread_id,
    });

    let messages_dir = state.storage_dir.join("messages");
    std::fs::create_dir_all(&messages_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    let message_file = messages_dir.join(format!("{}.json", id));
    std::fs::write(&message_file, serde_json::to_string_pretty(&message).unwrap())
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            id,
            from: "web-ui".to_string(),
            to: req.to,
            content: req.content,
            timestamp,
            read: false,
            priority: Some(priority),
            thread_id: req.thread_id,
        }),
    ))
}

async fn delete_message(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let message_file = state.storage_dir.join("messages").join(format!("{}.json", id));
    if message_file.exists() {
        std::fs::remove_file(&message_file)
            .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    }
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================================
// Task Handlers
// =============================================================================

#[derive(Debug, Serialize, Deserialize)]
struct TaskResponse {
    id: String,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    assignee: Option<String>,
    creator: String,
    created_at: String,
    updated_at: String,
    result: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TaskFilters {
    status: Option<String>,
    assignee: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CreateTaskRequest {
    title: String,
    description: Option<String>,
    priority: Option<String>,
    assignee: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateTaskRequest {
    status: Option<String>,
    result: Option<String>,
    assignee: Option<String>,
    priority: Option<String>,
}

async fn list_tasks(
    State(state): State<AppState>,
    Query(filters): Query<TaskFilters>,
) -> Result<Json<Vec<TaskResponse>>, ApiError> {
    let tasks_dir = state.storage_dir.join("tasks");
    if !tasks_dir.exists() {
        return Ok(Json(vec![]));
    }

    let mut tasks = Vec::new();
    for entry in std::fs::read_dir(&tasks_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?
    {
        let entry = entry.map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if entry.path().extension().map_or(false, |ext| ext == "json") {
            let content = std::fs::read_to_string(entry.path())
                .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
            if let Ok(task) = serde_json::from_str::<serde_json::Value>(&content) {
                let status = task.get("status").and_then(|v| v.as_str()).unwrap_or("pending");
                let assignee = task.get("assignee").and_then(|v| v.as_str());

                // Apply filters
                if let Some(ref filter_status) = filters.status {
                    if status != filter_status {
                        continue;
                    }
                }
                if let Some(ref filter_assignee) = filters.assignee {
                    if assignee != Some(filter_assignee.as_str()) {
                        continue;
                    }
                }

                tasks.push(TaskResponse {
                    id: task.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    title: task.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    description: task.get("description").and_then(|v| v.as_str()).map(String::from),
                    status: status.to_string(),
                    priority: task.get("priority").and_then(|v| v.as_str()).unwrap_or("medium").to_string(),
                    assignee: assignee.map(String::from),
                    creator: task.get("creator").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    created_at: task.get("created_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    updated_at: task.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    result: task.get("result").and_then(|v| v.as_str()).map(String::from),
                });
            }
        }
    }

    // Sort by created_at descending
    tasks.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(Json(tasks))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, ApiError> {
    let task_file = state.storage_dir.join("tasks").join(format!("{}.json", id));
    if !task_file.exists() {
        return Err(ApiError::new("not_found", "Task not found"));
    }

    let content = std::fs::read_to_string(&task_file)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    let task: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok(Json(TaskResponse {
        id: task.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        title: task.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        description: task.get("description").and_then(|v| v.as_str()).map(String::from),
        status: task.get("status").and_then(|v| v.as_str()).unwrap_or("pending").to_string(),
        priority: task.get("priority").and_then(|v| v.as_str()).unwrap_or("medium").to_string(),
        assignee: task.get("assignee").and_then(|v| v.as_str()).map(String::from),
        creator: task.get("creator").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        created_at: task.get("created_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        updated_at: task.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        result: task.get("result").and_then(|v| v.as_str()).map(String::from),
    }))
}

async fn create_task(
    State(state): State<AppState>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>), ApiError> {
    let id = format!("task-{}", uuid::Uuid::new_v4().to_string().split('-').next().unwrap());
    let now = chrono::Utc::now().to_rfc3339();
    let priority = req.priority.clone().unwrap_or_else(|| "medium".to_string());

    let task = serde_json::json!({
        "id": id,
        "title": req.title,
        "description": req.description,
        "status": "pending",
        "priority": priority,
        "assignee": req.assignee,
        "creator": "web-ui",
        "created_at": now,
        "updated_at": now,
    });

    let tasks_dir = state.storage_dir.join("tasks");
    std::fs::create_dir_all(&tasks_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    let task_file = tasks_dir.join(format!("{}.json", id));
    std::fs::write(&task_file, serde_json::to_string_pretty(&task).unwrap())
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(TaskResponse {
            id,
            title: req.title,
            description: req.description,
            status: "pending".to_string(),
            priority,
            assignee: req.assignee,
            creator: "web-ui".to_string(),
            created_at: now.clone(),
            updated_at: now,
            result: None,
        }),
    ))
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let task_file = state.storage_dir.join("tasks").join(format!("{}.json", id));
    if !task_file.exists() {
        return Err(ApiError::new("not_found", "Task not found"));
    }

    let content = std::fs::read_to_string(&task_file)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    let mut task: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    // Update fields
    if let Some(status) = req.status {
        task["status"] = serde_json::json!(status);
    }
    if let Some(result) = req.result {
        task["result"] = serde_json::json!(result);
    }
    if let Some(assignee) = req.assignee {
        task["assignee"] = serde_json::json!(assignee);
    }
    if let Some(priority) = req.priority {
        task["priority"] = serde_json::json!(priority);
    }
    task["updated_at"] = serde_json::json!(chrono::Utc::now().to_rfc3339());

    std::fs::write(&task_file, serde_json::to_string_pretty(&task).unwrap())
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok(Json(TaskResponse {
        id: task.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        title: task.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        description: task.get("description").and_then(|v| v.as_str()).map(String::from),
        status: task.get("status").and_then(|v| v.as_str()).unwrap_or("pending").to_string(),
        priority: task.get("priority").and_then(|v| v.as_str()).unwrap_or("medium").to_string(),
        assignee: task.get("assignee").and_then(|v| v.as_str()).map(String::from),
        creator: task.get("creator").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        created_at: task.get("created_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        updated_at: task.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        result: task.get("result").and_then(|v| v.as_str()).map(String::from),
    }))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let task_file = state.storage_dir.join("tasks").join(format!("{}.json", id));
    if task_file.exists() {
        std::fs::remove_file(&task_file)
            .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    }
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================================
// State Handlers
// =============================================================================

#[derive(Debug, Serialize)]
struct StateEntry {
    key: String,
    value: serde_json::Value,
    updated_at: String,
    updated_by: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SetStateRequest {
    value: serde_json::Value,
}

async fn list_state(State(state): State<AppState>) -> Result<Json<Vec<StateEntry>>, ApiError> {
    let state_dir = state.storage_dir.join("state");
    if !state_dir.exists() {
        return Ok(Json(vec![]));
    }

    let mut entries = Vec::new();
    for entry in std::fs::read_dir(&state_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?
    {
        let entry = entry.map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if entry.path().extension().map_or(false, |ext| ext == "json") {
            let content = std::fs::read_to_string(entry.path())
                .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
            if let Ok(data) = serde_json::from_str::<serde_json::Value>(&content) {
                let key = entry.path().file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                entries.push(StateEntry {
                    key,
                    value: data.get("value").cloned().unwrap_or(serde_json::Value::Null),
                    updated_at: data.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    updated_by: data.get("updated_by").and_then(|v| v.as_str()).map(String::from),
                });
            }
        }
    }

    Ok(Json(entries))
}

async fn get_state_value(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<StateEntry>, ApiError> {
    let state_file = state.storage_dir.join("state").join(format!("{}.json", key));
    if !state_file.exists() {
        return Err(ApiError::new("not_found", "State key not found"));
    }

    let content = std::fs::read_to_string(&state_file)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    let data: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok(Json(StateEntry {
        key,
        value: data.get("value").cloned().unwrap_or(serde_json::Value::Null),
        updated_at: data.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        updated_by: data.get("updated_by").and_then(|v| v.as_str()).map(String::from),
    }))
}

async fn set_state_value(
    State(state): State<AppState>,
    Path(key): Path<String>,
    Json(req): Json<SetStateRequest>,
) -> Result<Json<StateEntry>, ApiError> {
    let state_dir = state.storage_dir.join("state");
    std::fs::create_dir_all(&state_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    let now = chrono::Utc::now().to_rfc3339();
    let data = serde_json::json!({
        "value": req.value,
        "updated_at": now,
        "updated_by": "web-ui",
    });

    let state_file = state_dir.join(format!("{}.json", key));
    std::fs::write(&state_file, serde_json::to_string_pretty(&data).unwrap())
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?;

    Ok(Json(StateEntry {
        key,
        value: req.value,
        updated_at: now,
        updated_by: Some("web-ui".to_string()),
    }))
}

async fn delete_state_value(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<StatusCode, ApiError> {
    let state_file = state.storage_dir.join("state").join(format!("{}.json", key));
    if state_file.exists() {
        std::fs::remove_file(&state_file)
            .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
    }
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================================
// Lock Handlers
// =============================================================================

#[derive(Debug, Serialize)]
struct LockResponse {
    resource: String,
    holder: String,
    acquired_at: String,
    expires_at: Option<String>,
}

#[derive(Debug, Serialize)]
struct BarrierResponse {
    name: String,
    required_count: usize,
    current_count: usize,
    participants: Vec<String>,
    created_at: String,
}

async fn list_locks(State(state): State<AppState>) -> Result<Json<Vec<LockResponse>>, ApiError> {
    let locks_dir = state.storage_dir.join("locks");
    if !locks_dir.exists() {
        return Ok(Json(vec![]));
    }

    let mut locks = Vec::new();
    for entry in std::fs::read_dir(&locks_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?
    {
        let entry = entry.map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if entry.path().extension().map_or(false, |ext| ext == "lock") {
            let content = std::fs::read_to_string(entry.path())
                .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
            if let Ok(lock) = serde_json::from_str::<serde_json::Value>(&content) {
                locks.push(LockResponse {
                    resource: entry.path().file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string(),
                    holder: lock.get("holder").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    acquired_at: lock.get("acquired_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    expires_at: lock.get("expires_at").and_then(|v| v.as_str()).map(String::from),
                });
            }
        }
    }

    Ok(Json(locks))
}

async fn list_barriers(State(state): State<AppState>) -> Result<Json<Vec<BarrierResponse>>, ApiError> {
    let barriers_dir = state.storage_dir.join("barriers");
    if !barriers_dir.exists() {
        return Ok(Json(vec![]));
    }

    let mut barriers = Vec::new();
    for entry in std::fs::read_dir(&barriers_dir)
        .map_err(|e| ApiError::new("internal_error", e.to_string()))?
    {
        let entry = entry.map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if entry.path().extension().map_or(false, |ext| ext == "json") {
            let content = std::fs::read_to_string(entry.path())
                .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
            if let Ok(barrier) = serde_json::from_str::<serde_json::Value>(&content) {
                barriers.push(BarrierResponse {
                    name: entry.path().file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string(),
                    required_count: barrier.get("required_count").and_then(|v| v.as_u64()).unwrap_or(0) as usize,
                    current_count: barrier.get("current_count").and_then(|v| v.as_u64()).unwrap_or(0) as usize,
                    participants: barrier.get("participants")
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                    created_at: barrier.get("created_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                });
            }
        }
    }

    Ok(Json(barriers))
}

// =============================================================================
// Status Handlers
// =============================================================================

#[derive(Debug, Serialize)]
struct SystemStatus {
    version: String,
    uptime_seconds: u64,
    session_count: usize,
    message_count: usize,
    task_count: usize,
    storage_path: String,
    healthy: bool,
}

#[derive(Debug, Serialize)]
struct HealthCheck {
    status: String,
    checks: std::collections::HashMap<String, HealthCheckItem>,
}

#[derive(Debug, Serialize)]
struct HealthCheckItem {
    status: String,
    message: Option<String>,
}

async fn get_status(State(state): State<AppState>) -> Result<Json<SystemStatus>, ApiError> {
    let sessions = state.discovery.discover_all().unwrap_or_default();

    let messages_dir = state.storage_dir.join("messages");
    let message_count = if messages_dir.exists() {
        std::fs::read_dir(&messages_dir)
            .map(|dir| dir.filter_map(|e| e.ok()).count())
            .unwrap_or(0)
    } else {
        0
    };

    let tasks_dir = state.storage_dir.join("tasks");
    let task_count = if tasks_dir.exists() {
        std::fs::read_dir(&tasks_dir)
            .map(|dir| dir.filter_map(|e| e.ok()).count())
            .unwrap_or(0)
    } else {
        0
    };

    Ok(Json(SystemStatus {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: 0, // Would need to track server start time
        session_count: sessions.len(),
        message_count,
        task_count,
        storage_path: state.storage_dir.to_string_lossy().to_string(),
        healthy: true,
    }))
}

async fn health_check(State(state): State<AppState>) -> Result<Json<HealthCheck>, ApiError> {
    let mut checks = std::collections::HashMap::new();

    // Check storage
    let storage_ok = state.storage_dir.exists();
    checks.insert(
        "storage".to_string(),
        HealthCheckItem {
            status: if storage_ok { "ok" } else { "error" }.to_string(),
            message: if storage_ok { None } else { Some("Storage directory not found".to_string()) },
        },
    );

    // Check discovery
    let discovery_ok = state.discovery.discover_all().is_ok();
    checks.insert(
        "discovery".to_string(),
        HealthCheckItem {
            status: if discovery_ok { "ok" } else { "error" }.to_string(),
            message: None,
        },
    );

    let all_ok = checks.values().all(|c| c.status == "ok");

    Ok(Json(HealthCheck {
        status: if all_ok { "ok" } else { "degraded" }.to_string(),
        checks,
    }))
}

// =============================================================================
// Enterprise Handlers
// =============================================================================

#[derive(Debug, Serialize)]
struct EnterpriseInfo {
    licensed: bool,
    license_type: Option<String>,
    expires_at: Option<String>,
    features: Vec<String>,
    seats_used: Option<usize>,
    seats_total: Option<usize>,
    last_sync: Option<String>,
}

async fn get_enterprise_info(State(state): State<AppState>) -> Result<Json<EnterpriseInfo>, ApiError> {
    let license_file = state.storage_dir.join("license.json");

    if license_file.exists() {
        let content = std::fs::read_to_string(&license_file)
            .map_err(|e| ApiError::new("internal_error", e.to_string()))?;
        if let Ok(license) = serde_json::from_str::<serde_json::Value>(&content) {
            return Ok(Json(EnterpriseInfo {
                licensed: true,
                license_type: license.get("tier").and_then(|v| v.as_str()).map(String::from),
                expires_at: license.get("expires_at").and_then(|v| v.as_str()).map(String::from),
                features: license.get("features")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default(),
                seats_used: license.get("seats_used").and_then(|v| v.as_u64()).map(|v| v as usize),
                seats_total: license.get("seats_total").and_then(|v| v.as_u64()).map(|v| v as usize),
                last_sync: license.get("last_sync").and_then(|v| v.as_str()).map(String::from),
            }));
        }
    }

    Ok(Json(EnterpriseInfo {
        licensed: false,
        license_type: None,
        expires_at: None,
        features: vec!["local-messaging".to_string(), "basic-tasks".to_string()],
        seats_used: None,
        seats_total: None,
        last_sync: None,
    }))
}

#[derive(Debug, Serialize)]
struct SyncResponse {
    message: String,
}

async fn trigger_sync() -> Result<Json<SyncResponse>, ApiError> {
    // TODO: Integrate with actual sync module
    Ok(Json(SyncResponse {
        message: "Sync triggered".to_string(),
    }))
}

#[derive(Debug, Deserialize)]
struct RegisterTrialRequest {
    email: String,
}

async fn register_trial(
    Json(req): Json<RegisterTrialRequest>,
) -> Result<Json<SyncResponse>, ApiError> {
    // TODO: Integrate with actual license registration
    Ok(Json(SyncResponse {
        message: format!("Trial registration requested for {}", req.email),
    }))
}
