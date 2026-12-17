//! One pending scene per session. Neither thread waits for the other.
use std::sync::{Arc, Mutex, Weak};

type Slot<T> = Mutex<Option<Arc<T>>>;

pub(super) struct Writer<T>(Arc<Slot<T>>);

pub(super) struct Reader<T> {
    slot: Option<Weak<Slot<T>>>,
    last: Option<Arc<T>>,
}

pub(super) fn channel<T>(enabled: bool) -> (Option<Writer<T>>, Reader<T>) {
    let writer = enabled.then(|| Writer(Arc::new(Mutex::new(None))));
    let slot = writer.as_ref().map(|w| Arc::downgrade(&w.0));
    (writer, Reader { slot, last: None })
}

impl<T> Writer<T> {
    pub(super) fn connected(&self) -> bool {
        Arc::weak_count(&self.0) != 0
    }

    pub(super) fn publish(&self, frame: Arc<T>) {
        if let Ok(mut slot) = self.0.try_lock() {
            let replaced = slot.replace(frame);
            drop(slot);
            // Releasing scene data can be expensive. Always unlock first.
            drop(replaced);
        }
    }
}

impl<T> Reader<T> {
    pub(super) fn enabled(&self) -> bool {
        self.slot.is_some()
    }

    /// Call once per stereo pair so both eyes use the same scene.
    pub(super) fn latest(&mut self) -> Option<Arc<T>> {
        let Some(slot) = self.slot.as_ref()?.upgrade() else {
            self.last = None;
            return None;
        };
        let pending = slot.try_lock().ok().and_then(|mut slot| slot.take());
        if pending.is_some() {
            self.last = pending;
        }
        self.last.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_latest_pending_scene_survives_and_can_be_reused() {
        let (writer, mut reader) = channel(true);
        let writer = writer.unwrap();
        assert!(reader.enabled());
        assert_eq!(reader.latest(), None);
        let old = Arc::new(1);
        writer.publish(old.clone());
        writer.publish(Arc::new(2));
        assert_eq!(Arc::strong_count(&old), 1);
        let pair = reader.latest().unwrap();
        assert_eq!(*pair, 2);
        assert!(Arc::ptr_eq(&pair, &reader.latest().unwrap()));
        writer.publish(Arc::new(3));
        assert_eq!(*reader.latest().unwrap(), 3);
        assert_eq!(*pair, 2);
        drop(writer);
        assert_eq!(reader.latest(), None);
    }

    #[test]
    fn contention_skips_publication_and_reuses_previous_scene() {
        let (writer, mut reader) = channel(true);
        let writer = writer.unwrap();
        writer.publish(Arc::new(1));
        assert_eq!(reader.latest().as_deref(), Some(&1));
        writer.publish(Arc::new(2));
        let guard = writer.0.lock().unwrap();
        writer.publish(Arc::new(3));
        assert_eq!(reader.latest().as_deref(), Some(&1));
        drop(guard);
        assert_eq!(reader.latest().as_deref(), Some(&2));
    }

    #[test]
    fn disabled_or_closed_reader_stops_demand() {
        let (writer, mut reader) = channel::<u8>(false);
        assert!(!reader.enabled());
        assert!(writer.is_none());
        assert!(reader.latest().is_none());
        let (writer, reader) = channel::<u8>(true);
        let writer = writer.unwrap();
        assert!(writer.connected());
        drop(reader);
        assert!(!writer.connected());
    }
}
