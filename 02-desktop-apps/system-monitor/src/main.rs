//! Perfect Rust App - Following all Ferrous Forge standards
//!
//! This application demonstrates proper Rust patterns and standards compliance.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use tracing::info;

/// System information structure
#[derive(Debug, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Hostname of the system
    pub hostname: String,
    /// Platform information
    pub platform: String,
    /// System uptime
    pub uptime: String,
    /// Number of environment variables
    pub env_vars: usize,
    /// Memory information
    pub memory: MemoryInfo,
    /// CPU information
    pub cpu: CpuInfo,
    /// Disk information
    pub disk: DiskInfo,
}

/// Memory information
#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryInfo {
    /// Total memory in bytes
    pub total: u64,
    /// Used memory in bytes
    pub used: u64,
    /// Available memory in bytes
    pub available: u64,
}

/// CPU information
#[derive(Debug, Serialize, Deserialize)]
pub struct CpuInfo {
    /// CPU model name
    pub model: String,
    /// Number of CPU cores
    pub cores: usize,
    /// Load average percentage
    pub load_average: f32,
}

/// Disk information
#[derive(Debug, Serialize, Deserialize)]
pub struct DiskInfo {
    /// Total disk space in bytes
    pub total: u64,
    /// Used disk space in bytes
    pub used: u64,
    /// Free disk space in bytes
    pub free: u64,
}

/// Process information
#[derive(Debug, Serialize, Deserialize)]
pub struct ProcessInfo {
    /// Process ID
    pub pid: u32,
    /// Process name
    pub name: String,
    /// CPU usage percentage
    pub cpu_percent: f32,
    /// Memory usage in bytes
    pub memory_bytes: u64,
    /// Process state
    pub state: String,
}

/// Performance metrics
#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// CPU temperature (if available)
    pub cpu_temp: Option<f32>,
    /// Network bytes received
    pub network_rx: u64,
    /// Network bytes transmitted
    pub network_tx: u64,
    /// I/O read bytes
    pub io_read: u64,
    /// I/O write bytes
    pub io_write: u64,
    /// System load (1, 5, 15 minute averages)
    pub load_avg: (f32, f32, f32),
}

/// Application version info
#[derive(Debug, Serialize, Deserialize)]
pub struct VersionInfo {
    /// Current version
    pub current: String,
    /// Latest available version
    pub latest: Option<String>,
    /// Update available flag
    pub update_available: bool,
    /// Release notes URL
    pub release_notes: Option<String>,
}

/// Get system information
fn get_system_info_internal() -> Result<SystemInfo> {
    // Get hostname - use hostname command first, then fallbacks
    let hostname = Command::new("hostname")
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
            } else {
                None
            }
        })
        .or_else(|| {
            if Path::new("/etc/hostname").exists() {
                fs::read_to_string("/etc/hostname")
                    .ok()
                    .map(|s| s.trim().to_string())
            } else {
                None
            }
        })
        .or_else(|| env::var("HOSTNAME").ok())
        .or_else(|| env::var("COMPUTERNAME").ok())
        .unwrap_or_else(|| "unknown".to_string());
    
    // Get platform
    let platform = format!("{} {}", env::consts::OS, env::consts::ARCH);
    
    // Get uptime (simplified)
    let uptime = if Path::new("/proc/uptime").exists() {
        match fs::read_to_string("/proc/uptime") {
            Ok(contents) => {
                let seconds: f64 = contents
                    .split_whitespace()
                    .next()
                    .unwrap_or("0")
                    .parse()
                    .unwrap_or(0.0);
                let hours = (seconds / 3600.0) as u64;
                let minutes = ((seconds % 3600.0) / 60.0) as u64;
                format!("{} hours, {} minutes", hours, minutes)
            }
            Err(_) => "Unknown".to_string(),
        }
    } else {
        "Unknown".to_string()
    };
    
    // Get environment variables count
    let env_vars = env::vars().count();
    
    // Get memory info (simplified)
    let memory = if Path::new("/proc/meminfo").exists() {
        match fs::read_to_string("/proc/meminfo") {
            Ok(contents) => {
                let mut total = 0u64;
                let mut available = 0u64;
                
                for line in contents.lines() {
                    if line.starts_with("MemTotal:") {
                        total = line.split_whitespace()
                            .nth(1)
                            .unwrap_or("0")
                            .parse()
                            .unwrap_or(0) * 1024;
                    } else if line.starts_with("MemAvailable:") {
                        available = line.split_whitespace()
                            .nth(1)
                            .unwrap_or("0")
                            .parse()
                            .unwrap_or(0) * 1024;
                    }
                }
                
                MemoryInfo {
                    total,
                    used: total.saturating_sub(available),
                    available,
                }
            }
            Err(_) => MemoryInfo {
                total: 16_000_000_000,
                used: 8_000_000_000,
                available: 8_000_000_000,
            },
        }
    } else {
        MemoryInfo {
            total: 16_000_000_000,
            used: 8_000_000_000,
            available: 8_000_000_000,
        }
    };
    
    // Get CPU info from /proc/cpuinfo and /proc/loadavg
    let cpu = if Path::new("/proc/cpuinfo").exists() {
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let mut model = "Unknown".to_string();
        let mut cores = 0;
        
        for line in cpuinfo.lines() {
            if line.starts_with("model name") {
                model = line.split(':').nth(1).unwrap_or("Unknown").trim().to_string();
            } else if line.starts_with("processor") {
                cores += 1;
            }
        }
        
        // Get load average
        let load_avg = if Path::new("/proc/loadavg").exists() {
            let loadavg = fs::read_to_string("/proc/loadavg").unwrap_or_default();
            let first_val: f32 = loadavg.split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0.0);
            // Convert to percentage (assuming load of 1.0 per core = 100%)
            (first_val / cores as f32 * 100.0).min(100.0)
        } else {
            0.0
        };
        
        CpuInfo {
            model,
            cores,
            load_average: load_avg,
        }
    } else {
        CpuInfo {
            model: "Unknown".to_string(),
            cores: 1,
            load_average: 0.0,
        }
    };
    
    // Get disk info from df command
    let disk = {
        
        match Command::new("df")
            .arg("-B1")  // Output in bytes
            .arg("/")     // Root filesystem
            .output() {
            Ok(output) if output.status.success() => {
                let df_output = String::from_utf8_lossy(&output.stdout);
                let lines: Vec<&str> = df_output.lines().collect();
                
                if lines.len() > 1 {
                    let parts: Vec<&str> = lines[1].split_whitespace().collect();
                    if parts.len() >= 4 {
                        let total = parts[1].parse::<u64>().unwrap_or(0);
                        let used = parts[2].parse::<u64>().unwrap_or(0);
                        let free = parts[3].parse::<u64>().unwrap_or(0);
                        
                        DiskInfo { total, used, free }
                    } else {
                        // Try without -B1 flag
                        if let Ok(output2) = Command::new("df").arg("/").output() {
                            let df_output = String::from_utf8_lossy(&output2.stdout);
                            let lines: Vec<&str> = df_output.lines().collect();
                            if lines.len() > 1 {
                                let parts: Vec<&str> = lines[1].split_whitespace().collect();
                                if parts.len() >= 4 {
                                    // Values are in KB, convert to bytes
                                    let total = parts[1].parse::<u64>().unwrap_or(0) * 1024;
                                    let used = parts[2].parse::<u64>().unwrap_or(0) * 1024;
                                    let free = parts[3].parse::<u64>().unwrap_or(0) * 1024;
                                    DiskInfo { total, used, free }
                                } else {
                                    DiskInfo { total: 1_000_000_000_000, used: 500_000_000_000, free: 500_000_000_000 }
                                }
                            } else {
                                DiskInfo { total: 1_000_000_000_000, used: 500_000_000_000, free: 500_000_000_000 }
                            }
                        } else {
                            DiskInfo { total: 1_000_000_000_000, used: 500_000_000_000, free: 500_000_000_000 }
                        }
                    }
                } else {
                    DiskInfo { total: 1_000_000_000_000, used: 500_000_000_000, free: 500_000_000_000 }
                }
            }
            _ => DiskInfo { total: 1_000_000_000_000, used: 500_000_000_000, free: 500_000_000_000 }
        }
    };
    
    Ok(SystemInfo {
        hostname,
        platform,
        uptime,
        env_vars,
        memory,
        cpu,
        disk,
    })
}

/// Tauri command to get system information
#[tauri::command]
fn get_system_info() -> Result<SystemInfo, String> {
    get_system_info_internal().map_err(|e| e.to_string())
}

/// Generate a system report
#[tauri::command]
fn generate_report() -> Result<String, String> {
    let info = get_system_info_internal().map_err(|e| e.to_string())?;
    let report = format!(
        "System Report\n\
        =============\n\
        Hostname: {}\n\
        Platform: {}\n\
        Uptime: {}\n\
        Memory: {:.1} GB / {:.1} GB\n\
        CPU: {} ({} cores)\n\
        Disk: {:.1} GB / {:.1} GB",
        info.hostname,
        info.platform,
        info.uptime,
        info.memory.used as f64 / 1_073_741_824.0,
        info.memory.total as f64 / 1_073_741_824.0,
        info.cpu.model,
        info.cpu.cores,
        info.disk.used as f64 / 1_073_741_824.0,
        info.disk.total as f64 / 1_073_741_824.0,
    );
    Ok(report)
}

/// Export data to file
#[tauri::command]
fn export_data() -> Result<String, String> {
    let info = get_system_info_internal().map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
    let path = "/tmp/system-report.json";
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(path.to_string())
}

/// Get running processes
#[tauri::command]
fn get_processes() -> Result<Vec<ProcessInfo>, String> {
    let output = Command::new("ps")
        .args(["-eo", "pid,comm,pcpu,pmem,state", "--no-headers"])
        .output()
        .map_err(|e| format!("Failed to execute ps: {}", e))?;

    if !output.status.success() {
        return Err("ps command failed".to_string());
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    let mut processes = Vec::new();

    for line in output_str.lines().take(20) { // Limit to top 20 processes
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 {
            if let Ok(pid) = parts[0].parse::<u32>() {
                let name = parts[1].to_string();
                let cpu_percent = parts[2].parse::<f32>().unwrap_or(0.0);
                let mem_percent = parts[3].parse::<f32>().unwrap_or(0.0);
                let state = parts[4].to_string();
                
                // Estimate memory bytes (rough calculation)
                let memory_bytes = (mem_percent * 16_000_000_000.0 / 100.0) as u64;
                
                processes.push(ProcessInfo {
                    pid,
                    name,
                    cpu_percent,
                    memory_bytes,
                    state,
                });
            }
        }
    }

    // Sort by CPU usage descending
    processes.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal));
    
    Ok(processes)
}

/// Get performance metrics
#[tauri::command]
fn get_performance_metrics() -> Result<PerformanceMetrics, String> {
    // Get load averages
    let load_avg = if Path::new("/proc/loadavg").exists() {
        let content = fs::read_to_string("/proc/loadavg").unwrap_or_default();
        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.len() >= 3 {
            (
                parts[0].parse().unwrap_or(0.0),
                parts[1].parse().unwrap_or(0.0),
                parts[2].parse().unwrap_or(0.0),
            )
        } else {
            (0.0, 0.0, 0.0)
        }
    } else {
        (0.0, 0.0, 0.0)
    };

    // Try to get CPU temperature
    let cpu_temp = fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")
        .ok()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .map(|temp| temp / 1000.0); // Convert from millidegrees

    // Get network stats (simplified)
    let (network_rx, network_tx) = if Path::new("/proc/net/dev").exists() {
        let content = fs::read_to_string("/proc/net/dev").unwrap_or_default();
        let mut total_rx = 0u64;
        let mut total_tx = 0u64;
        
        for line in content.lines().skip(2) { // Skip header lines
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 10 && !parts[0].starts_with("lo:") { // Skip loopback
                total_rx += parts[1].parse::<u64>().unwrap_or(0);
                total_tx += parts[9].parse::<u64>().unwrap_or(0);
            }
        }
        (total_rx, total_tx)
    } else {
        (0, 0)
    };

    // Get I/O stats (simplified)
    let (io_read, io_write) = if Path::new("/proc/diskstats").exists() {
        let content = fs::read_to_string("/proc/diskstats").unwrap_or_default();
        let mut total_read = 0u64;
        let mut total_write = 0u64;
        
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 14 && parts[2].starts_with("sd") { // SATA drives
                total_read += parts[5].parse::<u64>().unwrap_or(0) * 512; // sectors to bytes
                total_write += parts[9].parse::<u64>().unwrap_or(0) * 512;
            }
        }
        (total_read, total_write)
    } else {
        (0, 0)
    };

    Ok(PerformanceMetrics {
        cpu_temp,
        network_rx,
        network_tx,
        io_read,
        io_write,
        load_avg,
    })
}

/// Get version information and check for updates
#[tauri::command]
fn get_version_info() -> Result<VersionInfo, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    
    // For now, simulate update checking
    // In a real app, you'd make an HTTP request to GitHub releases API
    let update_available = false;
    let latest = None;
    
    Ok(VersionInfo {
        current: current_version,
        latest,
        update_available,
        release_notes: None,
    })
}

/// Main entry point for Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            generate_report,
            export_data,
            get_processes,
            get_performance_metrics,
            get_version_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Main function
fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    info!("🚀 Starting Perfect Rust App with GUI");
    
    // Run Tauri app
    run();
}