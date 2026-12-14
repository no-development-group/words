use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage(&args[0]);
        process::exit(1);
    }

    let mut exit_code = 0;
    for file_path in &args[1..] {
        match analyze_file(file_path) {
            Ok(stats) => print_stats(file_path, &stats),
            Err(e) => {
                eprintln!("words: {}: {}", file_path, e);
                exit_code = 1;
            }
        }
    }
    process::exit(exit_code);
}

fn print_usage(program: &str) {
    eprintln!("Usage: {} <file> [file...]", program);
    eprintln!("Example: words README.md");
    eprintln!("         words file.txt docs/guide.md");
}

struct Stats {
    lines: usize,
    words: usize,
    chars: usize,
    bytes: u64,
}

fn analyze_file(path_str: &str) -> Result<Stats, Box<dyn std::error::Error>> {
    let path = Path::new(path_str);

    if !path.exists() {
        return Err("No such file or directory".into());
    }
    if !path.is_file() {
        return Err("Is a directory".into());
    }

    let bytes = fs::metadata(path)?.len();
    let content = fs::read_to_string(path)?;

    let lines = if content.is_empty() {
        0
    } else {
        content.lines().count()
    };

    let words = content.split_whitespace().count();
    let chars = content.chars().count();

    Ok(Stats {
        lines,
        words,
        chars,
        bytes,
    })
}

fn print_stats(filename: &str, stats: &Stats) {
    let avg_bytes_per_char = if stats.chars > 0 {
        stats.bytes as f64 / stats.chars as f64
    } else {
        0.0
    };
    let avg_bits_per_char = avg_bytes_per_char * 8.0;
    let size_mib = stats.bytes as f64 / 1_048_576.0;
    let size_mb = stats.bytes as f64 / 1_000_000.0;

    println!("File: {}", filename);
    println!("{:>22}  {}", "Lines:", stats.lines);
    println!("{:>22}  {}", "Words:", stats.words);
    println!("{:>22}  {}", "Characters:", stats.chars);
    println!("{:>22}  {} bytes", "File size:", stats.bytes);
    println!(
        "{:>22}  {:.4} MiB ({:.4} MB)",
        "File size:", size_mib, size_mb
    );
    println!("{:>22}  {:.4}", "Avg bytes/char:", avg_bytes_per_char);
    println!("{:>22}  {:.4}", "Avg bits/char:", avg_bits_per_char);
    println!();
}