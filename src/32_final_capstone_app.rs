//! 这是一个小型分层应用示例，包含领域模型、Repository 抽象和 Service 层。
//!
//! 第一遍：
//! 优先看 `User`、`UserRepository` 和 `UserService::register`。
//! 先看清分层设计里最重要的依赖方向。
//!
//! 第二遍：
//! 再看 `MemoryUserRepository`、`rename` 和 `list_report`。
//! 理解具体存储实现和用户可见输出为什么都应该待在 service 边界之后。
//!
//! ```rust
//! use learn_rust::final_capstone_app::{MemoryUserRepository, UserService};
//!
//! let repo = MemoryUserRepository::new();
//! let mut service = UserService::new(repo);
//! service.register(1, "alice").unwrap();
//! assert_eq!(service.list_report().unwrap(), "1: alice");
//! ```

use std::collections::HashMap;

// 这一章把“更接近工程”的几个关键层面拼在一起：
// 1. 领域模型
// 2. Repository 抽象
// 3. Service 层业务逻辑
// 4. 自定义错误
// 5. 稳定输出
//
// 它仍然是简化版，但已经很接近一个小型业务程序的组织方式。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UserError {
    EmptyName,
    DuplicateId(u32),
    NotFound(u32),
}

pub trait UserRepository {
    fn save(&mut self, user: User) -> Result<(), UserError>;
    fn find(&self, id: u32) -> Result<Option<User>, UserError>;
    fn list(&self) -> Result<Vec<User>, UserError>;
}

#[derive(Default)]
pub struct MemoryUserRepository {
    users: HashMap<u32, User>,
}

impl MemoryUserRepository {
    /// 创建一个空的内存仓库实现。
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }
}

impl UserRepository for MemoryUserRepository {
    fn save(&mut self, user: User) -> Result<(), UserError> {
        self.users.insert(user.id, user);
        Ok(())
    }

    fn find(&self, id: u32) -> Result<Option<User>, UserError> {
        Ok(self.users.get(&id).cloned())
    }

    fn list(&self) -> Result<Vec<User>, UserError> {
        let mut users: Vec<User> = self.users.values().cloned().collect();
        // 这里排序是为了让报表输出稳定，避免测试依赖 HashMap 的遍历顺序。
        users.sort_by_key(|user| user.id);
        Ok(users)
    }
}

pub struct UserService<R> {
    repo: R,
}

impl<R: UserRepository> UserService<R> {
    /// 用一个仓库实现构造 service。
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// 当 id 未被占用且名字非空时，注册一个新用户。
    pub fn register(&mut self, id: u32, name: &str) -> Result<(), UserError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(UserError::EmptyName);
        }

        if self.repo.find(id)?.is_some() {
            return Err(UserError::DuplicateId(id));
        }

        self.repo.save(User {
            id,
            name: trimmed.to_string(),
        })
    }

    /// 修改一个已存在用户的名字。
    pub fn rename(&mut self, id: u32, name: &str) -> Result<(), UserError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(UserError::EmptyName);
        }

        let mut user = self.repo.find(id)?.ok_or(UserError::NotFound(id))?;
        user.name = trimmed.to_string();
        self.repo.save(user)
    }

    /// 生成稳定顺序的用户报表文本。
    pub fn list_report(&self) -> Result<String, UserError> {
        let users = self.repo.list()?;
        if users.is_empty() {
            return Ok("no users".to_string());
        }

        Ok(users
            .iter()
            .map(|user| format!("{}: {}", user.id, user.name))
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_can_register_users() {
        let repo = MemoryUserRepository::new();
        let mut service = UserService::new(repo);

        service.register(1, "alice").unwrap();
        assert_eq!(service.list_report().unwrap(), "1: alice");
    }

    #[test]
    fn service_rejects_empty_names_and_duplicate_ids() {
        let repo = MemoryUserRepository::new();
        let mut service = UserService::new(repo);

        assert_eq!(service.register(1, " ").unwrap_err(), UserError::EmptyName);
        service.register(1, "alice").unwrap();
        assert_eq!(
            service.register(1, "bob").unwrap_err(),
            UserError::DuplicateId(1)
        );
    }

    #[test]
    fn service_can_rename_existing_users() {
        let repo = MemoryUserRepository::new();
        let mut service = UserService::new(repo);

        service.register(1, "alice").unwrap();
        service.rename(1, "alice smith").unwrap();
        assert_eq!(service.list_report().unwrap(), "1: alice smith");
    }

    #[test]
    fn service_reports_missing_users() {
        let repo = MemoryUserRepository::new();
        let mut service = UserService::new(repo);

        assert_eq!(
            service.rename(99, "nobody").unwrap_err(),
            UserError::NotFound(99)
        );
    }

    #[test]
    fn service_formats_stable_reports() {
        let repo = MemoryUserRepository::new();
        let mut service = UserService::new(repo);

        service.register(2, "bob").unwrap();
        service.register(1, "alice").unwrap();
        assert_eq!(service.list_report().unwrap(), "1: alice\n2: bob");
    }
}
