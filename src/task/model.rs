use crate::error::TaskError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
}

impl Task {
    pub fn new(id: u64, title: String, description: Option<String>) -> Result<Self, TaskError> {
        validate_title(&title)?;
        if let Some(desc) = description.as_ref() {
            validate_description(desc)?;
        }
        Ok(Self {
            id,
            title,
            description,
            status: TaskStatus::Pending,
        })
    }
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    pub fn status(&self) -> &TaskStatus {
        &self.status
    }
    pub fn edit_title(&mut self, title: String) -> Result<(), TaskError> {
        let title = validate_title(&title)?;
        self.title = title.to_owned();
        Ok(())
    }
    pub fn edit_description(&mut self, description: String) -> Result<(), TaskError> {
        let description = validate_description(&description)?;
        self.description = Some(description.to_owned());
        Ok(())
    }
    pub fn start(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Pending {
            return Err(TaskError::InvalidStatusTransition);
        }
        self.status = TaskStatus::InProgress;
        Ok(())
    }
    pub fn complete(&mut self) -> Result<(), TaskError> {
        if self.status == TaskStatus::Completed {
            return Err(TaskError::InvalidStatusTransition);
        }
        self.status = TaskStatus::Completed;
        Ok(())
    }
}
fn validate_title(title: &str) -> Result<&str, TaskError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TaskError::EmptyTitle);
    }
    if title.chars().count() > 100 {
        return Err(TaskError::TitleTooLong);
    }
    Ok(title)
}
fn validate_description(description: &str) -> Result<&str, TaskError> {
    let desc = description.trim();
    if desc.is_empty() {
        return Err(TaskError::EmptyDescription);
    }
    if desc.chars().count() > 2000 {
        return Err(TaskError::DescriptionTooLong);
    }
    Ok(desc)
}
