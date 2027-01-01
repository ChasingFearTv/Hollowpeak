//! Does the program always end? Starts itself many times with threads that take and give back memory without a pause, and ends in the middle of it.
//! `cargo run --release --example exit` uses rt::quit, `... exit plain` what Rust does by itself.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[global_allocator]
static HEAP: rt::heap::Heap = rt::heap::Heap;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let plain = a.iter().any(|s| s == "plain");
    if a.iter().any(|s| s == "child") {
        for _ in 0..12 {
            std::thread::spawn(|| loop {
                // more than a thread keeps at hand, so that the shelves are always in use
                let v: Vec<Box<[u8; 1500]>> = (0..200).map(|i| Box::new([i as u8; 1500])).collect();
                std::hint::black_box(&v);
            });
        }
        std::thread::sleep(Duration::from_millis(15));
        let held: Vec<Box<[u8; 1500]>> = (0..5).map(|_| Box::new([0; 1500])).collect();
        drop(held);
        if plain { std::process::exit(7) } else { rt::quit(7) }
    }
    let (mut stuck, mut wrong, n) = (0, 0, 300);
    for _ in 0..n {
        let mut c = Command::new(std::env::current_exe().unwrap()).args(["child", if plain { "plain" } else { "quit" }]).stdout(Stdio::null()).spawn().unwrap();
        let from = Instant::now();
        loop {
            match c.try_wait().unwrap() {
                Some(s) => break wrong += (s.code() != Some(7)) as i32,
                None if from.elapsed() > Duration::from_millis(1500) => {
                    stuck += 1;
                    let _ = c.kill();
                    break;
                }
                None => std::thread::sleep(Duration::from_millis(2)),
            }
        }
        if stuck > 9 { break }
    }
    println!("{}: {stuck} stuck, {wrong} with a wrong result, of at most {n} starts", if plain { "plain exit" } else { "rt::quit" });
    std::process::exit((stuck + wrong > 0) as i32)
}
