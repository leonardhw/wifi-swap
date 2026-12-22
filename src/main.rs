#![windows_subsystem = "windows"]

use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use wifi_swap::config::Config;
use wifi_swap::icon::{self, Badge};
use wifi_swap::menu::{Command, label};
use wifi_swap::platform::{SystemWifi, claim_single_instance, show_error};
use wifi_swap::switcher::{Policy, SwitchError, Wifi, next_target, status, switch_to};

const REFRESH_EVERY: Duration = Duration::from_secs(3);

enum AppEvent {
    IconClicked,
    Hotkey,
    Menu(String),
    Refreshed(Snapshot),
    Switched {
        target: String,
        result: Result<(), SwitchError>,
    },
}

/// What the system last reported.
#[derive(Clone, PartialEq)]
struct Snapshot {
    profiles: Result<Vec<String>, String>,
    current: Result<Option<String>, String>,
    ready: bool,
}

impl Snapshot {
    fn take() -> Self {
        Self {
            profiles: SystemWifi.profiles(),
            current: SystemWifi.current(),
            ready: SystemWifi.ready(),
        }
    }
}

struct App {
    tray: TrayIcon,
    /// Kept alive so the hotkey stays registered.
    _hotkey: Option<GlobalHotKeyManager>,
    proxy: EventLoopProxy<AppEvent>,
    config: Config,
    config_path: PathBuf,
    autostart: Option<AutoLaunch>,
    snapshot: Snapshot,
    /// The network being joined, while a switch is running.
    switching_to: Option<String>,
    /// Stands in for the current network when the system won't name it.
    last_target: Option<String>,
}

impl App {
    fn current(&self) -> Option<&str> {
        match &self.snapshot.current {
            Ok(name) => name.as_deref(),
            Err(_) => self.last_target.as_deref(),
        }
    }

    fn swap(&mut self) {
        match next_target(self.config.pair(), self.current()).map(String::from) {
            Some(target) => self.switch(target),
            None => self.tray.show_menu(),
        }
    }

    fn switch(&mut self, target: String) {
        if self.switching_to.is_some() {
            return;
        }
        self.switching_to = Some(target.clone());
        self.redraw();
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            let result = switch_to(&SystemWifi, &target, Policy::default());
            let _ = proxy.send_event(AppEvent::Refreshed(Snapshot::take()));
            let _ = proxy.send_event(AppEvent::Switched { target, result });
        });
    }

    fn switched(&mut self, target: String, result: Result<(), SwitchError>) {
        self.switching_to = None;
        match result {
            // Unverified means the system accepted it but hides the network name.
            Ok(()) | Err(SwitchError::Unverified(_)) => self.last_target = Some(target),
            Err(SwitchError::NotReady) => {
                report(format!(
                    "Joined \"{target}\", but it has not given this computer a network address yet."
                ));
                self.last_target = Some(target);
            }
            Err(SwitchError::TimedOut) => report(format!(
                "Could not join \"{target}\". It may be out of range or need you to sign in."
            )),
            Err(SwitchError::Rejected(why)) => {
                report(format!("Could not switch to \"{target}\".\n\n{why}"))
            }
        }
        self.redraw();
    }

    /// Returns false when the app should quit.
    fn run(&mut self, command: Command) -> bool {
        match command {
            Command::Swap => self.swap(),
            Command::Connect(name) => self.switch(name),
            Command::SetA(name) => {
                self.config.set_a(&name);
                self.save();
            }
            Command::SetB(name) => {
                self.config.set_b(&name);
                self.save();
            }
            Command::ToggleAutostart => self.toggle_autostart(),
            Command::Quit => return false,
        }
        true
    }

    fn save(&mut self) {
        if let Err(why) = self.config.save(&self.config_path) {
            report(why);
        }
        self.redraw();
    }

    fn autostart_enabled(&self) -> bool {
        self.autostart
            .as_ref()
            .is_some_and(|a| a.is_enabled().unwrap_or(false))
    }

    fn toggle_autostart(&mut self) {
        if let Some(autostart) = &self.autostart {
            let result = if self.autostart_enabled() {
                autostart.disable()
            } else {
                autostart.enable()
            };
            if let Err(why) = result {
                report(format!("Could not change the startup setting: {why}"));
            }
        }
        self.redraw();
    }

    fn redraw(&self) {
        let (badge, tooltip) = match (&self.switching_to, self.current()) {
            (Some(target), _) => (Badge::Switching, format!("Switching to {target}...")),
            (None, Some(name)) => {
                let ready = self.snapshot.ready;
                let tooltip = if ready {
                    format!("Wi-Fi: {name}")
                } else {
                    format!("Connecting to {name}...")
                };
                (
                    status(self.config.pair(), Some(name), ready).into(),
                    tooltip,
                )
            }
            (None, None) if self.snapshot.current.is_err() => {
                (Badge::Other, "Wi-Fi: network name unavailable".into())
            }
            (None, None) => (Badge::Disconnected, "Wi-Fi: not connected".into()),
        };
        let _ = self.tray.set_icon(make_icon(badge));
        let _ = self.tray.set_tooltip(Some(tooltip));
        match self.build_menu() {
            Ok(menu) => self.tray.set_menu(Some(Box::new(menu))),
            Err(why) => report(format!("Could not build the menu: {why}")),
        }
    }

    fn build_menu(&self) -> Result<Menu, tray_icon::menu::Error> {
        let menu = Menu::new();
        let idle = self.switching_to.is_none();
        let swap_text = match next_target(self.config.pair(), self.current()) {
            Some(target) => format!("Swap to {}", label(target)),
            None => "Choose networks A and B below".into(),
        };
        let can_swap = idle && self.config.pair().is_some();
        menu.append(&MenuItem::with_id(
            Command::Swap.id(),
            swap_text,
            can_swap,
            None,
        ))?;
        menu.append(&PredefinedMenuItem::separator())?;

        match &self.snapshot.profiles {
            Ok(profiles) => {
                let list = |title: String, make: fn(String) -> Command, checked: Option<&str>| {
                    let submenu = Submenu::new(title, idle);
                    for name in profiles {
                        submenu.append(&CheckMenuItem::with_id(
                            make(name.clone()).id(),
                            label(name),
                            true,
                            checked == Some(name),
                            None,
                        ))?;
                    }
                    menu.append(&submenu)
                };
                let a = self.config.network_a.as_deref();
                let b = self.config.network_b.as_deref();
                let named = |slot, name: Option<&str>| {
                    format!("Network {slot}: {}", label(name.unwrap_or("not set")))
                };
                list("Connect to".into(), Command::Connect, self.current())?;
                list(named("A", a), Command::SetA, a)?;
                list(named("B", b), Command::SetB, b)?;
            }
            Err(why) => menu.append(&MenuItem::new(label(why), false, None))?,
        }

        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&CheckMenuItem::with_id(
            Command::ToggleAutostart.id(),
            "Start at sign-in",
            self.autostart.is_some(),
            self.autostart_enabled(),
            None,
        ))?;
        menu.append(&MenuItem::with_id(Command::Quit.id(), "Quit", true, None))?;
        Ok(menu)
    }
}

fn make_icon(badge: Badge) -> Option<Icon> {
    Icon::from_rgba(icon::rgba(badge), icon::SIZE, icon::SIZE).ok()
}

/// Show an error without freezing the tray.
fn report(message: String) {
    thread::spawn(move || show_error(&message));
}

fn autostart() -> Option<AutoLaunch> {
    let exe = std::env::current_exe().ok()?;
    AutoLaunchBuilder::new()
        .set_app_name("Wi-Fi Swap")
        .set_app_path(exe.to_str()?)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
        .ok()
}

fn register_hotkey(keys: &str) -> Result<GlobalHotKeyManager, String> {
    let register = || -> Result<_, Box<dyn Error>> {
        let manager = GlobalHotKeyManager::new()?;
        manager.register(keys.parse::<HotKey>()?)?;
        Ok(manager)
    };
    register().map_err(|why| {
        format!("The hotkey {keys} is unavailable: {why}\n\nClicking the tray icon still works.")
    })
}

fn forward_events(proxy: &EventLoopProxy<AppEvent>) {
    let to = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = to.send_event(AppEvent::IconClicked);
        }
    }));
    let to = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let _ = to.send_event(AppEvent::Menu(event.id.0.clone()));
    })));
    let to = proxy.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = to.send_event(AppEvent::Hotkey);
        }
    }));
    let to = proxy.clone();
    thread::spawn(move || {
        while to.send_event(AppEvent::Refreshed(Snapshot::take())).is_ok() {
            thread::sleep(REFRESH_EVERY);
        }
    });
}

fn main() {
    if !claim_single_instance() {
        return;
    }
    let Some(config_path) = Config::default_path() else {
        return show_error("Could not find your settings folder.");
    };
    let config = Config::load(&config_path).unwrap_or_else(|why| {
        report(format!("{why}\n\nUsing default settings for now."));
        Config::default()
    });

    #[allow(unused_mut)]
    let mut event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let proxy = event_loop.create_proxy();
    let mut pending = Some((config, config_path));
    let mut app: Option<App> = None;
    #[cfg(all(target_os = "macos", not(feature = "demo")))]
    let mut _permission = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        // macOS only allows tray icons once the event loop is running.
        if let Event::NewEvents(tao::event::StartCause::Init) = event
            && let Some((config, config_path)) = pending.take()
        {
            let tray = TrayIconBuilder::new()
                .with_menu_on_left_click(false)
                .with_icon(make_icon(Badge::Disconnected).expect("built-in icon is valid"))
                .with_tooltip("Wi-Fi Swap")
                .build();
            let tray = match tray {
                Ok(tray) => tray,
                Err(why) => {
                    show_error(&format!("Could not create the tray icon: {why}"));
                    *control_flow = ControlFlow::Exit;
                    return;
                }
            };
            let hotkey = register_hotkey(&config.hotkey).map_err(report).ok();
            let new = App {
                tray,
                _hotkey: hotkey,
                proxy: proxy.clone(),
                config,
                config_path,
                autostart: autostart(),
                snapshot: Snapshot::take(),
                switching_to: None,
                last_target: None,
            };
            new.redraw();
            app = Some(new);
            #[cfg(all(target_os = "macos", not(feature = "demo")))]
            {
                _permission = Some(wifi_swap::platform::request_permission());
            }
            forward_events(&proxy);
        }

        let (Event::UserEvent(event), Some(running)) = (event, app.as_mut()) else {
            return;
        };
        match event {
            AppEvent::IconClicked => running.swap(),
            AppEvent::Hotkey => running.swap(),
            AppEvent::Menu(id) => {
                if Command::parse(&id).is_some_and(|command| !running.run(command)) {
                    // Dropping the tray removes its icon straight away.
                    app = None;
                    *control_flow = ControlFlow::Exit;
                }
            }
            // Redrawing replaces the menu, so only do it when something changed.
            AppEvent::Refreshed(snapshot) => {
                if snapshot != running.snapshot {
                    running.snapshot = snapshot;
                    running.redraw();
                }
            }
            AppEvent::Switched { target, result } => running.switched(target, result),
        }
    });
}
