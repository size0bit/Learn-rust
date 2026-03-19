//! Phase 5 阅读指引。
//!
//! 第一遍：
//! 优先看 `TaskState` 和三个状态转换方法。
//! 重点是理解 Rust 怎样把“合法状态变化”直接编码进程序。
//!
//! 第二遍：
//! 再看 `StateMachineError` 和 `process_actions`，
//! 理解非法输入怎样被纳入同一套状态模型。

// 状态机在项目代码里非常常见。
// 它特别适合描述“对象在不同阶段只能做特定动作”的问题，
// 例如工单流转、审批流程、任务状态、连接状态等。
// 这一章先用一个很小的例子把主线讲清楚。

#[derive(Debug, PartialEq, Eq)]
pub enum TaskState {
    Draft,
    InReview,
    Published,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StateMachineError {
    InvalidTransition(&'static str),
    UnknownAction(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub state: TaskState,
}

impl Task {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            state: TaskState::Draft,
        }
    }

    pub fn submit_for_review(&mut self) -> Result<(), StateMachineError> {
        match self.state {
            TaskState::Draft => {
                self.state = TaskState::InReview;
                Ok(())
            }
            _ => Err(StateMachineError::InvalidTransition(
                "only draft tasks can be submitted for review",
            )),
        }
    }

    pub fn approve(&mut self) -> Result<(), StateMachineError> {
        match self.state {
            TaskState::InReview => {
                self.state = TaskState::Published;
                Ok(())
            }
            _ => Err(StateMachineError::InvalidTransition(
                "only tasks in review can be approved",
            )),
        }
    }

    pub fn reject(&mut self) -> Result<(), StateMachineError> {
        match self.state {
            TaskState::InReview => {
                self.state = TaskState::Draft;
                Ok(())
            }
            _ => Err(StateMachineError::InvalidTransition(
                "only tasks in review can be rejected",
            )),
        }
    }

    pub fn can_edit(&self) -> bool {
        matches!(self.state, TaskState::Draft)
    }
}

pub fn process_actions(title: &str, actions: &[&str]) -> Result<TaskState, StateMachineError> {
    let mut task = Task::new(title);

    for action in actions {
        match *action {
            "submit" => task.submit_for_review()?,
            "approve" => task.approve()?,
            "reject" => task.reject()?,
            other => return Err(StateMachineError::UnknownAction(other.to_string())),
        }
    }

    Ok(task.state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_task_starts_as_draft() {
        let task = Task::new("learn rust");
        assert_eq!(task.state, TaskState::Draft);
        assert!(task.can_edit());
    }

    #[test]
    fn valid_transitions_update_state() {
        let mut task = Task::new("ship feature");
        task.submit_for_review().unwrap();
        assert_eq!(task.state, TaskState::InReview);
        task.approve().unwrap();
        assert_eq!(task.state, TaskState::Published);
    }

    #[test]
    fn reject_returns_task_to_draft() {
        let mut task = Task::new("write docs");
        task.submit_for_review().unwrap();
        task.reject().unwrap();
        assert_eq!(task.state, TaskState::Draft);
    }

    #[test]
    fn invalid_transitions_are_rejected() {
        let mut task = Task::new("write tests");
        assert_eq!(
            task.approve().unwrap_err(),
            StateMachineError::InvalidTransition("only tasks in review can be approved")
        );
    }

    #[test]
    fn state_machine_can_process_action_sequences() {
        assert_eq!(
            process_actions("article", &["submit", "approve"]).unwrap(),
            TaskState::Published
        );
        assert_eq!(
            process_actions("article", &["submit", "reject"]).unwrap(),
            TaskState::Draft
        );
    }
}
