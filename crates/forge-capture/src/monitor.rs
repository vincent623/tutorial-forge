//! Input monitoring for automatic capture triggering
//!
//! Note: On macOS, automatic input monitoring is disabled due to threading
//! issues with CGEventTap and keyboard input source APIs. Users should use
//! the global shortcut (⌘⇧S) instead.

use forge_core::ActionType;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tracing::{info, warn};

/// Event sent when user performs an action that should trigger capture
#[derive(Debug, Clone)]
pub struct CaptureEvent {
    pub action_type: ActionType,
    pub position: Option<(i32, i32)>,
    pub key: Option<String>,
}

/// Input monitor that watches for mouse clicks
pub struct InputMonitor {
    sender: Sender<CaptureEvent>,
    receiver: Option<Receiver<CaptureEvent>>,
    running: Arc<AtomicBool>,
}

impl InputMonitor {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            sender,
            receiver: Some(receiver),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Take the receiver (can only be called once)
    pub fn take_receiver(&mut self) -> Option<Receiver<CaptureEvent>> {
        self.receiver.take()
    }

    /// Start monitoring input events in a background thread
    pub fn start(&mut self) {
        if self.running.load(Ordering::SeqCst) {
            return;
        }
        self.running.store(true, Ordering::SeqCst);

        #[cfg(target_os = "macos")]
        {
            // On macOS, CGEventTap has threading issues with keyboard input source APIs
            // (TSMGetInputSourceProperty requires main thread). The rdev library triggers
            // this even when only listening to mouse events.
            //
            // Instead of auto-capture, users should use the global shortcut (⌘⇧S).
            warn!("Auto-capture is disabled on macOS due to system API limitations. Please use the global shortcut (⌘⇧S) instead.");
        }

        #[cfg(not(target_os = "macos"))]
        {
            use rdev::{listen, Event, EventType};
            use tracing::{debug, error};

            let sender = self.sender.clone();
            let running = self.running.clone();

            std::thread::spawn(move || {
                info!("Input monitor started");

                let callback = move |event: Event| {
                    if !running.load(Ordering::SeqCst) {
                        return;
                    }

                    let capture_event = match event.event_type {
                        EventType::ButtonPress(button) => {
                            let action_type = match button {
                                rdev::Button::Left => ActionType::Click,
                                rdev::Button::Right => ActionType::RightClick,
                                _ => return,
                            };
                            Some(CaptureEvent {
                                action_type,
                                position: Some((event.x as i32, event.y as i32)),
                                key: None,
                            })
                        }
                        EventType::Wheel { .. } => {
                            Some(CaptureEvent {
                                action_type: ActionType::Scroll,
                                position: None,
                                key: None,
                            })
                        }
                        EventType::KeyPress(key) => {
                            Some(CaptureEvent {
                                action_type: ActionType::KeyPress(key.name),
                                position: None,
                                key: Some(key.name),
                            })
                        }
                        _ => None,
                    };

                    if let Some(evt) = capture_event {
                        debug!("Capture event: {:?}", evt);
                        if sender.send(evt).is_err() {
                            error!("Failed to send capture event");
                        }
                    }
                };

                if let Err(e) = listen(callback) {
                    error!("Error listening to input events: {:?}", e);
                }

                info!("Input monitor stopped");
            });
        }
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

impl Default for InputMonitor {
    fn default() -> Self {
        Self::new()
    }
}
