use std::sync::{
    Arc,
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;

/// Execution Task
pub struct Task {
    action: Box<dyn FnOnce() + Send + 'static>,
}

impl Task {
    pub fn new<F>(f: F) -> Self
    where
        F: FnOnce() + Send + 'static,
    {
        Self {
            action: Box::new(f),
        }
    }

    pub fn execute(self) {
        (self.action)();
    }
}

/// Worker Scheduler Runtime
pub struct Scheduler {
    queue: Arc<Mutex<Vec<Task>>>,
    running: Arc<AtomicBool>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(Mutex::new(Vec::new())),
            running: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn submit<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let mut q = self.queue.lock().unwrap();
        q.push(Task::new(f));
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    pub fn run(&self) {
        let queue = self.queue.clone();
        let running = self.running.clone();

        thread::spawn(move || {
            while running.load(Ordering::Relaxed) {
                let task_opt = {
                    let mut q = queue.lock().unwrap();
                    q.pop()
                };

                if let Some(task) = task_opt {
                    task.execute();
                } else {
                    thread::sleep(Duration::from_millis(5));
                }
            }
        });
    }
}