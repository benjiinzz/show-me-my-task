use crate::parser::parse_daily;
use crate::scheduler::{ScheduleBlock, get_active_block, next_if_no_current};
use clap::{Parser, Subcommand};
use std::fs;
use std::thread::sleep;
use std::time::Duration;

mod notifier;
mod parser;
mod scheduler;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    commands: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Next,
}

fn main() {
    let list = parse_daily().unwrap_or_default();
    let cli = Cli::parse();

    match &cli.commands {
        Some(Commands::Status) => match get_active_block(&list) {
            Some(active_block) => {
                println!(
                    "Current task: {}\n until {}",
                    active_block.name, active_block.end
                );
            }
            None => println!("Current task: None"),
        },
        Some(Commands::Next) => match get_active_block(&list) {
            Some(active_block) => {
                let index = list
                    .iter()
                    .position(|b| b.name == active_block.name)
                    .unwrap();
                if index + 1 < list.len() {
                    let next_block = &list[index + 1];
                    println!(
                        "Next task: {}\nFrom {}\nUntil {}",
                        next_block.name, next_block.start, next_block.end
                    );
                } else {
                    println!("This is the last task for today");
                }
            }
            None => match next_if_no_current(&list) {
                Some(next_block) => {
                    println!(
                        "Next task: {}\nFrom {}\nUntil {}",
                        next_block.name, next_block.start, next_block.end
                    );
                }
                None => {
                    println!("Couldn't find any tasks for today")
                }
            },
        },
        None => run_daemon(&list),
    }
}

fn run_daemon(list: &Vec<ScheduleBlock>) {
    let mut last_block: String = String::from("none");
    loop {
        match get_active_block(list) {
            Some(active_block) => {
                if active_block.name != last_block {
                    fs::write(
                        "/tmp/scheduler-block",
                        format!("{} until {}", active_block.name, active_block.end),
                    )
                    .unwrap();
                    last_block = active_block.name.clone();
                    notifier::notifier(active_block).ok();
                }
            }

            None => {
                if last_block != "none" {
                    fs::write("/tmp/scheduler-block", "no current block").unwrap();
                    last_block = String::from("none");
                }
            }
        }
        sleep(Duration::from_secs(30));
    }
}
