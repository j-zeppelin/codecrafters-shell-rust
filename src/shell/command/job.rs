use std::{collections::BTreeMap, process::Child};

use strum_macros::{Display, EnumString};

#[derive(EnumString, Display)]
pub enum JobStatus {
    Running,
    Done,
}

pub struct Job {
    handle: Child,
    status: JobStatus,
    cmd: String,
    marker: char,
    reported_done: bool,
}

impl Job {
    pub fn new(handle: Child, cmd: String) -> Self {
        Self {
            handle,
            status: JobStatus::Running,
            cmd,
            marker: ' ',
            reported_done: false,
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

    pub fn add_job(&mut self, job: Job) -> u32 {
        self.refresh_jobs();

        self.current_id = *self.jobs.keys().max().unwrap_or(&0) + 1;
        self.jobs.insert(self.current_id, job);
        return self.current_id;
    }

    pub fn get_all_jobs(&mut self) -> Vec<u32> {
        self.refresh_jobs();

        self.jobs
            .iter_mut()
            .map(|(id, job)| {
                if matches!(job.status, JobStatus::Done) {
                    job.reported_done = true;
                }
                *id
            })
            .collect()
    }

    pub fn get_finished_jobs(&mut self) -> Vec<u32> {
        self.refresh_jobs();

        self.jobs
            .iter_mut()
            .filter(|(_, job)| matches!(job.status, JobStatus::Done))
            .map(|(id, job)| {
                job.reported_done = true;
                *id
            })
            .collect()
    }

    fn refresh_jobs(&mut self) {
        let to_remove: Vec<u32> = self
            .jobs
            .iter()
            .filter(|(_, j)| j.reported_done)
            .map(|(k, _)| *k)
            .collect();

        for key in to_remove {
            self.jobs.remove(&key);
        }

        let len = self.jobs.len();
        for (idx, job) in self.jobs.values_mut().enumerate() {
            if let Ok(Some(_)) = job.handle.try_wait() {
                job.status = JobStatus::Done;
            }

            let marker = match len - 1 - idx {
                0 => '+',
                1 => '-',
                _ => ' ',
            };

            job.marker = marker;
        }
    }

    pub fn job_to_string(&self, job_id: u32) -> String {
        let Some(job) = self.jobs.get(&job_id) else {
            return String::new();
        };

        let background_indicator = if matches!(job.status, JobStatus::Running) {
            "&"
        } else {
            ""
        };

        format!(
            "[{job_id}]{}  {} {:>24} {background_indicator}",
            job.marker, job.status, job.cmd
        )
    }
}
