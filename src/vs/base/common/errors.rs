// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/errors.ts (VS Code 1.150).
// Dynamic `any` errors are represented by VsError; DOM-only pieces are omitted.

use serde_json::json;
use std::sync::{Arc, Mutex, OnceLock};

pub type ErrorListenerCallback = Arc<dyn Fn(&VsError) + Send + Sync>;
pub type ErrorListenerUnbind = Arc<dyn Fn() + Send + Sync>;

/// Runtime representation of the error shapes used by VS Code core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VsError {
    pub name: String,
    pub message: String,
    pub stack: Option<String>,
    pub code: Option<String>,
    pub syscall: Option<String>,
    pub no_telemetry: bool,
}

impl VsError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            name: "Error".to_string(),
            message: message.into(),
            stack: None,
            code: None,
            syscall: None,
            no_telemetry: false,
        }
    }

    pub fn with_name(name: impl Into<String>, message: impl Into<String>) -> Self {
        let mut error = Self::new(message);
        error.name = name.into();
        error
    }
}

pub const CANCELED_NAME: &str = "Canceled";

pub fn cancellation_error() -> VsError {
    VsError::with_name(CANCELED_NAME, CANCELED_NAME)
}

pub fn pending_migration_error(message: impl Into<String>) -> VsError {
    VsError::with_name("PendingMigrationError", message)
}

pub fn is_pending_migration_error(error: &VsError) -> bool {
    error.name == "PendingMigrationError"
}

pub fn canceled() -> VsError {
    cancellation_error()
}

pub fn illegal_argument(name: Option<&str>) -> VsError {
    match name {
        Some(name) => VsError::new(format!("Illegal argument: {}", name)),
        None => VsError::new("Illegal argument"),
    }
}

pub fn illegal_state(name: Option<&str>) -> VsError {
    match name {
        Some(name) => VsError::new(format!("Illegal state: {}", name)),
        None => VsError::new("Illegal state"),
    }
}

pub fn readonly_error(name: Option<&str>) -> VsError {
    match name {
        Some(name) => VsError::with_name(
            "TypeError",
            format!("{} is read-only and cannot be changed", name),
        ),
        None => VsError::with_name("TypeError", "Cannot change read-only property"),
    }
}

pub fn not_implemented_error(message: Option<&str>) -> VsError {
    let mut error = VsError::with_name("Error", "NotImplemented");
    if let Some(message) = message {
        error.message = message.to_string();
    }
    error
}

pub fn not_supported_error(message: Option<&str>) -> VsError {
    let mut error = VsError::with_name("Error", "NotSupported");
    if let Some(message) = message {
        error.message = message.to_string();
    }
    error
}

pub fn expected_error() -> VsError {
    VsError::new("")
}

pub fn error_no_telemetry(message: Option<&str>) -> VsError {
    let mut error = VsError::new(message.unwrap_or(""));
    error.name = "CodeExpectedError".to_string();
    error.no_telemetry = true;
    error
}

pub fn bug_indicating_error(message: Option<&str>) -> VsError {
    VsError::new(message.unwrap_or("An unexpected bug occurred."))
}

pub fn is_error_no_telemetry(error: &VsError) -> bool {
    error.name == "CodeExpectedError"
}

pub fn error_no_telemetry_from_error(error: &VsError) -> VsError {
    if is_error_no_telemetry(error) {
        return error.clone();
    }
    let mut result = error_no_telemetry(None);
    result.message = error.message.clone();
    result.stack = error.stack.clone();
    result
}

/// Checks if the given error represents a cancelled operation.
pub fn is_cancellation_error(error: &VsError) -> bool {
    error.name == CANCELED_NAME && error.message == CANCELED_NAME
}

/// See https://github.com/microsoft/vscode-remote-release/issues/6481
pub fn is_sig_pipe_error(error: &VsError) -> bool {
    error.code.as_deref() == Some("EPIPE")
        && error
            .syscall
            .as_deref()
            .is_some_and(|syscall| syscall.to_ascii_uppercase() == "WRITE")
}

pub fn get_error_code(error: &VsError) -> Option<String> {
    error.code.clone()
}

pub fn get_error_message(error: &VsError) -> String {
    if !error.message.is_empty() {
        return error.message.clone();
    }
    if let Some(stack) = &error.stack {
        return stack.split('\n').next().unwrap_or("").to_string();
    }
    format!("{:?}", error)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedError {
    pub is_error: bool,
    pub name: String,
    pub message: String,
    pub stack: String,
    pub no_telemetry: bool,
    pub code: Option<String>,
    pub cause: Option<Box<SerializedError>>,
}

pub fn transform_error_for_serialization(error: &VsError) -> SerializedError {
    SerializedError {
        is_error: true,
        name: error.name.clone(),
        message: error.message.clone(),
        stack: error.stack.clone().unwrap_or_default(),
        no_telemetry: is_error_no_telemetry(error),
        code: error.code.clone(),
        cause: None,
    }
}

pub fn transform_error_from_serialization(data: &SerializedError) -> VsError {
    let mut error = if data.no_telemetry {
        error_no_telemetry(None)
    } else {
        VsError::with_name(data.name.clone(), data.message.clone())
    };
    error.message = data.message.clone();
    error.stack = Some(data.stack.clone());
    error.code = data.code.clone();
    error
}

impl SerializedError {
    pub fn to_json(&self) -> serde_json::Value {
        json!({
            "$isError": self.is_error,
            "name": self.name,
            "message": self.message,
            "stack": self.stack,
            "noTelemetry": self.no_telemetry,
            "code": self.code,
        })
    }
}

/// Avoids a circular dependency on Emitter by implementing a subset of Event.
pub struct ErrorHandler {
    listeners: Arc<Mutex<Vec<(u64, ErrorListenerCallback)>>>,
    next_listener_id: u64,
    unexpected_error_handler: Arc<dyn Fn(&VsError) + Send + Sync>,
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl ErrorHandler {
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(Mutex::new(Vec::new())),
            next_listener_id: 0,
            unexpected_error_handler: Arc::new(|_error| {}),
        }
    }

    pub fn add_listener(&mut self, listener: ErrorListenerCallback) -> ErrorListenerUnbind {
        let id = self.next_listener_id;
        self.next_listener_id += 1;
        self.listeners
            .lock()
            .expect("error handler lock poisoned")
            .push((id, listener));
        let listeners = self.listeners.clone();
        Arc::new(move || {
            listeners
                .lock()
                .expect("error handler lock poisoned")
                .retain(|(listener_id, _)| *listener_id != id);
        })
    }

    pub fn set_unexpected_error_handler(&mut self, handler: Arc<dyn Fn(&VsError) + Send + Sync>) {
        self.unexpected_error_handler = handler;
    }

    pub fn get_unexpected_error_handler(&self) -> Arc<dyn Fn(&VsError) + Send + Sync> {
        self.unexpected_error_handler.clone()
    }

    pub fn on_unexpected_error(&self, error: &VsError) {
        (self.unexpected_error_handler)(error);
        let listeners: Vec<_> = self
            .listeners
            .lock()
            .expect("error handler lock poisoned")
            .iter()
            .map(|(_, listener)| listener.clone())
            .collect();
        for listener in listeners {
            listener(error);
        }
    }

    /// For external errors the listeners are not called.
    pub fn on_unexpected_external_error(&self, error: &VsError) {
        (self.unexpected_error_handler)(error);
    }
}

static ERROR_HANDLER: OnceLock<Mutex<ErrorHandler>> = OnceLock::new();

pub fn error_handler() -> &'static Mutex<ErrorHandler> {
    ERROR_HANDLER.get_or_init(|| Mutex::new(ErrorHandler::new()))
}

pub fn set_unexpected_error_handler(handler: Arc<dyn Fn(&VsError) + Send + Sync>) {
    error_handler()
        .lock()
        .expect("error handler lock poisoned")
        .set_unexpected_error_handler(handler);
}

pub fn on_bug_indicating_error(error: &VsError) {
    error_handler()
        .lock()
        .expect("error handler lock poisoned")
        .on_unexpected_error(error);
}

pub fn on_unexpected_error(error: &VsError) {
    if !is_cancellation_error(error) {
        error_handler()
            .lock()
            .expect("error handler lock poisoned")
            .on_unexpected_error(error);
    }
}

pub fn on_unexpected_external_error(error: &VsError) {
    if !is_cancellation_error(error) {
        error_handler()
            .lock()
            .expect("error handler lock poisoned")
            .on_unexpected_external_error(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_error_shape() {
        let error = cancellation_error();
        assert_eq!(error.name, "Canceled");
        assert!(is_cancellation_error(&error));
        assert_eq!(get_error_message(&error), "Canceled");
    }

    #[test]
    fn sigpipe_requires_both_fields() {
        let mut error = VsError::new("broken pipe");
        error.code = Some("EPIPE".to_string());
        assert!(!is_sig_pipe_error(&error));
        error.syscall = Some("write".to_string());
        assert!(is_sig_pipe_error(&error));
    }

    #[test]
    fn serialization_roundtrip() {
        let mut error = error_no_telemetry(Some("expected"));
        error.stack = Some("stack".to_string());
        let serialized = transform_error_for_serialization(&error);
        assert!(serialized.no_telemetry);
        let restored = transform_error_from_serialization(&serialized);
        assert_eq!(restored.name, "CodeExpectedError");
        assert_eq!(restored.message, "expected");
    }
}
