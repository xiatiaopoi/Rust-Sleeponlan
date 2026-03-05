use eframe::egui;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use winapi::um::powrprof::SetSuspendState;
use winapi::um::winuser::{ExitWindowsEx, EWX_SHUTDOWN, EWX_FORCE};
use systray::Application;

struct AppState {
    status_message: String,
    is_running: bool,
    connected_clients: u32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            status_message: "Service starting...".to_string(),
            is_running: true,
            connected_clients: 0,
        }
    }
}

fn main() {
    let app_state = Arc::new(Mutex::new(AppState::default()));

    std::thread::spawn({
        let state = app_state.clone();
        move || {
            start_tcp_server(state);
        }
    });

    std::thread::spawn(|| {
        setup_systray();
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 380.0])
            .with_min_inner_size([320.0, 280.0])
            .with_title("SleepOnLan"),
        ..Default::default()
    };

    eframe::run_native(
        "SleepOnLan",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp { state: app_state }))),
    ).expect("Failed to run egui application");
}

fn setup_systray() {
    let mut app = Application::new().expect("Failed to create systray application");
    
    app.set_icon_from_file("icon.ico").expect("Failed to set icon");
    app.set_tooltip("SleepOnLan - Running").expect("Failed to set tooltip");
    
    let _ = app.add_menu_item::<fn(&mut systray::Application) -> Result<(), std::io::Error>, std::io::Error>("Show Window", |_app| {
        Ok(())
    });
    
    let _ = app.add_menu_separator();
    
    let _ = app.add_menu_item::<fn(&mut systray::Application) -> Result<(), std::io::Error>, std::io::Error>("Quit", |app| {
        app.quit();
        std::process::exit(0);
    });
    
    app.wait_for_message().expect("Error in systray message loop");
}

struct MyApp {
    state: Arc<Mutex<AppState>>,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("SleepOnLan Control Panel");
            ui.separator();

            let state = self.state.lock().unwrap();

            ui.label("Status:");
            ui.label(&state.status_message);

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Service: ");
                if state.is_running {
                    ui.colored_label(egui::Color32::GREEN, "Running");
                } else {
                    ui.colored_label(egui::Color32::RED, "Stopped");
                }
            });

            ui.horizontal(|ui| {
                ui.label("Port: ");
                ui.label("9999");
            });

            ui.horizontal(|ui| {
                ui.label("Connected Clients: ");
                ui.label(state.connected_clients.to_string());
            });

            ui.separator();

            ui.label("Commands available:");
            ui.label("  - shutdown: Shutdown the system");
            ui.label("  - sleep: Put the system to sleep");
            ui.label("  - status: Get system status");

            ui.separator();

            if ui.button("Shutdown Now").clicked() {
                ui.ctx().request_repaint();
                shutdown_system();
                let mut s = self.state.lock().unwrap();
                s.status_message = "Shutdown command sent".to_string();
            }

            if ui.button("Sleep Now").clicked() {
                ui.ctx().request_repaint();
                sleep_system();
                let mut s = self.state.lock().unwrap();
                s.status_message = "Sleep command sent".to_string();
            }

            ui.separator();
            ui.label("Application running - system tray icon active");
        });
    }
}

fn start_tcp_server(state: Arc<Mutex<AppState>>) {
    let listener = TcpListener::bind("0.0.0.0:9999").expect("Failed to bind port 9999");
    println!("SleepOnLan service started, listening on port 9999...");

    {
        let mut s = state.lock().unwrap();
        s.status_message = "Service running on port 9999".to_string();
        s.is_running = true;
    }

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                {
                    let mut s = state.lock().unwrap();
                    s.connected_clients += 1;
                }

                let state_clone = state.clone();
                thread::spawn(move || {
                    handle_client(stream, state_clone);
                });
            }
            Err(e) => {
                println!("Connection failed: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, state: Arc<Mutex<AppState>>) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(size) => {
            let request = String::from_utf8_lossy(&buffer[..size]);
            println!("Received command: {}", request.trim());

            let response = process_command(request.trim(), &state);
            stream.write_all(response.as_bytes()).expect("Failed to write response");
        }
        Err(e) => {
            println!("Read failed: {}", e);
        }
    }

    {
        let mut s = state.lock().unwrap();
        if s.connected_clients > 0 {
            s.connected_clients -= 1;
        }
    }
}

fn process_command(command: &str, state: &Arc<Mutex<AppState>>) -> String {
    match command {
        "shutdown" => {
            shutdown_system();
            "Shutting down...".to_string()
        }
        "sleep" => {
            sleep_system();
            "Sleeping...".to_string()
        }
        "status" => {
            let s = state.lock().unwrap();
            format!(
                "System running\nTimestamp: {}\nSleepOnLan service: OK\nPort: 9999\nConnected clients: {}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                s.connected_clients
            )
        }
        _ => {
            "Unknown command".to_string()
        }
    }
}

fn shutdown_system() {
    unsafe {
        let result = ExitWindowsEx(EWX_SHUTDOWN | EWX_FORCE, 0);
        if result == 0 {
            println!("Shutdown failed");
        }
    }
}

fn sleep_system() {
    unsafe {
        let result = SetSuspendState(0, 1, 0);
        if result == 0 {
            println!("Sleep failed");
        }
    }
}
