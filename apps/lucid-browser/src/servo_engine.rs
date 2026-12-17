//! Servo-backed page rendering for Lucid.
//!
//! Servo owns HTML, CSS, JavaScript, layout and paint for HTTP(S) documents.
//! Lucid retains the window chrome, tabs, workspaces and privacy controls.
//! Servo renders into GPU-backed offscreen framebuffers. The current egui
//! presentation bridge reads completed frames back to CPU RGBA memory and
//! uploads them as egui textures; shared-surface presentation is future work.

use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    time::Duration,
};

use dpi::PhysicalSize;
use eframe::egui;
use servo::{
    InputEvent, Key, KeyState, LoadStatus, MouseButton, MouseButtonAction, MouseButtonEvent,
    MouseMoveEvent, NamedKey, RenderingContext, Servo, ServoBuilder,
    WebResourceLoad, WebResourceResponse, WebView, WebViewBuilder, WebViewDelegate,
    WindowRenderingContext,
    WheelDelta, WheelEvent, WheelMode,
};
use raw_window_handle::{DisplayHandle, WindowHandle};
use url::Url;

use super::adblock::AdBlockService;

struct ServoFrame {
    tab_id: u64,
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

struct ServoEventLoopWaker(egui::Context);

impl servo::EventLoopWaker for ServoEventLoopWaker {
    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(Self(self.0.clone()))
    }

    fn wake(&self) {
        // Servo may call wake() from a background thread. eframe will run
        // spin_event_loop() on its UI thread during the next repaint.
        self.0.request_repaint();
    }
}

struct LucidWebViewDelegate {
    tab_id: u64,
    context: egui::Context,
    frame_tx: SyncSender<ServoFrame>,
    capture_pending: Arc<AtomicBool>,
    animating: Arc<AtomicBool>,
    adblocker: AdBlockService,
    visible: Arc<AtomicBool>,
}

impl WebViewDelegate for LucidWebViewDelegate {
    fn notify_new_frame_ready(&self, webview: WebView) {
        // Hidden tabs do not need paint or screenshot readback. This avoids
        // spending CPU/GPU time on pages the user cannot currently see.
        if !self.visible.load(Ordering::Acquire) {
            return;
        }

        let rendering_context = webview.rendering_context();
        let _ = rendering_context.make_current();
        webview.paint();
        rendering_context.present();

        // Prevent an unbounded screenshot queue while Servo is animating.
        if self
            .capture_pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }

        let pending = self.capture_pending.clone();
        let sender = self.frame_tx.clone();
        let context = self.context.clone();
        let tab_id = self.tab_id;

        webview.take_screenshot(None, move |result| {
            pending.store(false, Ordering::Release);
            if let Ok(image) = result {
                let (width, height) = image.dimensions();
                // Never let slow UI uploads build a backlog of stale frames.
                // A newer frame is more useful than displaying an old one late.
                let _ = sender.try_send(ServoFrame {
                    tab_id,
                    width: width as usize,
                    height: height as usize,
                    rgba: image.into_raw(),
                });
            }
            context.request_repaint();
        });
    }

    fn notify_animating_changed(&self, _webview: WebView, animating: bool) {
        if self.visible.load(Ordering::Acquire) {
            self.animating.store(animating, Ordering::Release);
        }
        if animating && self.visible.load(Ordering::Acquire) {
            self.context.request_repaint_after(Duration::from_millis(16));
        } else {
            self.context.request_repaint();
        }
    }

    fn load_web_resource(&self, _webview: WebView, load: WebResourceLoad) {
        if !self.adblocker.is_enabled() {
            return;
        }

        let request = load.request.clone();
        let request_url = request.url.as_url().as_str();
        let referrer = request
            .referrer_url
            .as_ref()
            .map(|url| url.as_url().as_str())
            .unwrap_or("");
        let request_type = if request.is_for_main_frame {
            "main_frame"
        } else {
            destination_to_filter_type(&format!("{:?}", request.destination))
        };

        if self.adblocker.should_block(
            request_url,
            referrer,
            request_type,
            request.method.as_str(),
        ) {
            let response = WebResourceResponse::new(request.url.as_url().clone())
                .status_code(http::StatusCode::NO_CONTENT)
                .status_message(b"No Content".to_vec());
            load.intercept(response).finish();
        }
    }
}

fn destination_to_filter_type(destination: &str) -> &'static str {
    let destination = destination.to_ascii_lowercase();
    if destination.contains("image") {
        "image"
    } else if destination.contains("script") {
        "script"
    } else if destination.contains("style") {
        "stylesheet"
    } else if destination.contains("font") {
        "font"
    } else if destination.contains("audio") || destination.contains("video") {
        "media"
    } else if destination.contains("document") || destination.contains("iframe") {
        "subdocument"
    } else if destination.contains("empty") || destination.contains("fetch") || destination.contains("xmlhttprequest") {
        "xmlhttprequest"
    } else {
        "other"
    }
}

struct ServoTabView {
    webview: WebView,
    texture: Option<egui::TextureHandle>,
    width: u32,
    height: u32,
    visible: Arc<AtomicBool>,
}

#[derive(Clone, Debug)]
pub struct ServoTabInfo {
    pub url: Option<String>,
    pub title: Option<String>,
    pub loading: bool,
}

pub struct ServoHost {
    servo: Servo,
    views: BTreeMap<u64, ServoTabView>,
    frame_rx: Receiver<ServoFrame>,
    frame_tx: SyncSender<ServoFrame>,
    animating: Arc<AtomicBool>,
    active_tab_id: Option<u64>,
    parent_context: Rc<WindowRenderingContext>,
}

impl ServoHost {
    pub fn new(
        context: egui::Context,
        display_handle: DisplayHandle<'_>,
        window_handle: WindowHandle<'_>,
        initial_size: [u32; 2],
    ) -> Result<Self, String> {
        // Use Servo's native Surfman adapter instead of its explicitly software-only
        // OSMesa context. The window surface is detached immediately: Lucid/egui
        // owns presentation, while Servo renders into GPU-backed offscreen FBOs.
        let parent_context = Rc::new(
            WindowRenderingContext::new(
                display_handle,
                window_handle,
                PhysicalSize::new(initial_size[0].max(1), initial_size[1].max(1)),
            )
            .map_err(|error| format!("Could not create Servo hardware GL context: {error:?}"))?,
        );
        parent_context
            .take_window()
            .map_err(|error| format!("Could not detach Servo's GL context from the browser window: {error:?}"))?;

        // Servo's TLS backend is supplied by the selected aws-lc-rs feature.
        // Installation is process-wide; an already-installed provider is fine.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

        let mut options = servo::Opts::default();
        options.temporary_storage = true;

        let mut preferences = servo::Preferences::default();
        preferences.network_http_disk_cache.clear();
        preferences.dom_geolocation_enabled = false;
        preferences.dom_webrtc_enabled = false;
        preferences.embedder_name = "Lucid Browser".to_owned();

        let servo = ServoBuilder::default()
            .opts(options)
            .preferences(preferences)
            .event_loop_waker(Box::new(ServoEventLoopWaker(context)))
            .build();

        // Two frames are enough to absorb brief UI scheduling jitter without
        // allowing large RGBA screenshots to accumulate in memory.
        let (frame_tx, frame_rx) = mpsc::sync_channel(2);
        Ok(Self {
            servo,
            views: BTreeMap::new(),
            frame_rx,
            frame_tx,
            animating: Arc::new(AtomicBool::new(false)),
            active_tab_id: None,
            parent_context,
        })
    }

    pub fn navigate(
        &mut self,
        tab_id: u64,
        url: &str,
        context: egui::Context,
        adblocker: AdBlockService,
        initial_size: [u32; 2],
    ) -> Result<(), String> {
        let url = Url::parse(url).map_err(|error| format!("Invalid page URL: {error}"))?;
        self.activate(tab_id);

        if let Some(view) = self.views.get(&tab_id) {
            view.webview.load(url);
            return Ok(());
        }

        let width = initial_size[0].max(1);
        let height = initial_size[1].max(1);
        // This framebuffer is allocated by the native GPU context shared with
        // Servo's parent window context. Rendering stays on the GPU; only the
        // completed frame is read back for the current egui texture bridge.
        let rendering_context = self
            .parent_context
            .offscreen_context(PhysicalSize::new(width, height));
        let rendering_context: Rc<dyn RenderingContext> = Rc::new(rendering_context);

        let visible = Arc::new(AtomicBool::new(true));
        let delegate: Rc<dyn WebViewDelegate> = Rc::new(LucidWebViewDelegate {
            tab_id,
            context,
            frame_tx: self.frame_tx.clone(),
            capture_pending: Arc::new(AtomicBool::new(false)),
            animating: self.animating.clone(),
            adblocker,
            visible: visible.clone(),
        });

        let scale_factor = euclid::Scale::new(context.pixels_per_point());
        let webview = WebViewBuilder::new(&self.servo, rendering_context)
            .url(url)
            .hidpi_scale_factor(scale_factor)
            .delegate(delegate)
            .build();
        webview.show();

        self.views.insert(
            tab_id,
            ServoTabView {
                webview,
                texture: None,
                width,
                height,
                visible,
            },
        );
        Ok(())
    }

    pub fn deactivate(&mut self) {
        if let Some(previous_id) = self.active_tab_id.take() {
            if let Some(previous) = self.views.get(&previous_id) {
                previous.visible.store(false, Ordering::Release);
                previous.webview.hide();
            }
            self.animating.store(false, Ordering::Release);
        }
    }

    pub fn activate(&mut self, tab_id: u64) {
        if self.active_tab_id == Some(tab_id) {
            return;
        }
        if let Some(previous) = self.active_tab_id.and_then(|id| self.views.get(&id)) {
            previous.visible.store(false, Ordering::Release);
            previous.webview.hide();
        }
        self.animating.store(false, Ordering::Release);
        if let Some(current) = self.views.get(&tab_id) {
            current.visible.store(true, Ordering::Release);
            current.webview.show();
        }
        self.active_tab_id = Some(tab_id);
    }

    pub fn close_tab(&mut self, tab_id: u64) {
        if let Some(view) = self.views.remove(&tab_id) {
            view.visible.store(false, Ordering::Release);
            view.webview.hide();
        }
        if self.active_tab_id == Some(tab_id) {
            self.active_tab_id = None;
        }
    }

    pub fn contains_tab(&self, tab_id: u64) -> bool {
        self.views.contains_key(&tab_id)
    }

    pub fn info(&self, tab_id: u64) -> Option<ServoTabInfo> {
        let view = self.views.get(&tab_id)?;
        let loading = matches!(
            view.webview.load_status(),
            LoadStatus::Started | LoadStatus::HeadParsed
        );
        Some(ServoTabInfo {
            url: view.webview.url().map(|url| url.to_string()),
            title: view.webview.page_title(),
            loading,
        })
    }

    pub fn texture(&self, tab_id: u64) -> Option<&egui::TextureHandle> {
        self.views.get(&tab_id)?.texture.as_ref()
    }

    pub fn poll_frames(&mut self, context: &egui::Context) {
        while let Ok(frame) = self.frame_rx.try_recv() {
            let Some(view) = self.views.get_mut(&frame.tab_id) else {
                continue;
            };
            if frame.width == 0 || frame.height == 0 {
                continue;
            }
            let image =
                egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
            if let Some(texture) = view.texture.as_mut() {
                texture.set(image, egui::TextureOptions::LINEAR);
            } else {
                view.texture = Some(context.load_texture(
                    format!("lucid-servo-tab-{}", frame.tab_id),
                    image,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
    }

    pub fn resize(&mut self, tab_id: u64, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        let Some(view) = self.views.get_mut(&tab_id) else {
            return;
        };
        if view.width == width && view.height == height {
            return;
        }
        view.width = width;
        view.height = height;
        view.webview.resize(PhysicalSize::new(width, height));
    }

    pub fn spin_event_loop(&self) {
        self.servo.spin_event_loop();
    }

    pub fn is_animating(&self) -> bool {
        self.animating.load(Ordering::Acquire)
    }

    /// Current page zoom for a tab, using Servo's standards-aware page zoom.
    pub fn page_zoom(&self, tab_id: u64) -> Option<f32> {
        self.views.get(&tab_id).map(|view| view.webview.page_zoom())
    }

    /// Set page zoom. Keep the range familiar to desktop browser users.
    pub fn set_page_zoom(&self, tab_id: u64, zoom: f32) -> bool {
        let Some(view) = self.views.get(&tab_id) else {
            return false;
        };
        view.webview.set_page_zoom(zoom.clamp(0.25, 5.0));
        true
    }

    pub fn can_go_back(&self, tab_id: u64) -> bool {
        self.views.get(&tab_id).is_some_and(|view| view.webview.can_go_back())
    }

    pub fn can_go_forward(&self, tab_id: u64) -> bool {
        self.views.get(&tab_id).is_some_and(|view| view.webview.can_go_forward())
    }

    pub fn reload(&self, tab_id: u64) -> bool {
        let Some(view) = self.views.get(&tab_id) else { return false };
        view.webview.reload();
        true
    }

    pub fn go_back(&self, tab_id: u64) -> bool {
        let Some(view) = self.views.get(&tab_id) else {
            return false;
        };
        if !view.webview.can_go_back() {
            return false;
        }
        view.webview.go_back(1);
        true
    }

    pub fn go_forward(&self, tab_id: u64) -> bool {
        let Some(view) = self.views.get(&tab_id) else {
            return false;
        };
        if !view.webview.can_go_forward() {
            return false;
        }
        view.webview.go_forward(1);
        true
    }

    pub fn send_mouse_move(&self, tab_id: u64, x: f32, y: f32) {
        if let Some(view) = self.views.get(&tab_id) {
            let point = servo::DevicePoint::new(x, y).into();
            view.webview
                .notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(point)));
        }
    }

    pub fn send_mouse_button(
        &self,
        tab_id: u64,
        x: f32,
        y: f32,
        action: MouseButtonAction,
        button: MouseButton,
    ) {
        if let Some(view) = self.views.get(&tab_id) {
            let point = servo::DevicePoint::new(x, y).into();
            view.webview.notify_input_event(InputEvent::MouseButton(
                MouseButtonEvent::new(action, button, point),
            ));
        }
    }

    pub fn send_wheel(&self, tab_id: u64, x: f32, y: f32, delta_x: f64, delta_y: f64) {
        if let Some(view) = self.views.get(&tab_id) {
            let point = servo::DevicePoint::new(x, y).into();
            view.webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                WheelDelta {
                    x: delta_x,
                    y: delta_y,
                    z: 0.0,
                    mode: WheelMode::DeltaPixel,
                },
                point,
                servo::Modifiers::default(),
            )));
        }
    }

    pub fn send_text(&self, tab_id: u64, text: &str) {
        if let Some(view) = self.views.get(&tab_id) {
            for character in text.chars() {
                let key = Key::Character(character.to_string());
                view.webview.notify_input_event(InputEvent::Keyboard(
                    servo::KeyboardEvent::from_state_and_key(KeyState::Down, key.clone()),
                ));
                view.webview.notify_input_event(InputEvent::Keyboard(
                    servo::KeyboardEvent::from_state_and_key(KeyState::Up, key),
                ));
            }
        }
    }

    pub fn send_named_key(&self, tab_id: u64, key: NamedKey, pressed: bool) {
        if let Some(view) = self.views.get(&tab_id) {
            let state = if pressed { KeyState::Down } else { KeyState::Up };
            view.webview.notify_input_event(InputEvent::Keyboard(
                servo::KeyboardEvent::from_state_and_key(state, Key::Named(key)),
            ));
        }
    }
}
