// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;
use tauri::Manager;
use tokio::net::TcpStream;
use tokio::time::sleep;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

struct AppState {
    /// 由本应用启动的 kimi web 进程；如果端口已被占用则为 None
    kimi_process: Mutex<Option<Child>>,
}

/// 检查 localhost:5494 是否已可连接
async fn is_kimi_ready() -> bool {
    TcpStream::connect("127.0.0.1:5494").await.is_ok()
}

/// Tauri 命令：等待 kimi web 服务就绪（最多约 60 秒）
#[tauri::command]
async fn wait_for_kimi(state: tauri::State<'_, AppState>) -> Result<(), String> {
    // 如果进程是我们启动的，等待它就绪；如果是外部已存在的，直接返回
    for _ in 0..300 {
        if is_kimi_ready().await {
            return Ok(());
        }
        sleep(Duration::from_millis(200)).await;
    }
    // 超时：尝试获取子进程错误信息
    if let Ok(mut guard) = state.kimi_process.lock() {
        if let Some(ref mut child) = *guard {
            // 检查子进程是否已退出
            match child.try_wait() {
                Ok(Some(status)) => {
                    return Err(format!(
                        "kimi web 进程已退出，状态码: {:?}",
                        status.code()
                    ));
                }
                Ok(None) => {
                    return Err(
                        "等待 kimi web 服务超时，请检查命令行是否有错误输出。".into(),
                    );
                }
                Err(e) => return Err(format!("无法检查子进程状态: {}", e)),
            }
        }
    }
    Err("等待 kimi web 服务超时。".into())
}

fn main() {
    // 1. 先检查端口是否已被占用（可能用户已手动运行了 kimi web）
    let port_already_in_use = std::net::TcpStream::connect("127.0.0.1:5494").is_ok();

    let child_opt = if port_already_in_use {
        eprintln!("[kimi-desktop] 检测到端口 5494 已被占用，将复用现有服务。");
        None
    } else {
        // 2. 启动 kimi web 进程（Windows 使用 CREATE_NO_WINDOW 避免弹出终端）
        let mut cmd = Command::new("kimi");
        cmd.args(["web", "--no-open"]);

        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        match cmd.spawn()
        {
            Ok(child) => {
                eprintln!("[kimi-desktop] 已启动 kimi web (PID: {})", child.id());
                Some(child)
            }
            Err(e) => {
                eprintln!("[kimi-desktop] 启动 kimi web 失败: {}", e);
                None
            }
        }
    };

    let state = AppState {
        kimi_process: Mutex::new(child_opt),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![wait_for_kimi])
        .setup(|app| {
            // 如果 kimi web 是我们启动的，在窗口标题栏显示提示
            if let Some(window) = app.get_webview_window("main") {
                if std::net::TcpStream::connect("127.0.0.1:5494").is_ok() {
                    // 端口已经可用（复用现有服务或启动极快）
                }
                let _ = window;
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(mut guard) = state.kimi_process.lock() {
                        if let Some(mut child) = guard.take() {
                            let pid = child.id();
                            eprintln!("[kimi-desktop] 正在终止 kimi web (PID: {})...", pid);
                            let _ = child.kill();
                            let _ = child.wait();
                            eprintln!("[kimi-desktop] kimi web 已终止。");
                        }
                    }
                }
            }
        });
}
