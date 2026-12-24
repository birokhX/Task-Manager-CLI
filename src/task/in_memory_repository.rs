use std::collections::BTreeMap;

use crate::task::{model::Task, repository::RepositoryError, repository::TaskRepository};
pub struct InMemoryTaskRepository {
    tasks: BTreeMap<u64, Task>,
}
impl InMemoryTaskRepository {
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
        }
    }
}

impl TaskRepository for InMemoryTaskRepository {
    fn insert(&mut self, task: Task) -> Result<(), RepositoryError> {
        let id = task.id();
        if self.tasks.contains_key(&id) {
            return Err(RepositoryError::AlreadyExists(id));
        }
        self.tasks.insert(id, task);
        Ok(())
    }
    fn update(&mut self, task: Task) -> Result<(), RepositoryError> {
        let id = task.id();
        if !self.tasks.contains_key(&id) {
            return Err(RepositoryError::NotFound(id));
        }
        self.tasks.insert(id, task);
        Ok(())
    }
    fn delete(&mut self, id: u64) -> Result<bool, RepositoryError> {
        Ok(self.tasks.remove(&id).is_some())
    }
    fn find_all(&self) -> Result<Vec<Task>, RepositoryError> {
        Ok(self.tasks.values().cloned().collect())
    }
    fn find(&self, id: u64) -> Result<Option<Task>, RepositoryError> {
        if !self.tasks.contains_key(&id) {
            return Err(RepositoryError::NotFound(id));
        }
        Ok(self.tasks.get(&id).cloned())
    }
}
