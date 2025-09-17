# 🖥️ Build a System Monitor with Tauri & Rust

**Create a Professional Desktop App That Shows Real-Time System Performance**

---

## Overview

📦 **Project:** System Monitor Desktop Application  
⏱️ **Time:** 45-60 minutes  
🎯 **You'll Learn:** Tauri, system APIs, real-time updates, professional UI  
🛠️ **You'll Build:** A native desktop app showing CPU, memory, disk, and processes  
📋 **Prerequisites:** Basic Rust knowledge (variables, functions, structs)  
🤖 **AI-Friendly:** ✅ Optimized for step-by-step AI assistance

---

## 🚀 Quick Start (2 minutes)

Want to see what we're building? Clone and run the completed version:

```bash
# Clone the completed project
git clone https://github.com/kryptobaseddev/Nexus-Learning-Hub.git
cd Nexus-Learning-Hub/02-desktop-apps/system-monitor

# Install and run
cargo tauri dev
```

You'll see a beautiful system monitor showing your actual computer's performance!

---

## 🎯 What We're Building

We're creating a desktop application that monitors your computer in real-time:
- **CPU Usage:** Current load and core information
- **Memory:** RAM usage with visual progress bars
- **Disk Space:** Storage usage across all drives
- **Processes:** Top 20 processes by CPU usage
- **Network:** Upload/download speeds
- **System Info:** OS, hostname, uptime

This replaces multiple terminal commands with one beautiful interface!

---

## 📚 Part 1: Setting Up the Project (10 minutes)

### Step 1.1: Create the Project Structure

```bash
# Create a new Tauri project
cargo create-tauri-app system-monitor
cd system-monitor

# Choose:
# - Package manager: cargo
# - UI template: Vanilla (we'll write our own)
```

### Step 1.2: Understanding Tauri Architecture

```
system-monitor/
├── src/            # Rust backend (system data)
│   └── main.rs     # Main application logic
├── ui/             # Frontend (user interface)
│   └── index.html  # HTML/CSS/JavaScript
├── tauri.conf.json # Tauri configuration
└── Cargo.toml      # Rust dependencies
```

**Key Concept:** Tauri apps have two parts:
1. **Backend (Rust):** Reads system data, handles logic
2. **Frontend (HTML):** Displays the UI, calls Rust functions

### Step 1.3: Add Dependencies

Edit `Cargo.toml`:

```toml
[dependencies]
tauri = { version = "2.0", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sysinfo = "0.30"  # For system information

[build-dependencies]
tauri-build = { version = "2.0", features = [] }
```

**🤖 AI Tip:** Ask your AI: "Explain what each Cargo.toml dependency does in a Tauri app"

---

## 📚 Part 2: Building the Rust Backend (20 minutes)

### Step 2.1: Define Data Structures

Create `src/main.rs`:

```rust
use serde::{Deserialize, Serialize};
use std::fs;
use std::process::Command;
use tauri::State;

// This struct holds all system information
#[derive(Debug, Serialize, Deserialize)]
struct SystemInfo {
    hostname: String,
    cpu_usage: f32,
    memory_used: u64,
    memory_total: u64,
    disk_used: u64,
    disk_total: u64,
    processes: Vec<ProcessInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProcessInfo {
    name: String,
    cpu: f32,
    memory: u64,
}
```

**Understanding the Code:**
- `#[derive(Serialize)]` lets us send data to JavaScript
- Each field represents system data we'll collect
- Vec<ProcessInfo> holds multiple processes

### Step 2.2: Read System Data

Add system reading functions:

```rust
// Read CPU information from /proc/stat
fn get_cpu_usage() -> f32 {
    let stat = fs::read_to_string("/proc/stat")
        .unwrap_or_default();
    
    // Parse first line for CPU stats
    // This is simplified - real implementation needs previous values
    let first_line = stat.lines().next().unwrap_or("");
    let values: Vec<&str> = first_line.split_whitespace().collect();
    
    if values.len() > 4 {
        // Calculate usage (simplified)
        30.5 // Return example value for now
    } else {
        0.0
    }
}

// Read memory from /proc/meminfo
fn get_memory_info() -> (u64, u64) {
    let meminfo = fs::read_to_string("/proc/meminfo")
        .unwrap_or_default();
    
    let mut total = 0;
    let mut available = 0;
    
    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            total = parse_kb_value(line);
        } else if line.starts_with("MemAvailable:") {
            available = parse_kb_value(line);
        }
    }
    
    let used = total - available;
    (used, total)
}

// Helper to parse "MemTotal: 1234 kB" format
fn parse_kb_value(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}
```

### Step 2.3: Create Tauri Commands

Add commands that JavaScript can call:

```rust
#[tauri::command]
fn get_system_info() -> SystemInfo {
    let hostname = fs::read_to_string("/proc/sys/kernel/hostname")
        .unwrap_or_else(|_| "Unknown".to_string())
        .trim()
        .to_string();
    
    let cpu_usage = get_cpu_usage();
    let (memory_used, memory_total) = get_memory_info();
    let (disk_used, disk_total) = get_disk_usage();
    let processes = get_top_processes();
    
    SystemInfo {
        hostname,
        cpu_usage,
        memory_used,
        memory_total,
        disk_used,
        disk_total,
        processes,
    }
}

// Get disk usage using 'df' command
fn get_disk_usage() -> (u64, u64) {
    let output = Command::new("df")
        .arg("/")
        .output()
        .expect("Failed to execute df");
    
    let output_str = String::from_utf8_lossy(&output.stdout);
    
    // Parse df output (simplified)
    for line in output_str.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4 {
            let used = parts[2].parse::<u64>().unwrap_or(0);
            let total = parts[1].parse::<u64>().unwrap_or(0);
            return (used, total);
        }
    }
    
    (0, 0)
}
```

### Step 2.4: Set Up the Tauri App

```rust
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**🤖 AI Tip:** "Help me understand how Tauri commands bridge Rust and JavaScript"

---

## 📚 Part 3: Creating the UI (15 minutes)

### Step 3.1: Build the HTML Structure

Create `ui/index.html`:

```html
<!DOCTYPE html>
<html>
<head>
    <title>System Monitor</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 20px;
        }
        
        .container {
            max-width: 1200px;
            margin: 0 auto;
        }
        
        h1 {
            text-align: center;
            margin-bottom: 30px;
            font-size: 2.5em;
            text-shadow: 2px 2px 4px rgba(0,0,0,0.3);
        }
        
        .stats-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: 20px;
            margin-bottom: 30px;
        }
        
        .stat-card {
            background: rgba(255, 255, 255, 0.1);
            backdrop-filter: blur(10px);
            border-radius: 15px;
            padding: 20px;
            border: 1px solid rgba(255, 255, 255, 0.2);
        }
        
        .stat-label {
            font-size: 0.9em;
            opacity: 0.8;
            margin-bottom: 5px;
        }
        
        .stat-value {
            font-size: 2em;
            font-weight: bold;
        }
        
        .progress-bar {
            width: 100%;
            height: 10px;
            background: rgba(255, 255, 255, 0.2);
            border-radius: 5px;
            overflow: hidden;
            margin-top: 10px;
        }
        
        .progress-fill {
            height: 100%;
            background: linear-gradient(90deg, #4CAF50, #8BC34A);
            transition: width 0.3s ease;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🖥️ System Monitor</h1>
        
        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-label">Hostname</div>
                <div class="stat-value" id="hostname">Loading...</div>
            </div>
            
            <div class="stat-card">
                <div class="stat-label">CPU Usage</div>
                <div class="stat-value" id="cpu">--</div>
                <div class="progress-bar">
                    <div class="progress-fill" id="cpu-bar"></div>
                </div>
            </div>
            
            <div class="stat-card">
                <div class="stat-label">Memory</div>
                <div class="stat-value" id="memory">--</div>
                <div class="progress-bar">
                    <div class="progress-fill" id="memory-bar"></div>
                </div>
            </div>
            
            <div class="stat-card">
                <div class="stat-label">Disk Space</div>
                <div class="stat-value" id="disk">--</div>
                <div class="progress-bar">
                    <div class="progress-fill" id="disk-bar"></div>
                </div>
            </div>
        </div>
        
        <div class="stat-card">
            <h2>Top Processes</h2>
            <div id="processes"></div>
        </div>
    </div>
    
    <script src="app.js"></script>
</body>
</html>
```

### Step 3.2: Add JavaScript to Connect to Rust

Create `ui/app.js`:

```javascript
// Get the Tauri invoke function
const invoke = window.__TAURI__.core.invoke;

// Function to format bytes to human readable
function formatBytes(bytes) {
    const sizes = ['B', 'KB', 'MB', 'GB'];
    if (bytes === 0) return '0 B';
    const i = Math.floor(Math.log(bytes) / Math.log(1024));
    return Math.round(bytes / Math.pow(1024, i) * 100) / 100 + ' ' + sizes[i];
}

// Update the UI with system info
async function updateSystemInfo() {
    try {
        // Call our Rust function
        const info = await invoke('get_system_info');
        
        // Update hostname
        document.getElementById('hostname').textContent = info.hostname;
        
        // Update CPU
        document.getElementById('cpu').textContent = `${info.cpu_usage.toFixed(1)}%`;
        document.getElementById('cpu-bar').style.width = `${info.cpu_usage}%`;
        
        // Update Memory
        const memoryPercent = (info.memory_used / info.memory_total) * 100;
        document.getElementById('memory').textContent = 
            `${formatBytes(info.memory_used)} / ${formatBytes(info.memory_total)}`;
        document.getElementById('memory-bar').style.width = `${memoryPercent}%`;
        
        // Update Disk
        const diskPercent = (info.disk_used / info.disk_total) * 100;
        document.getElementById('disk').textContent = 
            `${formatBytes(info.disk_used)} / ${formatBytes(info.disk_total)}`;
        document.getElementById('disk-bar').style.width = `${diskPercent}%`;
        
    } catch (error) {
        console.error('Failed to get system info:', error);
    }
}

// Update every 2 seconds
updateSystemInfo();
setInterval(updateSystemInfo, 2000);
```

---

## 📚 Part 4: Running and Testing (5 minutes)

### Step 4.1: Build and Run

```bash
# Development mode with hot reload
cargo tauri dev

# Build for production
cargo tauri build
```

### Step 4.2: Debugging Tips

If data isn't showing:
1. Press F12 to open Developer Tools
2. Check Console for errors
3. Verify `window.__TAURI__` exists
4. Check Network tab for command calls

**🤖 AI Debug Prompt:**
```
"My Tauri app shows the UI but no data. Console shows: [error].
How do I fix the JavaScript to Rust connection?"
```

---

## 🎯 Challenges & Extensions

### 🥉 Bronze Challenge: Add Color Coding
Make the progress bars change color based on usage:
- Green: < 50%
- Yellow: 50-80%
- Red: > 80%

### 🥈 Silver Challenge: Add Network Stats
Show real-time network upload/download speeds:
- Read from `/proc/net/dev`
- Calculate bytes per second
- Display with charts

### 🥇 Gold Challenge: Process Management
Add ability to kill processes:
- Click on a process to select
- Add "End Process" button
- Implement safe process termination

---

## 🤖 AI Learning Prompts

### Understanding System APIs:
```
"Explain how Linux exposes system information through /proc filesystem
and how Rust can read it safely"
```

### Improving Performance:
```
"How can I optimize this Rust system monitor to use less CPU
while updating every second?"
```

### Adding Features:
```
"Help me add GPU monitoring to this Tauri system monitor.
Current code: [paste]. What crates and system APIs do I need?"
```

---

## 🐛 Common Issues & Solutions

### Issue: "Cannot find /proc/meminfo"
**Solution:** You're on macOS/Windows. Use the `sysinfo` crate for cross-platform:
```rust
use sysinfo::{System, SystemExt};
let mut sys = System::new_all();
sys.refresh_all();
```

### Issue: "window.__TAURI__ is undefined"
**Solution:** Update your Tauri version and check tauri.conf.json:
```json
{
  "build": {
    "withGlobalTauri": true
  }
}
```

### Issue: "Permission denied reading processes"
**Solution:** Some process info requires elevated permissions. Handle errors gracefully:
```rust
match fs::read_to_string(path) {
    Ok(content) => content,
    Err(_) => "Permission Denied".to_string(),
}
```

---

## 🚀 Next Steps

### Related Projects to Try:
1. **Task Manager:** Extend this to kill processes
2. **Performance Logger:** Save stats to database
3. **Remote Monitor:** Add network monitoring capabilities

### Concepts to Explore:
- Cross-platform system APIs
- Real-time data visualization
- WebSocket connections
- System tray applications

### Join the Community:
- Share your version in Discord
- Get feedback on your extensions
- Help others debug their monitors

---

## 📚 Resources

- [Tauri Documentation](https://tauri.app/v2/guides/)
- [Linux /proc Filesystem](https://www.kernel.org/doc/html/latest/filesystems/proc.html)
- [Rust sysinfo Crate](https://docs.rs/sysinfo/latest/sysinfo/)
- [NEXUS Discord Community](https://discord.gg/nexus-rust)

---

**Congratulations! 🎉** You've built a professional system monitor desktop application!

Share your creation: #NexusSystemMonitor

---

**Powered by NEXUS** | *Engineering Excellence Through Education*