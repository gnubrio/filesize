#[derive(Clone, Eq, PartialEq)]
struct Entry {
    path: std::path::PathBuf,
    size: u64,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.size.cmp(&other.size)
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: program <path> [count] [mode]");
        std::process::exit(1);
    }

    let file_path: &String = &args[1];
    let max_results = args.get(2).cloned().unwrap_or_else(|| "50".to_string());
    let look_for_mode = args.get(3).cloned().unwrap_or_else(|| "f".to_string());

    if !std::path::Path::new(file_path).exists() {
        println!("File path provided does not exist");
        std::process::exit(1);
    }

    let max_results: u32 = match max_results.parse() {
        Ok(0) => std::process::exit(0),
        Ok(v) => v,
        Err(_) => {
            println!("Invalid count");
            std::process::exit(1);
        }
    };

    let mut largest_entries: std::collections::BinaryHeap<std::cmp::Reverse<Entry>> =
        std::collections::BinaryHeap::with_capacity(max_results as usize);

    for entry in walkdir::WalkDir::new(file_path) {
        match &entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        if entry.as_ref().unwrap().file_type().is_file() && look_for_mode == "f" {
            let path: std::path::PathBuf = std::path::PathBuf::from(entry.as_ref().unwrap().path());
            let size: u64 = match path.metadata() {
                Ok(m) => m.len(),
                Err(_) => continue,
            };
            let new_entry: Entry = Entry { path, size };

            if largest_entries.len() < max_results as usize {
                largest_entries.push(std::cmp::Reverse(new_entry));
            } else if Some(&std::cmp::Reverse(new_entry.clone())) < largest_entries.peek() {
                largest_entries.pop();
                largest_entries.push(std::cmp::Reverse(new_entry.clone()));
            }
        } else if entry.as_ref().unwrap().file_type().is_dir() && look_for_mode == "d" {
            let path: std::path::PathBuf = std::path::PathBuf::from(entry.as_ref().unwrap().path());
            let mut size: u64 = 0;
            for sub_entry in walkdir::WalkDir::new(path.clone()) {
                match &sub_entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                if sub_entry.as_ref().unwrap().file_type().is_file() {
                    let metadata: u64 = match sub_entry.as_ref().unwrap().metadata() {
                        Ok(m) => m.len(),
                        Err(_) => continue,
                    };
                    size += metadata;
                }
            }
            let new_entry: Entry = Entry { path, size };

            if largest_entries.len() < max_results as usize {
                largest_entries.push(std::cmp::Reverse(new_entry));
            } else if Some(&std::cmp::Reverse(new_entry.clone())) < largest_entries.peek() {
                largest_entries.pop();
                largest_entries.push(std::cmp::Reverse(new_entry.clone()));
            }
        }
    }

    let sorted: Vec<std::cmp::Reverse<Entry>> = largest_entries.into_sorted_vec();
    for entry in sorted {
        println!("{} | {}", format_size(entry.0.size), entry.0.path.display());
    }
}

fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.2} {}", size, UNITS[unit])
}
