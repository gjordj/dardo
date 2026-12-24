//! What other programs asked for lately. One can be waited for more than once.

use std::cell::RefCell;
use std::collections::VecDeque;

use freefall_data::Entry;
use tokio::sync::watch;

use super::asker::Heard;

/// Nobody asks about more of them.
const KEPT: usize = 20;

#[derive(Default)]
pub struct Jobs(RefCell<VecDeque<Job>>);

#[derive(Clone)]
pub struct Job {
    /// Of its task.
    pub number: u64,
    pub heard: watch::Receiver<Heard>,
}

impl Jobs {
    pub fn add(&self, job: &Job) {
        let mut jobs = self.0.borrow_mut();
        jobs.push_back(job.clone());
        if jobs.len() > KEPT {
            jobs.pop_front();
        }
    }

    pub fn find(&self, number: u64) -> Result<Job, String> {
        let jobs = self.0.borrow();
        let job = jobs.iter().find(|job| job.number == number).cloned();
        job.ok_or_else(|| format!("there is no job {number}"))
    }
}

impl Job {
    /// How it ended, once it has. `news`: hears how it goes until then.
    pub async fn ended(&mut self, news: &dyn Fn(&str)) -> Entry {
        loop {
            {
                let heard = self.heard.borrow_and_update();
                if let Some(order) = &heard.over {
                    return order.clone();
                }
                if !heard.last.is_empty() {
                    news(&heard.last);
                }
            }
            self.heard.changed().await.expect("whoever goes says that it is over");
        }
    }
}
