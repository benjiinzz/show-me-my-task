use chrono::Local;
use chrono::NaiveTime;

pub struct ScheduleBlock {
    pub name: String,
    pub start: NaiveTime,
    pub end: NaiveTime,
}

pub fn get_active_block(list: &[ScheduleBlock]) -> Option<&ScheduleBlock> {
    let current_time: NaiveTime = Local::now().time();
    for block in list.iter() {
        if (current_time > block.start) && (current_time < block.end) {
            return Some(block);
        }
    }
    None
}

pub fn next_if_no_current(list: &[ScheduleBlock]) -> Option<&ScheduleBlock> {
    let current_time: NaiveTime = Local::now().time();
    for block in list.iter() {
        if current_time < block.start {
            return Some(block);
        }
    }
    None
}
