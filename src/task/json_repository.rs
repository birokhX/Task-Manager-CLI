use std::{fs, path::PathBuf, task};

use crate::task::{
    model::Task,
    repository::{RepositoryError, TaskRepository},
};

pub struct JsonTaskRepository {
    path: PathBuf,
}
// impl TaskRepository for JsonTaskRepository {
//     fn insert(&mut self, task: Task) -> Result<(), RepositoryError> {
//         let tasks = self.read_tasks()?;
//         let id = task.id();

//         Ok(())
//     }
// }
impl JsonTaskRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
    pub fn read_tasks(&self) -> Result<Vec<Task>, RepositoryError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        if content.is_empty() {
            return Ok(Vec::new());
        }
        let tasks = serde_json::from_str(&content)?;
        Ok(tasks)
    }
    pub fn write_tasks(&self, tasks: &[Task]) -> Result<(), RepositoryError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let contents = serde_json::to_string_pretty(tasks)?;
        fs::write(&self.path, contents)?;
        Ok(())
    }
}

impl TaskRepository for JsonTaskRepository {
    fn insert(&mut self, task: Task) -> Result<(), RepositoryError> {
        let mut tasks = self.read_tasks()?;
        let id = task.id();
        if tasks.iter().any(|existing| existing.id() == id) {
            return Err(RepositoryError::AlreadyExists(id));
        }
        tasks.push(task);
        self.write_tasks(&tasks)?;
        Ok(())
    }
    fn update(&mut self, task: Task) -> Result<(), RepositoryError> {
        let id = task.id();

        let mut tasks = self.read_tasks()?;
        let existing = tasks
            .iter_mut()
            .find(|task| task.id() == id)
            .ok_or(RepositoryError::NotFound(id))?;
        *existing = task;
        self.write_tasks(&tasks)?;
        Ok(())
    }
    fn find(&self, id: u64) -> Result<Option<Task>, RepositoryError> {
        let tasks = self.read_tasks()?;
        Ok(tasks.into_iter().find(|task| task.id() == id))
    }
    fn find_all(&self) -> Result<Vec<Task>, RepositoryError> {
        self.read_tasks()
    }
    fn delete(&mut self, id: u64) -> Result<bool, RepositoryError> {
        let mut tasks = self.read_tasks()?;
        let original_len = tasks.len();
        tasks.retain(|task| task.id() == id);

        if original_len == tasks.len() {
            return Ok(false);
        }

        self.write_tasks(&tasks)?;
        Ok(true)
    }
}
