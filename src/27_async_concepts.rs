//! Phase 5 阅读指引。
//!
//! 第一遍：
//! 优先看 `async_double`、`async_pipeline`、`await_custom_future`。
//! 先建立对 `Future` 和 `.await` 的直觉。
//!
//! 第二遍：
//! 再看 `ReadyAfterOnePoll`、`block_on` 和自定义 waker 相关代码，
//! 理解轮询机制在语法糖下面到底是怎样工作的。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

// 真正写网络服务或高并发工具时，最终会接触到 async/await。
// 这一章不引入任何第三方 runtime，而是先讲清几个核心概念：
// 1. `async fn` 本质上返回一个 Future。
// 2. Future 需要被 poll 才会推进。
// 3. `.await` 只是“把当前函数挂起，等另一个 Future 就绪后再继续”。
// 为了保持纯标准库，这里写一个极小的 `block_on` 帮助测试概念。

pub async fn async_double(value: i32) -> i32 {
    value * 2
}

pub async fn async_pipeline(value: i32) -> i32 {
    let doubled = async_double(value).await;
    doubled + 1
}

pub struct ReadyAfterOnePoll<T> {
    value: Option<T>,
    has_been_polled: bool,
}

impl<T> ReadyAfterOnePoll<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Some(value),
            has_been_polled: false,
        }
    }
}

impl<T: Unpin> Future for ReadyAfterOnePoll<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.has_been_polled {
            Poll::Ready(self.value.take().expect("value should exist"))
        } else {
            self.has_been_polled = true;
            Poll::Pending
        }
    }
}

pub async fn await_custom_future() -> &'static str {
    ReadyAfterOnePoll::new("done").await
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = noop_waker();
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => {}
        }
    }
}

fn noop_waker() -> Waker {
    // 这个 waker 不会真的唤醒线程，它只够支撑当前教学用的“同步轮询”。
    // 在真正的 runtime 里，waker 会把任务重新安排回执行器。
    unsafe { Waker::from_raw(noop_raw_waker()) }
}

fn noop_raw_waker() -> RawWaker {
    RawWaker::new(std::ptr::null(), &NOOP_WAKER_VTABLE)
}

unsafe fn clone_waker(_: *const ()) -> RawWaker {
    noop_raw_waker()
}

unsafe fn wake(_: *const ()) {}

unsafe fn wake_by_ref(_: *const ()) {}

unsafe fn drop_waker(_: *const ()) {}

static NOOP_WAKER_VTABLE: RawWakerVTable =
    RawWakerVTable::new(clone_waker, wake, wake_by_ref, drop_waker);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn async_function_returns_value_when_polled_to_completion() {
        assert_eq!(block_on(async_double(21)), 42);
    }

    #[test]
    fn async_pipeline_can_chain_multiple_steps() {
        assert_eq!(block_on(async_pipeline(10)), 21);
    }

    #[test]
    fn custom_future_can_be_pending_before_ready() {
        assert_eq!(block_on(await_custom_future()), "done");
    }

    #[test]
    fn self_study_exercise_think_about_await_points() {
        // 自学建议：
        // 再加一个 async 函数，在中间 await 两次，
        // 然后画出执行顺序，理解“挂起点”到底发生在哪里。
        let result = block_on(async {
            let left = async_double(2).await;
            let right = async_double(3).await;
            left + right
        });
        assert_eq!(result, 10);
    }
}
