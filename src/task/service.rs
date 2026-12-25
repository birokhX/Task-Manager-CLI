use crate::{error::TaskError, task};
use thiserror::Error;

use crate::task::{
    model::Task,
    repository::{self, RepositoryError, TaskRepository},
};

#[derive(Debug, thiserror::Error)]
pub enum TaskServiceError {
    #[error(transparent)]
    Validate(#[from] TaskError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
pub struct TaskService<R> {
    repository: R,
}

impl<R: TaskRepository> TaskService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub fn create(
        &mut self,
        id: u64,
        title: String,
        description: Option<String>,
    ) -> Result<(), TaskServiceError> {
        let task = Task::new(id, title, description)?;
        self.repository.insert(task)?;
        Ok(())
    }
    pub fn update_title(&mut self, id: u64, title: String) -> Result<(), TaskServiceError> {
        let mut task = self
            .repository
            .find(id)?
            .ok_or_else(|| TaskServiceError::Repository(RepositoryError::NotFound(id)))?;
        task.edit_title(title)?;
        Ok(self.repository.update(task)?)
    }
    pub fn all(&self) -> Result<Vec<Task>, TaskServiceError> {
        Ok(self.repository.find_all()?)
    }
    pub fn get(&self, id: u64) -> Result<Option<Task>, TaskServiceError> {
        Ok(self.repository.find(id)?)
    }
    pub fn delete(&mut self, id: u64) -> Result<bool, TaskServiceError> {
        Ok(self.repository.delete(id)?)
    }
}
