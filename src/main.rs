use std::thread::sleep;
use serde::{Deserialize, Serialize};
use serde_lexpr::parse::Options;
use time::{Duration, Time, Weekday::{self, *}};

use crate::alert::{alert_off, alert_on};

mod alert;

fn main() {
	let config = fetch_cfg();

	loop {
		let (next_alarm, alarm_duration) = alarm_check(&config).unwrap();

		sleep(next_alarm.try_into().unwrap());
		alert_on();
		sleep(alarm_duration.try_into().unwrap());
		alert_off();
	}
}

fn alarm_check(config: &Config) -> Option<(Duration, Duration)> {
	let now = time::UtcDateTime::now();
	let mut next_alarm = None;

	for alarm in config.alarms.iter().filter(|alarm| alarm.weekdays.contains(&now.weekday())) {		
		// checks if the alarm already happened
		if now.time() < alarm.time {
			continue;
		}

		let alarm_delta = now.time().duration_until(alarm.time);

		// checks if next_alarm (current alarm) is sooner then the next_alarm variable
		if let Some((next_alarm_inner, _)) = next_alarm && alarm_delta >= next_alarm_inner {
			continue;
		}
		next_alarm = Some((alarm_delta, alarm.duration));
	}
	return next_alarm;
}

fn fetch_cfg() -> Config {
	let sexp = std::fs::read("alarms.sexpr").unwrap();
	let cfg: Config = serde_lexpr::from_slice_custom(&sexp, Options::elisp()).unwrap();
	println!("{cfg:#?}");
	return cfg;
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