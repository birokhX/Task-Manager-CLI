use thiserror::Error;

use crate::task::model::Task;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Task with ID {0} already exists")]
    AlreadyExists(u64),
    #[error("Task with ID {0} was not found")]
    NotFound(u64),
    #[error("Repository operation failed: {0}")]
    OperationFailed(String),
    #[error("Storage error: {0}")]
    Storage(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
pub trait TaskRepository {
    fn insert(&mut self, task: Task) -> Result<(), RepositoryError>;
    fn update(&mut self, task: Task) -> Result<(), RepositoryError>;
    fn delete(&mut self, id: u64) -> Result<bool, RepositoryError>;
    fn find(&self, id: u64) -> Result<Option<Task>, RepositoryError>;
    fn find_all(&self) -> Result<Vec<Task>, RepositoryError>;
}
