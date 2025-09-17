# 🖥️ NEXUS System Monitor

**Real-time system monitoring desktop application built with Rust + Tauri**

![NEXUS System Monitor](./assets/screenshot.png)

---

## 📋 Project Overview

**Category:** Desktop Applications  
**Difficulty:** ⭐⭐⭐ Intermediate  
**Time to Complete:** 30-45 minutes  
**Learning Focus:** Tauri GUI, System Programming, Real-time Data

### What You'll Build

A professional-grade system monitoring application that displays:
- ✅ Real hostname and system information
- ✅ Live memory usage with visual progress bars
- ✅ CPU information and load averages
- ✅ Disk space utilization
- ✅ Running processes with CPU/memory stats
- ✅ Performance metrics (temperature, network I/O)
- ✅ Version management with update checking
- ✅ Data export and reporting features

### What You'll Learn

- **Tauri Desktop Development** - Building cross-platform GUI apps
- **System Programming** - Reading `/proc` files and system commands
- **Real-time Updates** - Automatic data refresh and live monitoring
- **Modern UI/UX** - Native-looking interfaces with web technologies
- **Error Handling** - Robust error management in system applications
- **Performance** - Efficient data collection and display
- **Architecture** - Clean separation of frontend and backend logic

---

## 🚀 Quick Start

### Prerequisites

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Tauri CLI
cargo install tauri-cli@^2.0

# Linux: Install system dependencies
sudo apt install webkit2gtk-4.1-dev libayatana-appindicator3-dev
```

### Build and Run

```bash
# Clone the NEXUS Learning Hub
git clone https://github.com/nexus/rust-learning-hub
cd rust-learning-hub/02-desktop-apps/system-monitor

# Build and run the application
cargo tauri dev

# Or build for production
cargo tauri build
```

**That's it!** The system monitor will launch and immediately start displaying real data from your system.

---

## 🏗️ Architecture

### Backend (Rust)

```
src/
├── main.rs           # Application entry point and Tauri setup
├── system/           # System information collection
├── processes/        # Process monitoring
├── performance/      # Performance metrics
└── version/          # Update checking and version management
```

**Key Rust Concepts Demonstrated:**
- **Ownership & Borrowing** - Safe memory management for system data
- **Error Handling** - Graceful failure with `Result<T, E>` patterns  
- **Traits & Generics** - Extensible plugin architecture
- **Concurrency** - Background data collection without blocking UI
- **FFI & System Calls** - Interfacing with operating system APIs

### Frontend (HTML/CSS/JavaScript)

```
ui/
├── index.html        # Main application interface
├── styles/           # Native-looking CSS styling
└── assets/           # Icons, images, and static resources
```

**Modern Web Technologies:**
- **Responsive Design** - Adapts to different window sizes
- **CSS Custom Properties** - Maintainable theming system
- **ES6 Modules** - Clean JavaScript architecture
- **Native UI Patterns** - OS-appropriate visual design

---

## 🎓 Educational Journey

### Step 1: Understanding the Basics (10 minutes)
- Explore the project structure
- Understand Tauri's architecture
- Run the application and see it working

### Step 2: Backend Deep Dive (15 minutes)
- Study system information collection in `src/main.rs`
- Learn about reading `/proc` files and system commands
- Understand error handling patterns

### Step 3: Frontend Integration (10 minutes)  
- Examine how JavaScript calls Rust functions
- Study the Tauri invoke system
- Learn about real-time data updates

### Step 4: Customization Challenges (10+ minutes)
- Add new system metrics
- Customize the visual design
- Implement additional features

---

## 🧪 Hands-On Exercises

### Beginner Challenges
1. **Add Network Information** - Display network interface details
2. **Custom Themes** - Create dark/light mode toggle
3. **System Alerts** - Show warnings for high resource usage

### Intermediate Challenges
1. **Process Filtering** - Add search and filter capabilities
2. **Historical Data** - Store and display usage trends
3. **Configuration** - User preferences and settings

### Advanced Challenges
1. **Plugin System** - Add extensible monitoring modules
2. **Remote Monitoring** - Monitor multiple systems
3. **Performance Optimization** - Minimize resource usage

---

## 🔧 Technical Details

### System Requirements
- **Operating System:** Linux, macOS, Windows
- **Rust Version:** 1.85+
- **Memory:** 50MB runtime usage
- **Disk Space:** 20MB application bundle

### Dependencies
```toml
[dependencies]
tauri = "2.0"                    # Desktop application framework
serde = { version = "1", features = ["derive"] }  # Data serialization
anyhow = "1.0"                   # Error handling
tracing = "0.1"                  # Logging and diagnostics
```

### Performance Characteristics
- **Startup Time:** < 500ms cold start
- **Memory Usage:** ~20MB baseline, scales with data
- **CPU Impact:** < 1% when idle, < 5% during active monitoring
- **Update Frequency:** 2-second refresh cycle (configurable)

---

## 📊 Features In Detail

### Real-time System Information
- **Hostname Detection** - Multiple fallback methods for reliability
- **Platform Details** - Architecture and OS version
- **Uptime Tracking** - System runtime with human-readable formatting
- **Environment Variables** - Count and optionally display values

### Memory Monitoring  
- **Total/Used/Available** - Precise memory accounting
- **Visual Progress Bars** - Color-coded based on usage levels
- **Percentage Calculations** - Easy-to-understand usage metrics
- **Automatic Updates** - Live data without manual refresh

### Process Management
- **Top Processes** - CPU and memory usage leaders
- **Process Details** - PID, name, state, resource consumption
- **Real-time Updates** - Live process list with automatic sorting
- **Interactive Controls** - Refresh and filtering options

### Performance Metrics
- **CPU Temperature** - Hardware monitoring (when available)
- **Load Averages** - 1, 5, and 15-minute system load
- **Network Statistics** - Bytes received/transmitted
- **Disk I/O** - Read/write activity monitoring

---

## 🎯 Learning Outcomes

After completing this project, you'll understand:

### Rust Systems Programming
- Reading and parsing system files (`/proc/*`)
- Executing system commands safely
- Handling platform differences gracefully
- Managing resources efficiently

### Desktop Application Development
- Tauri architecture and concepts
- Frontend-backend communication
- Real-time data synchronization
- Native UI/UX principles

### Software Engineering
- Error handling strategies
- Code organization and modularity
- Documentation and testing
- Performance considerations

### Professional Development
- Project structure and conventions
- Dependency management
- Build and deployment processes
- Version control best practices

---

## 🔄 What's Next?

### Immediate Extensions
- [ ] **Network Monitor** - Detailed network interface statistics
- [ ] **Disk Analyzer** - Visual disk space breakdown
- [ ] **Service Monitor** - System service status and control
- [ ] **Log Viewer** - Real-time log file monitoring

### Advanced Projects
- [ ] **Multi-System Dashboard** - Monitor multiple machines
- [ ] **Alert System** - Notifications for threshold breaches
- [ ] **Historical Analytics** - Trend analysis and reporting
- [ ] **Mobile App** - Companion mobile monitoring app

### Learning Path Progression
- **Next Project:** [Web API Monitor](../web-api-monitor/) - RESTful service monitoring
- **Advanced Track:** [Performance Profiler](../../05-advanced/performance-profiler/) - Deep system analysis
- **Plugin Development:** [Custom Monitors](../../06-plugin-systems/monitor-plugins/) - Extensible monitoring

---

## 🤝 Contributing

Found a bug? Have an improvement idea? Contributions are welcome!

1. **Fork the repository**
2. **Create a feature branch**
3. **Add your improvements** 
4. **Write tests** (if applicable)
5. **Submit a pull request**

### Contribution Ideas
- Additional system metrics
- Support for more operating systems  
- UI/UX improvements
- Performance optimizations
- Documentation enhancements

---

## 📚 Additional Resources

### Rust Documentation
- [The Rust Book](https://doc.rust-lang.org/book/) - Complete Rust guide
- [Tauri Documentation](https://tauri.app/) - Desktop app framework
- [System Programming in Rust](https://doc.rust-lang.org/stable/std/os/) - OS interface

### Project-Specific Learning
- [Linux /proc Filesystem](https://tldp.org/LDP/Linux-Filesystem-Hierarchy/html/proc.html)
- [Cross-Platform Development](https://tauri.app/v1/guides/building/cross-platform)
- [JavaScript-Rust Communication](https://tauri.app/v1/guides/features/command)

---

**🎉 Congratulations!** You've built a professional system monitoring application with Rust and Tauri. This project demonstrates real-world systems programming while creating a genuinely useful tool.

**What did you think?** Share your experience, screenshots, and improvements with the NEXUS community!

---

**Powered by NEXUS** | *Engineering Excellence Through Education*

**Project Metadata:**
- **Category:** Desktop Applications
- **Technologies:** Rust, Tauri, HTML/CSS/JS
- **Learning Level:** Intermediate
- **Prerequisites:** Basic Rust knowledge
- **Completion Time:** 30-45 minutes
- **Real-World Application:** ✅ Production Ready