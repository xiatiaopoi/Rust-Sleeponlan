use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use winapi::um::winuser::{ExitWindowsEx, EWX_SHUTDOWN, EWX_FORCE};
use winapi::um::powrprof::SetSuspendState;

fn main() {
    let listener = TcpListener::bind("0.0.0.0:9999").expect("无法绑定端口");
    println!("SleepOnLan服务启动，监听端口9999...");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(|| {
                    handle_client(stream);
                });
            }
            Err(e) => {
                println!("连接失败: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(size) => {
            let request = String::from_utf8_lossy(&buffer[..size]);
            println!("接收到命令: {}", request.trim());

            let response = process_command(request.trim());
            stream.write_all(response.as_bytes()).expect("写入响应失败");
        }
        Err(e) => {
            println!("读取失败: {}", e);
        }
    }
}

fn process_command(command: &str) -> String {
    match command {
        "shutdown" => {
            shutdown_system();
            "正在关机...".to_string()
        }
        "sleep" => {
            sleep_system();
            "正在休眠...".to_string()
        }
        "status" => {
            get_system_status()
        }
        _ => {
            "未知命令".to_string()
        }
    }
}

fn shutdown_system() {
    unsafe {
        let result = ExitWindowsEx(EWX_SHUTDOWN | EWX_FORCE, 0);
        if result == 0 {
            println!("关机失败");
        }
    }
}

fn sleep_system() {
    unsafe {
        let result = SetSuspendState(0, 1, 0);
        if result == 0 {
            println!("休眠失败");
        }
    }
}

fn get_system_status() -> String {
    let current_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("系统运行中\n当前时间戳: {}\nSleepOnLan服务正常运行", current_time)
}
