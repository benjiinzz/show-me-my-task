use crate::scheduler::ScheduleBlock;
use chrono::Local;
use notify_rust::{Notification, NotificationHandle, error::Error};

pub fn notifier(active_block: &ScheduleBlock) -> Result<NotificationHandle, Error> {
    Notification::new()
        .summary(&format!("Currently Scheduled: {}", active_block.name))
        .body(&format!(
            "Until {} \nAt timestamp: {}",
            active_block.end,
            Local::now().time()
        ))
        .show()
}
