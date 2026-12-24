use thiserror::Error;

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("Task title cannot be empty")]
    EmptyTitle,
    #[error("Task title cannot exceed 100 characters")]
    TitleTooLong,
    #[error("Description cannot be empty")]
    EmptyDescription,
    #[error("Task description cannot exceed 2000 characters")]
    DescriptionTooLong,
    #[error("Invalid task status transition")]
    InvalidStatusTransition,
}
