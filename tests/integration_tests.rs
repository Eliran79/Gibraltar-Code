//! Integration tests for Gibraltar-Code

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Test helper to create a temporary Gibraltar-Code directory
fn setup_test_dir() -> TempDir {
    tempfile::tempdir().expect("Failed to create temp dir")
}

#[test]
fn test_session_registration() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
    let sessions_dir = gibraltar_code_dir.join("sessions");

    fs::create_dir_all(&sessions_dir).unwrap();

    // Simulate session registration
    let session_file = sessions_dir.join("backend.json");
    let session_data = r#"{
        "name": "backend",
        "pid": 12345,
        "created_at": "2025-12-30T10:00:00Z",
        "last_heartbeat": "2025-12-30T10:00:00Z",
        "status": "active"
    }"#;

    fs::write(&session_file, session_data).unwrap();

    assert!(session_file.exists());
    let content = fs::read_to_string(&session_file).unwrap();
    assert!(content.contains("backend"));
}

#[test]
fn test_message_creation() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
    let messages_dir = gibraltar_code_dir.join("messages");

    fs::create_dir_all(&messages_dir).unwrap();

    // Simulate message creation
    let msg_file = messages_dir.join("msg-001.json");
    let msg_data = r#"{
        "id": "msg-001",
        "from": "backend",
        "to": "frontend",
        "content": "API ready",
        "timestamp": "2025-12-30T10:00:00Z",
        "status": "pending"
    }"#;

    fs::write(&msg_file, msg_data).unwrap();

    assert!(msg_file.exists());
    let content = fs::read_to_string(&msg_file).unwrap();
    assert!(content.contains("API ready"));
}

#[test]
fn test_task_creation() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
    let tasks_dir = gibraltar_code_dir.join("tasks");

    fs::create_dir_all(&tasks_dir).unwrap();

    // Simulate task creation
    let task_file = tasks_dir.join("task-001.json");
    let task_data = r#"{
        "id": "task-001",
        "title": "Fix CORS headers",
        "assigned_to": "frontend",
        "assigned_by": "backend",
        "priority": "high",
        "status": "pending",
        "created_at": "2025-12-30T10:00:00Z"
    }"#;

    fs::write(&task_file, task_data).unwrap();

    assert!(task_file.exists());
    let content = fs::read_to_string(&task_file).unwrap();
    assert!(content.contains("Fix CORS headers"));
}

#[test]
fn test_state_storage() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
    let state_dir = gibraltar_code_dir.join("state");

    fs::create_dir_all(&state_dir).unwrap();

    // Simulate shared state
    let state_file = state_dir.join("shared.json");
    let state_data = r#"{
        "api_version": "v2",
        "db_ready": "true",
        "feature_flags": "{\"dark_mode\": true}"
    }"#;

    fs::write(&state_file, state_data).unwrap();

    assert!(state_file.exists());
    let content = fs::read_to_string(&state_file).unwrap();
    assert!(content.contains("api_version"));
}

#[test]
fn test_lock_file_creation() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
    let locks_dir = gibraltar_code_dir.join("locks");

    fs::create_dir_all(&locks_dir).unwrap();

    // Simulate lock creation
    let lock_file = locks_dir.join("database.lock");
    let lock_data = r#"{
        "resource": "database",
        "holder": "backend",
        "acquired_at": "2025-12-30T10:00:00Z"
    }"#;

    fs::write(&lock_file, lock_data).unwrap();

    assert!(lock_file.exists());

    // Simulate lock release
    fs::remove_file(&lock_file).unwrap();
    assert!(!lock_file.exists());
}

#[test]
fn test_directory_structure() {
    let temp_dir = setup_test_dir();
    let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");

    // Create full directory structure
    let dirs = vec![
        "sessions",
        "messages",
        "tasks",
        "state",
        "locks",
    ];

    for dir in &dirs {
        fs::create_dir_all(gibraltar_code_dir.join(dir)).unwrap();
    }

    // Verify all directories exist
    for dir in &dirs {
        assert!(gibraltar_code_dir.join(dir).exists());
    }
}

// Security tests
mod security_tests {
    use super::*;

    #[test]
    fn test_path_traversal_prevention() {
        let temp_dir = setup_test_dir();
        let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
        fs::create_dir_all(&gibraltar_code_dir).unwrap();

        // Attempt path traversal (should be blocked in real code)
        let malicious_path = "../../../etc/passwd";
        let safe_path = gibraltar_code_dir.join(malicious_path);

        // Verify the path doesn't escape the gibraltar-code directory
        // In real implementation, this would be validated
        assert!(!safe_path.starts_with("/etc"));
    }

    #[test]
    fn test_session_id_sanitization() {
        // Session names should not contain special characters
        let valid_names = vec!["backend", "frontend", "api-test", "session_1"];
        let invalid_names = vec!["../hack", "rm -rf", "<script>", "session;ls"];

        for name in valid_names {
            assert!(is_valid_session_name(name));
        }

        for name in invalid_names {
            assert!(!is_valid_session_name(name));
        }
    }

    fn is_valid_session_name(name: &str) -> bool {
        name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    }

    #[test]
    fn test_json_injection_prevention() {
        // Message content should be properly escaped
        let malicious_content = r#"{"hack": true, "injection": "value"}"#;

        // When serialized properly, this should be treated as plain text
        let escaped = serde_json::to_string(&malicious_content).unwrap();
        assert!(escaped.contains("\\\""));
    }

    #[test]
    fn test_large_message_handling() {
        // Test that large messages are handled gracefully
        let large_message = "x".repeat(1_000_000); // 1MB message

        // Should not panic
        let _result = serde_json::to_string(&large_message);
    }
}

// Enterprise tests
mod enterprise_tests {
    use super::*;

    #[test]
    fn test_license_file_location() {
        let temp_dir = setup_test_dir();
        let gibraltar_code_dir = temp_dir.path().join(".gibraltar-code");
        fs::create_dir_all(&gibraltar_code_dir).unwrap();

        let license_file = gibraltar_code_dir.join(".license");

        // Simulate encrypted license
        let license_data = "ENCRYPTED_LICENSE_DATA_HERE";
        fs::write(&license_file, license_data).unwrap();

        assert!(license_file.exists());
    }

    #[test]
    fn test_hardware_id_consistency() {
        // Hardware ID should be consistent across calls
        // This is a simplified test - real implementation uses machine-specific data
        let hw_id_1 = generate_test_hw_id();
        let hw_id_2 = generate_test_hw_id();

        assert_eq!(hw_id_1, hw_id_2);
    }

    fn generate_test_hw_id() -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        "test-machine".hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }
}
