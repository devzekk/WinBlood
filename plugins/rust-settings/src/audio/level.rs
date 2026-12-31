//! Volumes a slider asks for. Windows takes milliseconds to find the device and set it, so a thread does it and a drag only
//! leaves the newest level of each slider: the window never waits for the sound.

use super::{Src, set_volume, volume};
use std::sync::Mutex;

struct Queue {
    running: bool,
    next: Vec<(Src, f32)>,
    now: Option<(Src, f32)>, // being set
}

impl Queue {
    const fn new() -> Self { Self { running: false, next: Vec::new(), now: None } }

    /// Leaves `v` for `src` in place of an older level. True: a thread has to be started.
    fn put(&mut self, src: Src, v: f32) -> bool {
        match self.next.iter_mut().find(|n| n.0 == src) {
            Some(n) => n.1 = v,
            None => self.next.push((src, v)),
        }
        !std::mem::replace(&mut self.running, true)
    }

    fn take(&mut self) -> Option<(Src, f32)> {
        self.now = (!self.next.is_empty()).then(|| self.next.remove(0));
        self.running = self.now.is_some();
        self.now
    }

    fn asked(&self, src: Src) -> Option<f32> {
        self.next.iter().chain(&self.now).find(|n| n.0 == src).map(|n| n.1)
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new());

/// Sets the volume of `src` soon, without waiting for it.
pub fn ask(src: Src, v: f32) {
    let start = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).put(src, v);
    if start {
        std::thread::spawn(|| {
            crate::com::hold_mta();
            loop {
                let job = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).take();
                let Some((src, v)) = job else { return };
                set_volume(src, v);
            }
        });
    }
}

/// The level of `src`: the one asked for while it is not set yet, else what Windows has.
pub fn current(src: Src) -> Option<f32> {
    let asked = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).asked(src);
    asked.or_else(|| volume(src))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_level_of_each_slider_waits() {
        let mut q = Queue::new();
        assert!(q.put(Src::Out, 0.1));
        assert!(!q.put(Src::Out, 0.2));
        assert!(!q.put(Src::Mic, 0.5));
        assert_eq!((q.asked(Src::Out), q.asked(Src::App(7))), (Some(0.2), None));
        assert_eq!(q.take(), Some((Src::Out, 0.2)));
        assert_eq!(q.asked(Src::Out), Some(0.2)); // being set: Windows may still answer with the old one
        assert!(!q.put(Src::Out, 0.3));
        assert_eq!(q.asked(Src::Out), Some(0.3));
        assert_eq!(q.take(), Some((Src::Mic, 0.5)));
        assert_eq!(q.take(), Some((Src::Out, 0.3)));
        assert_eq!(q.take(), None);
        assert_eq!(q.asked(Src::Out), None);
        assert!(q.put(Src::Out, 0.4)); // the thread ended: the next level starts one
    }
}
