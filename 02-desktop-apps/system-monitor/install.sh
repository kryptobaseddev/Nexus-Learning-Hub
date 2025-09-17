#!/bin/bash

echo "========================================="
echo "System Monitor - Installation Script"
echo "========================================="

APP_DIR="/mnt/projects/RUST/Learning/03-perfect-rust-app"
INSTALL_DIR="$HOME/.local/share/system-monitor"
BIN_DIR="$HOME/.local/bin"
DESKTOP_DIR="$HOME/.local/share/applications"

# Create directories
mkdir -p "$INSTALL_DIR"
mkdir -p "$BIN_DIR"
mkdir -p "$DESKTOP_DIR"

echo "📦 Building application..."
cd "$APP_DIR"

# Check if debug build exists, use it for now
if [ -f "$APP_DIR/target/debug/perfect-rust-app" ]; then
    echo "✅ Using existing debug build"
    cp "$APP_DIR/target/debug/perfect-rust-app" "$INSTALL_DIR/system-monitor"
else
    echo "⚠️  No build found. Please run: cargo build"
    exit 1
fi

# Copy UI files
echo "📋 Copying UI files..."
cp -r "$APP_DIR/ui" "$INSTALL_DIR/"

# Copy icon
echo "🎨 Copying icon..."
cp -r "$APP_DIR/icons" "$INSTALL_DIR/"

# Create launcher script
echo "🚀 Creating launcher..."
cat > "$BIN_DIR/system-monitor" << 'EOF'
#!/bin/bash
export WEBKIT_DISABLE_COMPOSITING_MODE=1
cd "$HOME/.local/share/system-monitor"
exec ./system-monitor "$@"
EOF

chmod +x "$BIN_DIR/system-monitor"
chmod +x "$INSTALL_DIR/system-monitor"

# Install desktop entry
echo "🖥️ Installing desktop entry..."
cat > "$DESKTOP_DIR/system-monitor.desktop" << EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=System Monitor
Comment=Monitor system resources and performance
Exec=$BIN_DIR/system-monitor
Icon=$INSTALL_DIR/icons/icon.png
Terminal=false
Categories=System;Monitor;Utility;
Keywords=system;monitor;resources;cpu;memory;disk;performance;
StartupNotify=true
StartupWMClass=system-monitor
EOF

# Update desktop database
if command -v update-desktop-database &> /dev/null; then
    update-desktop-database "$DESKTOP_DIR"
fi

echo ""
echo "✅ Installation complete!"
echo ""
echo "You can now:"
echo "1. Run from terminal: system-monitor"
echo "2. Find it in GNOME Applications menu"
echo "3. Launch directly: $BIN_DIR/system-monitor"
echo ""
echo "To uninstall:"
echo "rm -rf $INSTALL_DIR"
echo "rm $BIN_DIR/system-monitor"
echo "rm $DESKTOP_DIR/system-monitor.desktop"