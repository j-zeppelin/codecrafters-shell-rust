use std::{collections::BTreeMap, process::Child};

use strum_macros::{Display, EnumString};

#[derive(EnumString, Display)]
pub enum JobStatus {
    Running,
    Done,
}

pub struct Job {
    pub handle: Child,
    pub status: JobStatus,
    pub cmd: String,
}

impl Job {
    pub fn new(handle: Child, cmd: String) -> Self {
        Self {
            handle,
            status: JobStatus::Running,
            cmd,
        }
    }
}

pub struct JobRunner {
    jobs: BTreeMap<u32, Job>,
    current_id: u32,
}

impl JobRunner {
    pub fn new() -> Self {
        Self {
            jobs: BTreeMap::new(),
            current_id: 0,
        }
    }

    pub fn get_job(&self, job_id: u32) -> Option<&Job> {
        self.jobs.get(&job_id)
    }

    pub fn get_jobs(&self) -> &BTreeMap<u32, Job> {
        &self.jobs
    }

    pub fn add_job(&mut self, job: Job) -> u32 {
        self.current_id += 1;
        self.jobs.insert(self.current_id, job);

        return self.current_id;
    }

    pub fn check_job(&mut self, job_id: u32) {
        self.clean_jobs();

        if let Some(job) = self.jobs.get_mut(&job_id) {
            if let Ok(Some(_)) = job.handle.try_wait() {
                job.status = JobStatus::Done;
            }
        };
    }

    fn clean_jobs(&mut self) {
        let keys: Vec<u32> = self
            .jobs
            .iter()
            .filter(|(_, j)| matches!(j.status, JobStatus::Done))
            .map(|(k, _)| *k)
            .collect();

        for key in keys {
            self.jobs.remove(&key);
        }
    }
}
