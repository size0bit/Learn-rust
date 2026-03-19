//! Phase 6 阅读指引。
//!
//! 第一遍：
//! 先看 `Repository`、`InMemoryRepository` 和 `replace_name`。
//! 重点是理解“业务逻辑”和“存储实现”之间的边界。
//!
//! 第二遍：
//! 再看错误类型，并思考：
//! 如果这里不再是内存实现，而是文件或数据库实现，
//! 哪些接口可以保持不变，哪些细节应该留在内部。

use std::collections::HashMap;

// 当小项目开始真的需要“保存数据”时，就会出现持久化层。
// 在真实工程里，这一层可能连接文件、数据库、网络服务。
// 这里先不接真实存储，而是用 Repository 风格接口把边界讲清楚：
// 1. 业务层不直接依赖具体存储实现。
// 2. 存储层负责增删改查。
// 3. 测试时可以先用内存实现快速验证业务流程。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PersistenceError {
    RecordNotFound(u32),
}

pub trait Repository {
    fn save(&mut self, record: Record) -> Result<(), PersistenceError>;
    fn find(&self, id: u32) -> Result<Option<Record>, PersistenceError>;
    fn delete(&mut self, id: u32) -> Result<bool, PersistenceError>;
    fn list(&self) -> Result<Vec<Record>, PersistenceError>;
}

#[derive(Debug, Default)]
pub struct InMemoryRepository {
    records: HashMap<u32, Record>,
}

impl InMemoryRepository {
    pub fn new() -> Self {
        Self {
            records: HashMap::new(),
        }
    }
}

impl Repository for InMemoryRepository {
    fn save(&mut self, record: Record) -> Result<(), PersistenceError> {
        self.records.insert(record.id, record);
        Ok(())
    }

    fn find(&self, id: u32) -> Result<Option<Record>, PersistenceError> {
        Ok(self.records.get(&id).cloned())
    }

    fn delete(&mut self, id: u32) -> Result<bool, PersistenceError> {
        Ok(self.records.remove(&id).is_some())
    }

    fn list(&self) -> Result<Vec<Record>, PersistenceError> {
        let mut records: Vec<Record> = self.records.values().cloned().collect();
        // 这里排序是为了保证输出稳定，避免测试因为 HashMap 遍历顺序而抖动。
        records.sort_by_key(|record| record.id);
        Ok(records)
    }
}

pub fn replace_name(
    repo: &mut impl Repository,
    id: u32,
    new_name: &str,
) -> Result<(), PersistenceError> {
    // 业务函数不需要知道底层是 HashMap、文件还是数据库。
    // 它只关心“根据 id 找到记录，再改名并保存回去”。
    let mut record = repo.find(id)?.ok_or(PersistenceError::RecordNotFound(id))?;
    record.name = new_name.to_string();
    repo.save(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_can_save_and_find_records() {
        let mut repo = InMemoryRepository::new();
        repo.save(Record {
            id: 1,
            name: "alice".to_string(),
        })
        .unwrap();

        assert_eq!(
            repo.find(1).unwrap(),
            Some(Record {
                id: 1,
                name: "alice".to_string()
            })
        );
    }

    #[test]
    fn repository_can_delete_records() {
        let mut repo = InMemoryRepository::new();
        repo.save(Record {
            id: 1,
            name: "alice".to_string(),
        })
        .unwrap();

        assert!(repo.delete(1).unwrap());
        assert_eq!(repo.find(1).unwrap(), None);
    }

    #[test]
    fn repository_lists_records_in_stable_order() {
        let mut repo = InMemoryRepository::new();
        repo.save(Record {
            id: 2,
            name: "bob".to_string(),
        })
        .unwrap();
        repo.save(Record {
            id: 1,
            name: "alice".to_string(),
        })
        .unwrap();

        assert_eq!(
            repo.list().unwrap(),
            vec![
                Record {
                    id: 1,
                    name: "alice".to_string()
                },
                Record {
                    id: 2,
                    name: "bob".to_string()
                }
            ]
        );
    }

    #[test]
    fn business_logic_can_work_through_repository_trait() {
        let mut repo = InMemoryRepository::new();
        repo.save(Record {
            id: 1,
            name: "old".to_string(),
        })
        .unwrap();

        replace_name(&mut repo, 1, "new").unwrap();
        assert_eq!(repo.find(1).unwrap().unwrap().name, "new");
    }
}
