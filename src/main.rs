use std::{thread::sleep, time::Duration};
use serde::{Deserialize, Serialize};
use time::{Time, Weekday::{self, *}};

mod alert;

fn main() {
	// alert::alert_on();
	// sleep(Duration::from_millis(1000));
	// alert::alert_off();

	let cfg = Config {
		alarms: Vec::from([
			AlarmConfig::new(
				[Monday, Tuesday, Wednesday, Thursday, Friday],
				Time::from_hms(12, 0, 0).unwrap(),
				Duration::from_millis(5000),
			),
			AlarmConfig::new(
				[Sunday, Saturday],
				Time::from_hms(8, 0, 0).unwrap(),
				Duration::from_millis(5000),
			),
		]),
	};

	let json = serde_json::to_string_pretty(&cfg).unwrap();

	std::fs::write("alarms.json", json).unwrap();
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
	alarms: Vec<AlarmConfig>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AlarmConfig {
	weekdays: Vec<Weekday>,
	time: Time,
	duration: Duration,
}

impl AlarmConfig {
	fn new(weekdays: impl Into<Vec<Weekday>>, time: Time, duration: Duration) -> Self {
		Self { weekdays: weekdays.into(), time, duration }
	}
}