# 📁 File Organizer - Your First Rust Tool (8 minutes)

**Build a Tool That Sorts Your Downloads Folder Automatically**

---

## Overview

📦 **Project:** Automatic File Organizer  
⏱️ **Time:** 8 minutes  
🎯 **You'll Learn:** File I/O, pattern matching, error handling  
🛠️ **You'll Build:** A tool that sorts files by type into folders  
📋 **Prerequisites:** None! Perfect first project  
🤖 **AI-Friendly:** ✅ Each step has AI prompts

---

## ⚡ Instant Gratification (30 seconds)

See it work immediately:

```bash
# Create a test directory with mixed files
mkdir messy_folder
cd messy_folder
touch photo.jpg document.pdf music.mp3 video.mp4 data.csv

# Run our organizer (we'll build this!)
cargo run -- .

# See the magic - files are now sorted into folders!
ls
# Output: Images/ Documents/ Audio/ Videos/ Data/
```

---

## 🎯 The Problem We're Solving

Your Downloads folder is a mess. PDFs mixed with images, videos scattered everywhere. You waste time hunting for files.

**Our solution:** A Rust program that automatically sorts files into organized folders by type.

Before:
```
Downloads/
  ├── vacation.jpg
  ├── invoice.pdf
  ├── song.mp3
  ├── report.docx
  └── video.mp4
```

After:
```
Downloads/
  ├── Images/
  │   └── vacation.jpg
  ├── Documents/
  │   ├── invoice.pdf
  │   └── report.docx
  ├── Audio/
  │   └── song.mp3
  └── Videos/
      └── video.mp4
```

---

## 📝 Step-by-Step Building

### Step 1: Create Your Project (1 minute)

```bash
cargo new file_organizer
cd file_organizer
```

### Step 2: Simple File Lister (2 minutes)

Start with something that works immediately:

```rust
// src/main.rs
use std::fs;

fn main() {
    // Read current directory
    let paths = fs::read_dir(".").unwrap();
    
    // Print each file
    for path in paths {
        let entry = path.unwrap();
        println!("Found: {}", entry.path().display());
    }
}
```

**Run it:**
```bash
cargo run
```

✅ **You just listed files with Rust!**

### Step 3: Detect File Types (2 minutes)

Now let's identify what type each file is:

```rust
use std::fs;
use std::path::Path;

fn get_file_category(file_path: &Path) -> &str {
    match file_path.extension().and_then(|s| s.to_str()) {
        Some("jpg") | Some("jpeg") | Some("png") | Some("gif") => "Images",
        Some("pdf") | Some("doc") | Some("docx") | Some("txt") => "Documents",
        Some("mp3") | Some("wav") | Some("flac") => "Audio",
        Some("mp4") | Some("avi") | Some("mkv") => "Videos",
        Some("zip") | Some("rar") | Some("7z") => "Archives",
        _ => "Other",
    }
}

fn main() {
    let paths = fs::read_dir(".").unwrap();
    
    for path in paths {
        let entry = path.unwrap();
        let file_path = entry.path();
        
        if file_path.is_file() {
            let category = get_file_category(&file_path);
            println!("{} -> {}", file_path.display(), category);
        }
    }
}
```

**Run it:**
```bash
cargo run
```

✅ **Your program now identifies file types!**

### Step 4: Create Folders and Move Files (3 minutes)

The final step - actually organize the files:

```rust
use std::fs;
use std::path::Path;

fn get_file_category(file_path: &Path) -> &str {
    match file_path.extension().and_then(|s| s.to_str()) {
        Some("jpg") | Some("jpeg") | Some("png") | Some("gif") => "Images",
        Some("pdf") | Some("doc") | Some("docx") | Some("txt") => "Documents",  
        Some("mp3") | Some("wav") | Some("flac") => "Audio",
        Some("mp4") | Some("avi") | Some("mkv") => "Videos",
        Some("zip") | Some("rar") | Some("7z") => "Archives",
        _ => "Other",
    }
}

fn organize_files(dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    let paths = fs::read_dir(dir)?;
    let mut moved_count = 0;
    
    for path in paths {
        let entry = path?;
        let file_path = entry.path();
        
        // Skip if it's a directory
        if !file_path.is_file() {
            continue;
        }
        
        // Get category and create folder
        let category = get_file_category(&file_path);
        let category_path = Path::new(dir).join(category);
        
        // Create category folder if it doesn't exist
        if !category_path.exists() {
            fs::create_dir(&category_path)?;
            println!("📁 Created folder: {}", category);
        }
        
        // Move file to category folder
        let file_name = file_path.file_name().unwrap();
        let new_path = category_path.join(file_name);
        fs::rename(&file_path, &new_path)?;
        
        println!("✓ Moved {} to {}/", file_name.to_string_lossy(), category);
        moved_count += 1;
    }
    
    println!("\n🎉 Organized {} files!", moved_count);
    Ok(())
}

fn main() {
    // Get directory from command line or use current directory
    let args: Vec<String> = std::env::args().collect();
    let dir = if args.len() > 1 { &args[1] } else { "." };
    
    println!("🔍 Organizing files in: {}\n", dir);
    
    match organize_files(dir) {
        Ok(_) => println!("✅ Organization complete!"),
        Err(e) => eprintln!("❌ Error: {}", e),
    }
}
```

---

## 🎉 You Did It!

You just built a real, useful tool in Rust! Test it:

```bash
# Create test files
touch test.jpg test.pdf test.mp3

# Run your organizer
cargo run

# Check the results
ls -la
```

---

## 🤖 AI Learning Prompts

### Understanding the Code:
```
"Explain what Path and extension() do in this Rust file organizer"
```

### Adding Features:
```
"How can I add .xlsx and .csv files to a 'Spreadsheets' category?"
```

### Error Handling:
```
"What errors could occur in fs::rename and how should I handle them?"
```

---

## 🏆 Challenges

### 🥉 Bronze: Add More File Types
Add categories for:
- Spreadsheets (xlsx, csv)
- Code (rs, py, js)
- Data (json, xml, yaml)

### 🥈 Silver: Add Undo Feature
- Keep a log of moves
- Add --undo flag to reverse the organization

### 🥇 Gold: Smart Organization
- Organize by date (Year/Month folders)
- Detect duplicate files
- Add --dry-run to preview without moving

---

## 🚀 Make It Yours

### Ideas to Extend:
1. **Watch Mode:** Automatically organize new files as they appear
2. **Custom Rules:** Config file for personal organization preferences  
3. **GUI Version:** Add drag-and-drop with Tauri
4. **Cloud Backup:** Copy to cloud storage while organizing

### Real-World Uses:
- Clean up Downloads folder daily
- Organize photo collections
- Sort project assets
- Archive old files

---

## 🐛 Common Issues

### "Permission Denied"
Some files might be in use. Add error handling:
```rust
match fs::rename(&file_path, &new_path) {
    Ok(_) => println!("✓ Moved {}", file_name.to_string_lossy()),
    Err(_) => println!("⚠ Skipped {} (in use)", file_name.to_string_lossy()),
}
```

### Files Disappear
They're in subfolders! Check with:
```bash
find . -name "yourfile.txt"
```

---

## 📚 What You Learned

✅ **Reading directories** with `fs::read_dir()`  
✅ **Pattern matching** with `match` expressions  
✅ **Error handling** with `Result` and `?`  
✅ **Path manipulation** with `Path` and `PathBuf`  
✅ **Command-line arguments** with `std::env::args()`  

---

## 🎯 Next Projects

Ready for more? Try:
1. **Duplicate Finder** - Find and remove duplicate files
2. **Bulk Renamer** - Rename files with patterns
3. **Backup Tool** - Automated backups with compression

---

**Share Your Version!** Post your improvements with #NexusFileOrganizer

---

**Powered by NEXUS** | *Engineering Excellence Through Education*