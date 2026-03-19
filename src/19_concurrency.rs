use std::sync::{Arc, Mutex};
use std::thread;

// 并发是 Rust 很适合工程场景的重要原因之一。
// Rust 的目标不是让并发“看起来简单”，而是尽量让错误更早暴露出来。
//
// 这一章先覆盖三个最常见的基础场景：
// 1. 创建线程并等待结果。
// 2. 用 channel 在线程之间传递所有权。
// 3. 用 `Arc<Mutex<T>>` 保护共享可变状态。

pub fn run_in_thread(value: i32) -> i32 {
    // `move` 会把 `value` 转移到新线程的闭包里，
    // 这样新线程就不会借用当前栈帧上的局部变量。
    let handle = thread::spawn(move || value * 2);
    handle.join().expect("thread should finish successfully")
}

pub fn channel_example() -> Vec<String> {
    let (sender, receiver) = std::sync::mpsc::channel();

    let handle = thread::spawn(move || {
        let messages = ["hello", "from", "thread"];
        for message in messages {
            sender
                .send(message.to_string())
                .expect("receiver should still be alive");
        }
    });

    // `receiver.iter()` 会不断接收消息，直到发送端全部被丢弃。
    // 这里用 `take(3)` 是因为我们明确知道只会发送 3 条消息。
    let received: Vec<String> = receiver.iter().take(3).collect();
    handle.join().expect("sender thread should finish");
    received
}

pub fn shared_counter(worker_count: usize, increments_per_worker: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::new();

    for _ in 0..worker_count {
        // `Arc` 负责跨线程共享所有权，`clone()` 只会增加引用计数。
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            for _ in 0..increments_per_worker {
                // `lock()` 会返回一个守卫对象。
                // 守卫离开作用域时会自动释放锁，这和 Rust 的析构模型一致。
                let mut number = counter.lock().expect("mutex should not be poisoned");
                *number += 1;
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("worker thread should finish");
    }

    *counter.lock().expect("mutex should not be poisoned")
}

pub fn map_in_parallel(values: Vec<i32>) -> Vec<i32> {
    let handles: Vec<_> = values
        .into_iter()
        .map(|value| thread::spawn(move || value * value))
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("worker should finish"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawned_thread_can_return_a_result() {
        assert_eq!(run_in_thread(21), 42);
    }

    #[test]
    fn channel_can_transfer_ownership_between_threads() {
        assert_eq!(
            channel_example(),
            vec![
                "hello".to_string(),
                "from".to_string(),
                "thread".to_string()
            ]
        );
    }

    #[test]
    fn arc_mutex_can_protect_shared_state() {
        assert_eq!(shared_counter(4, 5), 20);
    }

    #[test]
    fn parallel_map_can_collect_worker_results() {
        assert_eq!(map_in_parallel(vec![1, 2, 3, 4]), vec![1, 4, 9, 16]);
    }

    #[test]
    fn self_study_exercise_trace_ownership_across_threads() {
        // 自学建议：
        // 去掉 `move` 看看编译器会报什么错，
        // 你会更直观地理解“线程不能安全借用当前函数的局部变量”。
        let result = run_in_thread(5);
        assert_eq!(result, 10);
    }
}
