use crate::{
    crypto_demo::{self, Sealed},
    recovery::Backup,
    virtual_fs::{self, Sample},
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Attack,
    Ransom,
    Recover,
    Restored,
    Error,
}

#[derive(Clone, Copy, Debug)]
pub enum Method {
    Key,
    Backup,
}

enum Content {
    Plain(Vec<u8>),
    Locked(Sealed),
    Restored(Vec<u8>),
}

pub struct Simulation {
    samples: Vec<Sample>,
    contents: Vec<Content>,
    backup: Backup,
    key: [u8; 32],
    phase: Phase,
    paused: bool,
    cursor: usize,
    budget: f64,
    countdown: Duration,
    method: Method,
}

impl Default for Simulation {
    fn default() -> Self {
        let samples = virtual_fs::samples();
        let contents = samples
            .iter()
            .map(|sample| Content::Plain(sample.bytes().to_vec()))
            .collect();
        let backup = Backup::new(&samples);
        Self {
            samples,
            contents,
            backup,
            key: crypto_demo::key(),
            phase: Phase::Ready,
            paused: false,
            cursor: 0,
            budget: 0.,
            countdown: Duration::from_secs(86400),
            method: Method::Key,
        }
    }
}

impl Simulation {
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
    pub fn method(&self) -> Method {
        self.method
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn seconds_remaining(&self) -> u64 {
        self.countdown.as_secs_f64().ceil() as u64
    }
    pub fn affected_bytes(&self) -> usize {
        self.samples
            .iter()
            .enumerate()
            .filter(|(i, _)| self.locked(*i))
            .map(|(_, sample)| sample.bytes().len())
            .sum()
    }
    pub fn locked(&self, index: usize) -> bool {
        matches!(self.contents[index], Content::Locked(_))
    }
    pub fn restored(&self, index: usize) -> bool {
        matches!(self.contents[index], Content::Restored(_))
    }
    pub fn preview(&self, index: usize) -> Option<&str> {
        match &self.contents[index] {
            Content::Plain(bytes) | Content::Restored(bytes) => std::str::from_utf8(bytes).ok(),
            Content::Locked(_) => None,
        }
    }
    pub fn technical(&self, index: usize) -> Option<&Sealed> {
        match &self.contents[index] {
            Content::Locked(sealed) => Some(sealed),
            _ => None,
        }
    }
    pub fn start(&mut self) {
        if self.phase == Phase::Ready {
            self.phase = Phase::Attack;
        }
    }
    pub fn recover(&mut self, method: Method) {
        if self.phase == Phase::Ransom {
            self.phase = Phase::Recover;
            self.method = method;
            self.cursor = 0;
            self.budget = 0.;
            self.paused = false;
        }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn progress(&self) -> f32 {
        let interval = if self.phase == Phase::Recover {
            4.
        } else {
            10.
        } / self.samples.len() as f64;
        ((self.cursor as f64 + (self.budget / interval).min(1.)) / self.samples.len() as f64)
            .min(1.) as f32
    }
    pub fn tick(&mut self, delta: Duration, speed: f64) {
        if self.phase == Phase::Ransom {
            self.countdown = self.countdown.saturating_sub(delta);
            return;
        }
        if self.paused || !matches!(self.phase, Phase::Attack | Phase::Recover) {
            return;
        }
        self.budget += delta.as_secs_f64() * speed.clamp(0.25, 4.);
        let interval =
            if self.phase == Phase::Attack { 10. } else { 4. } / self.samples.len() as f64;
        while self.budget + 1e-9 >= interval && self.cursor < self.samples.len() {
            self.budget = (self.budget - interval).max(0.);
            let i = self.cursor;
            let sample = &self.samples[i];
            let content = if self.phase == Phase::Attack {
                crypto_demo::seal(&self.key, sample, i)
                    .map(Content::Locked)
                    .ok()
            } else {
                let bytes = match (&self.contents[i], self.method) {
                    (Content::Locked(sealed), Method::Key) => {
                        crypto_demo::open(&self.key, sealed).ok()
                    }
                    (_, Method::Backup) => Some(self.backup.restore(i)),
                    _ => None,
                };
                bytes
                    .filter(|bytes| bytes == sample.bytes())
                    .map(Content::Restored)
            };
            let Some(content) = content else {
                self.phase = Phase::Error;
                return;
            };
            self.contents[i] = content;
            self.cursor += 1;
        }
        if self.cursor == self.samples.len() {
            self.phase = if self.phase == Phase::Attack {
                Phase::Ransom
            } else {
                Phase::Restored
            };
        }
    }
}
