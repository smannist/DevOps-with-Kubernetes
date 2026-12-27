use std::thread::sleep;
use std::time::Duration;

use jiff::Timestamp;
use uuid::Uuid;

/// displays current status in format <timestamp> : <random string (id)>
pub fn current_status(id: Uuid) -> String {
    format!(
        "{} : {id}",
        Timestamp::now().strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
    )
}

/// logs the current status every 5 seconds
pub fn log_status(id: Uuid) {
    loop {
        println!("{}", current_status(id));
        sleep(Duration::from_secs(5));
    }
}
