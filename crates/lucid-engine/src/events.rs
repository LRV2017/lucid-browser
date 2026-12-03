//! Lucid's first event-target and event-dispatch primitives.
//!
//! This module is a standalone engine foundation. It is not yet wired to every
//! DOM node or exposed through Lucid Script's browser bindings.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_LISTENER_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventPhase {
    None,
    Capturing,
    AtTarget,
    Bubbling,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventDispatchError {
    AlreadyDispatching,
    ParentCycle,
}

impl fmt::Display for EventDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyDispatching => f.write_str("An event cannot be dispatched while it is already being dispatched"),
            Self::ParentCycle => f.write_str("An event target parent assignment would create a cycle"),
        }
    }
}

impl std::error::Error for EventDispatchError {}

pub struct Event {
    event_type: String,
    bubbles: bool,
    cancelable: bool,
    default_prevented: bool,
    propagation_stopped: bool,
    immediate_propagation_stopped: bool,
    dispatching: bool,
    phase: EventPhase,
    target: Option<EventTarget>,
    current_target: Option<EventTarget>,
}

impl Event {
    pub fn new(event_type: impl Into<String>, bubbles: bool, cancelable: bool) -> Self {
        Self {
            event_type: event_type.into(),
            bubbles,
            cancelable,
            default_prevented: false,
            propagation_stopped: false,
            immediate_propagation_stopped: false,
            dispatching: false,
            phase: EventPhase::None,
            target: None,
            current_target: None,
        }
    }

    pub fn event_type(&self) -> &str {
        &self.event_type
    }

    pub fn bubbles(&self) -> bool {
        self.bubbles
    }

    pub fn cancelable(&self) -> bool {
        self.cancelable
    }

    pub fn default_prevented(&self) -> bool {
        self.default_prevented
    }

    pub fn phase(&self) -> EventPhase {
        self.phase
    }

    pub fn target(&self) -> Option<EventTarget> {
        self.target.clone()
    }

    pub fn current_target(&self) -> Option<EventTarget> {
        self.current_target.clone()
    }

    pub fn stop_propagation(&mut self) {
        self.propagation_stopped = true;
    }

    pub fn stop_immediate_propagation(&mut self) {
        self.immediate_propagation_stopped = true;
        self.propagation_stopped = true;
    }

    pub fn prevent_default(&mut self) {
        if self.cancelable {
            self.default_prevented = true;
        }
    }
}

type ListenerCallback = Rc<dyn Fn(&mut Event)>;

#[derive(Clone)]
struct Listener {
    id: u64,
    capture: bool,
    once: bool,
    callback: ListenerCallback,
}

#[derive(Default)]
struct EventTargetInner {
    parent: Option<Weak<RefCell<EventTargetInner>>>,
    listeners: HashMap<String, Vec<Listener>>,
}

#[derive(Clone, Default)]
pub struct EventTarget {
    inner: Rc<RefCell<EventTargetInner>>,
}

impl fmt::Debug for EventTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let borrowed = self.inner.borrow();
        f.debug_struct("EventTarget")
            .field("listener_types", &borrowed.listeners.len())
            .field("listener_count", &borrowed.listeners.values().map(Vec::len).sum::<usize>())
            .finish()
    }
}

impl EventTarget {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_parent(&self, parent: Option<&EventTarget>) -> Result<(), EventDispatchError> {
        if let Some(parent) = parent {
            let mut current = Some(parent.clone());
            while let Some(candidate) = current {
                if self.is_same_target(&candidate) {
                    return Err(EventDispatchError::ParentCycle);
                }
                current = candidate.parent();
            }
            self.inner.borrow_mut().parent = Some(Rc::downgrade(&parent.inner));
        } else {
            self.inner.borrow_mut().parent = None;
        }
        Ok(())
    }

    pub fn parent(&self) -> Option<EventTarget> {
        self.inner
            .borrow()
            .parent
            .as_ref()
            .and_then(Weak::upgrade)
            .map(|inner| EventTarget { inner })
    }

    pub fn is_same_target(&self, other: &EventTarget) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }

    pub fn add_event_listener<F>(
        &self,
        event_type: impl Into<String>,
        capture: bool,
        once: bool,
        callback: F,
    ) -> u64
    where
        F: Fn(&mut Event) + 'static,
    {
        let id = NEXT_LISTENER_ID.fetch_add(1, Ordering::Relaxed);
        let listener = Listener {
            id,
            capture,
            once,
            callback: Rc::new(callback),
        };
        self.inner
            .borrow_mut()
            .listeners
            .entry(event_type.into())
            .or_default()
            .push(listener);
        id
    }

    pub fn remove_event_listener(&self, event_type: &str, listener_id: u64) -> bool {
        let mut borrowed = self.inner.borrow_mut();
        let (removed, is_empty) = {
            let Some(listeners) = borrowed.listeners.get_mut(event_type) else {
                return false;
            };
            let before = listeners.len();
            listeners.retain(|listener| listener.id != listener_id);
            (listeners.len() != before, listeners.is_empty())
        };
        if is_empty {
            borrowed.listeners.remove(event_type);
        }
        removed
    }

    pub fn dispatch_event(&self, event: &mut Event) -> Result<bool, EventDispatchError> {
        if event.dispatching {
            return Err(EventDispatchError::AlreadyDispatching);
        }

        event.dispatching = true;
        event.target = Some(self.clone());
        event.current_target = None;
        event.phase = EventPhase::None;
        event.propagation_stopped = false;
        event.immediate_propagation_stopped = false;

        let mut ancestors = Vec::new();
        let mut current = self.parent();
        while let Some(target) = current {
            current = target.parent();
            ancestors.push(target);
        }

        // Capturing travels from the outermost ancestor toward the target.
        for ancestor in ancestors.iter().rev() {
            event.phase = EventPhase::Capturing;
            ancestor.invoke_listeners(event, true);
            if event.propagation_stopped {
                break;
            }
        }

        // The target runs capture listeners before non-capture listeners. A
        // stopPropagation call at the target does not skip other target listeners.
        if !event.propagation_stopped {
            event.phase = EventPhase::AtTarget;
            self.invoke_listeners(event, true);
            if !event.immediate_propagation_stopped {
                self.invoke_listeners(event, false);
            }
        }

        // Bubbling travels from the parent outward only when requested and not stopped.
        if event.bubbles && !event.propagation_stopped {
            for ancestor in &ancestors {
                event.phase = EventPhase::Bubbling;
                ancestor.invoke_listeners(event, false);
                if event.propagation_stopped {
                    break;
                }
            }
        }

        event.current_target = None;
        event.phase = EventPhase::None;
        event.dispatching = false;
        Ok(!event.default_prevented)
    }

    fn invoke_listeners(&self, event: &mut Event, capture: bool) {
        let listeners = self
            .inner
            .borrow()
            .listeners
            .get(event.event_type())
            .cloned()
            .unwrap_or_default();

        event.current_target = Some(self.clone());
        for listener in listeners {
            if event.immediate_propagation_stopped {
                break;
            }
            if listener.capture != capture {
                continue;
            }

            if listener.once {
                self.remove_event_listener(event.event_type(), listener.id);
            }
            (listener.callback)(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn dispatches_capture_target_and_bubble_in_order() {
        let root = EventTarget::new();
        let parent = EventTarget::new();
        let target = EventTarget::new();
        parent.set_parent(Some(&root)).unwrap();
        target.set_parent(Some(&parent)).unwrap();

        let order = Rc::new(RefCell::new(Vec::new()));
        let captured = order.clone();
        root.add_event_listener("click", true, false, move |_| captured.borrow_mut().push("root-capture"));
        let captured = order.clone();
        parent.add_event_listener("click", true, false, move |_| captured.borrow_mut().push("parent-capture"));
        let captured = order.clone();
        target.add_event_listener("click", true, false, move |_| captured.borrow_mut().push("target-capture"));
        let captured = order.clone();
        target.add_event_listener("click", false, false, move |_| captured.borrow_mut().push("target"));
        let captured = order.clone();
        parent.add_event_listener("click", false, false, move |_| captured.borrow_mut().push("parent-bubble"));
        let captured = order.clone();
        root.add_event_listener("click", false, false, move |_| captured.borrow_mut().push("root-bubble"));

        let mut event = Event::new("click", true, true);
        assert!(target.dispatch_event(&mut event).unwrap());
        assert_eq!(
            *order.borrow(),
            vec![
                "root-capture",
                "parent-capture",
                "target-capture",
                "target",
                "parent-bubble",
                "root-bubble",
            ]
        );
        assert!(event.target().is_some_and(|actual| actual.is_same_target(&target)));
        assert!(event.current_target().is_none());
        assert_eq!(event.phase(), EventPhase::None);
    }

    #[test]
    fn stop_propagation_stops_ancestor_bubbling() {
        let parent = EventTarget::new();
        let target = EventTarget::new();
        target.set_parent(Some(&parent)).unwrap();
        let parent_calls = Rc::new(RefCell::new(0));
        let calls = parent_calls.clone();
        parent.add_event_listener("change", false, false, move |_| *calls.borrow_mut() += 1);
        target.add_event_listener("change", false, false, |event| event.stop_propagation());

        let mut event = Event::new("change", true, false);
        target.dispatch_event(&mut event).unwrap();
        assert_eq!(*parent_calls.borrow(), 0);
    }

    #[test]
    fn once_listeners_are_removed_after_the_first_dispatch() {
        let target = EventTarget::new();
        let calls = Rc::new(RefCell::new(0));
        let observed = calls.clone();
        target.add_event_listener("load", false, true, move |_| *observed.borrow_mut() += 1);

        let mut first = Event::new("load", false, false);
        let mut second = Event::new("load", false, false);
        target.dispatch_event(&mut first).unwrap();
        target.dispatch_event(&mut second).unwrap();
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn prevent_default_only_affects_cancelable_events() {
        let target = EventTarget::new();
        target.add_event_listener("submit", false, false, |event| event.prevent_default());

        let mut cancelable = Event::new("submit", true, true);
        assert!(!target.dispatch_event(&mut cancelable).unwrap());
        assert!(cancelable.default_prevented());

        let mut not_cancelable = Event::new("submit", true, false);
        assert!(target.dispatch_event(&mut not_cancelable).unwrap());
        assert!(!not_cancelable.default_prevented());
    }

    #[test]
    fn immediate_stop_skips_later_listeners_on_the_same_target() {
        let target = EventTarget::new();
        let calls = Rc::new(RefCell::new(0));
        target.add_event_listener("click", false, false, |event| event.stop_immediate_propagation());
        let observed = calls.clone();
        target.add_event_listener("click", false, false, move |_| *observed.borrow_mut() += 1);

        let mut event = Event::new("click", true, false);
        target.dispatch_event(&mut event).unwrap();
        assert_eq!(*calls.borrow(), 0);
    }

    #[test]
    fn parent_assignment_rejects_cycles() {
        let first = EventTarget::new();
        let second = EventTarget::new();
        second.set_parent(Some(&first)).unwrap();
        assert_eq!(first.set_parent(Some(&second)), Err(EventDispatchError::ParentCycle));
    }
}
