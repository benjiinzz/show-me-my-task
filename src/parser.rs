use crate::scheduler::ScheduleBlock;
use chrono::{Local, NaiveTime};
use std::error::Error;
use std::path;
use std::{env, fs};

pub fn parse_daily() -> Result<Vec<ScheduleBlock>, Box<dyn Error>> {
    let home: path::PathBuf = env::home_dir().unwrap();
    let todays_path = home
        .join("Notes/")
        .join("Notes/")
        .join("Journal/")
        .join(Local::now().date_naive().format("%Y-%m-%d").to_string() + ".md");
    let file_string = fs::read_to_string(todays_path)?;
    let mut in_schedule = false;
    let mut list: Vec<ScheduleBlock> = Vec::new();
    for line in file_string.lines() {
        if line.trim().starts_with("## Schedule") {
            in_schedule = true;
            continue;
        }
        if in_schedule && line.trim().starts_with("-") {
            let trimmed_line = line.trim_start_matches("- ");
            if let Some((time, name)) = trimmed_line.split_once(" - ") {
                let parsed_time = NaiveTime::parse_from_str(time, "%H:%M").unwrap();
                if let Some(last_block) = list.last_mut() {
                    last_block.end = parsed_time;
                }
                list.push(ScheduleBlock {
                    name: String::from(name),
                    start: parsed_time,
                    end: NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
                })
            };
        }
    }
    Ok(list)
}
