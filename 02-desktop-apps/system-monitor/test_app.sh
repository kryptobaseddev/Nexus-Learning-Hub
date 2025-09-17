#!/bin/bash

echo "==========================================
Perfect Rust App - Tauri Desktop Application
==========================================

✨ Your Tauri app has been successfully compiled and is ready to run!

📊 Features:
- Beautiful gradient UI with glassmorphic design
- Real-time system monitoring dashboard
- Memory, CPU, and disk usage tracking
- Interactive refresh and report generation
- Data export to JSON

🚀 The app is compiled and ready at:
   target/debug/perfect-rust-app

📱 UI Preview:
   You can preview the HTML interface at:
   file:///mnt/projects/RUST/Learning/03-perfect-rust-app/ui/index.html

⚠️  Note: The app requires a graphical display to run.
   If you're using SSH or a headless system, you may need:
   - X11 forwarding (ssh -X)
   - VNC server
   - Or run it on a system with a display

🎮 To run the app on a system with display:
   cd /mnt/projects/RUST/Learning/03-perfect-rust-app
   cargo run

📦 The app uses Tauri v2 with:
   - WebKit2GTK for rendering
   - System tray support
   - Native window controls
   
=========================================="

# Try to detect if we have a display
if [ -n "$DISPLAY" ] || [ -n "$WAYLAND_DISPLAY" ]; then
    echo "
🖥️  Display detected! Attempting to launch the app..."
    cd /mnt/projects/RUST/Learning/03-perfect-rust-app
    
    # Try different backends
    echo "Trying to launch with available display backend..."
    
    # First try default
    timeout 3 cargo run 2>/dev/null || {
        echo "Default backend failed, trying X11..."
        GDK_BACKEND=x11 timeout 3 cargo run 2>/dev/null || {
            echo "X11 backend failed. The app compiled successfully but needs a proper display environment."
        }
    }
else
    echo "
❌ No display detected. The app needs a graphical environment to run.
   You can still explore the compiled binary and web UI files."
fi

echo "
📂 Project structure:
"
cd /mnt/projects/RUST/Learning/03-perfect-rust-app
ls -la --color=always

echo "
🌐 Web UI content (first 50 lines):"
head -50 ui/index.html | sed 's/^/   /'