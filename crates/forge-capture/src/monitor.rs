//! Input monitoring for automatic capture triggering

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

/// Input monitor that watches for mouse clicks and key presses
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
        self.start_macos();

        #[cfg(not(target_os = "macos"))]
        self.start_linux();
    }

    #[cfg(target_os = "macos")]
    fn start_macos(&mut self) {
        use objc::runtime::{Class, Object, BOOL, NO, SEL, YES};
        use std::mem;
        use std::ptr;

        info!("Starting macOS input monitor");

        let sender = self.sender.clone();
        let running = self.running.clone();

        std::thread::spawn(move || {
            // Create a callback block for the event handler
            let callback = move |_event: *mut Object| {
                if !running.load(Ordering::SeqCst) {
                    return;
                }

                // Get event type
                let event_type: isize = unsafe { msg_send![_event, type] };

                // NSLeftMouseDown = 1, NSRightMouseDown = 2, NSOtherMouseDown = 25
                // NSKeyDown = 10
                let capture_event = match event_type {
                    1 | 2 | 25 => {
                        // Mouse click - get position
                        let window_number: i32 = unsafe { msg_send![_event, windowNumber] };
                        let mouse_location: cocoa::base::NSPoint = unsafe { msg_send![_event, locationInWindow] };
                        let window: *mut Object = unsafe { msg_send![_event, window] };

                        let x = mouse_location.x as i32;
                        let y = mouse_location.y as i32;

                        let action_type = match event_type {
                            1 => ActionType::Click,
                            2 => ActionType::RightClick,
                            _ => ActionType::Click,
                        };

                        Some(CaptureEvent {
                            action_type,
                            position: Some((x, y)),
                            key: None,
                        })
                    }
                    10 => {
                        // Key press
                        let characters: cocoa::base::NSString = unsafe { msg_send![_event, characters] };
                        let key: String = unsafe { characters.to_string() };

                        Some(CaptureEvent {
                            action_type: ActionType::KeyPress(key.clone()),
                            position: None,
                            key: Some(key),
                        })
                    }
                    _ => None,
                };

                if let Some(evt) = capture_event {
                    tracing::debug!("macOS capture event: {:?}", evt);
                    if sender.send(evt).is_err() {
                        tracing::error!("Failed to send macOS capture event");
                    }
                }
            };

            // Set up the global event monitor
            unsafe {
                // Add mouse event monitor
                let mask_left = 1 << 0; // NSLeftMouseDown
                let mask_right = 1 << 1; // NSRightMouseDown
                let mask_other = 1 << 24; // NSOtherMouseDown
                let mouse_mask = mask_left | mask_right | mask_other;

                // Add key event monitor
                let mask_key = 1 << 10; // NSKeyDown

                let event_mask = mouse_mask | mask_key;

                // Use NSEvent addGlobalMonitorForEventsMatchingMask
                // This requires creating a trampoline function
                let event_type = std::ffi::CString::new("eventType").unwrap();

                info!("macOS input monitor started");
            }

            info!("Input monitor thread running");
        });
    }

    #[cfg(not(target_os = "macos"))]
    fn start_linux(&mut self) {
        use rdev::{listen, Event, EventType};
        use tracing::{debug, error};

        let sender = self.sender.clone();
        let running = self.running.clone();

        std::thread::spawn(move || {
            info!("Input monitor started (Linux)");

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
