# System Monitor App - CRITICAL SESSION PLAN

## STARTING PROMPT FOR NEXT SESSION:
```
I need to fix a Tauri app that's 99% complete but has a JavaScript API connection issue. The app window opens with beautiful native UI but shows NO SYSTEM DATA (all fields show "--" or "Loading..."). 

IMPORTANT: We had this WORKING in a previous session, so we know it CAN work. The issue occurred when we updated the UI to look more native.

Location: /mnt/projects/RUST/Learning/03-perfect-rust-app/

IMMEDIATELY:
1. Use WebSearch to find "Tauri v2 JavaScript API 2025 invoke function"
2. Use Context7 with "/tauri-apps/tauri" to get current v2 API syntax
3. Launch the app: `cd /mnt/projects/RUST/Learning/03-perfect-rust-app && WEBKIT_DISABLE_COMPOSITING_MODE=1 ./target/debug/perfect-rust-app`
4. Debug the JavaScript → Rust connection

The Rust backend is confirmed working (reads real system data). The issue is purely the JS invoke API.
```

## CRITICAL DEBUGGING STEPS

### 1. FIRST - Use Context7 & WebSearch
- **WebSearch:** "Tauri 2.0 JavaScript invoke API window.__TAURI_INVOKE__ 2025"
- **Context7:** Get latest `/tauri-apps/tauri` docs for v2 API syntax
- **Check:** How Tauri v2 exposes the invoke function to JavaScript

### 2. Launch & Debug Process
```bash
cd /mnt/projects/RUST/Learning/03-perfect-rust-app
WEBKIT_DISABLE_COMPOSITING_MODE=1 ./target/debug/perfect-rust-app
```
Then F12 → Console → Check for:
- Does `window.__TAURI_INVOKE__` exist?
- What IS available in `window.__TAURI__`?
- Any JavaScript errors on load?

### 3. Known Working State vs Current
**WORKING BEFORE:** Simple HTML with direct `window.__TAURI_INVOKE__` call
**BROKEN NOW:** After UI redesign, same API call pattern but no data

### 4. Files to Fix
- `ui/index.html` (lines 420-421): Currently uses `const invoke = window.__TAURI_INVOKE__;`
- May need different API path based on 2025 Tauri v2 docs

### 5. Key File Locations
```
/mnt/projects/RUST/Learning/03-perfect-rust-app/
├── src/main.rs (✅ WORKING - reads real system data)
├── ui/index.html (❌ BROKEN - JS API connection)
├── tauri.conf.json (may need CSP/permissions update)
└── Cargo.toml (Tauri v2 dependencies)
```

## CONTEXT FROM PREVIOUS WORK
- ✅ App compiles perfectly
- ✅ Rust backend reads real Linux system data (/proc files, df command)
- ✅ Native UI design looks professional
- ✅ NO mock data anywhere in code
- ❌ JavaScript can't call Rust functions via Tauri invoke

## SUCCESS CRITERIA
App should display REAL data:
- Actual hostname (not "test-host" or "--")
- Real memory usage from /proc/meminfo  
- Actual CPU info from /proc/cpuinfo
- Real disk usage from df command
- Working Generate Report & Export buttons

## BACKUP PLAN
If Context7/WebSearch don't solve it:
1. Revert to the exact working HTML from before UI changes
2. Gradually re-add native styling without breaking API
3. Consider CSP/permissions in tauri.conf.json