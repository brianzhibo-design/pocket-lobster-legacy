// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod stream;

use std::path::PathBuf;

/// 获取便携数据目录：exe 同级的 data/ 文件夹
/// 这样数据全部存在 U 盘上，换台电脑照样用
fn get_portable_data_dir() -> PathBuf {
    let exe_path = std::env::current_exe().expect("Failed to get executable path");
    let exe_dir = exe_path.parent().expect("Failed to get executable directory");
    let data_dir = exe_dir.join("data");
    // 自动创建 data 目录
    std::fs::create_dir_all(&data_dir).ok();
    data_dir
}

fn main() {
    // 设置便携数据目录为环境变量，前端可以通过 Tauri API 读取
    let data_dir = get_portable_data_dir();
    std::env::set_var("POCKET_LOBSTER_DATA_DIR", data_dir.to_str().unwrap_or("./data"));

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            stream::stream_fetch,
            get_data_dir,
            read_memory,
            write_memory,
            read_profile,
            write_profile
        ])
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|_app| {
            // 确保 data 子目录存在
            let data_dir = get_portable_data_dir();
            std::fs::create_dir_all(data_dir.join("conversations")).ok();
            std::fs::create_dir_all(data_dir.join("config")).ok();
            println!("口袋龙虾数据目录: {:?}", data_dir);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ===== Tauri Commands: 前端可调用的 Rust 函数 =====

/// 返回便携数据目录路径
#[tauri::command]
fn get_data_dir() -> String {
    get_portable_data_dir().to_string_lossy().to_string()
}

/// 读取记忆文件 (memory.json)
#[tauri::command]
fn read_memory() -> Result<String, String> {
    let path = get_portable_data_dir().join("memory.json");
    if path.exists() {
        std::fs::read_to_string(&path).map_err(|e| e.to_string())
    } else {
        Ok("{}".to_string())
    }
}

/// 写入记忆文件
#[tauri::command]
fn write_memory(content: String) -> Result<(), String> {
    let path = get_portable_data_dir().join("memory.json");
    std::fs::write(&path, content).map_err(|e| e.to_string())
}

/// 读取用户画像 (profile.json)
#[tauri::command]
fn read_profile() -> Result<String, String> {
    let path = get_portable_data_dir().join("profile.json");
    if path.exists() {
        std::fs::read_to_string(&path).map_err(|e| e.to_string())
    } else {
        Ok("{}".to_string())
    }
}

/// 写入用户画像
#[tauri::command]
fn write_profile(content: String) -> Result<(), String> {
    let path = get_portable_data_dir().join("profile.json");
    std::fs::write(&path, content).map_err(|e| e.to_string())
}
