// #![warn(clippy::pedantic)]

use tracing::{debug, error, info, warn};
use std::thread::sleep;
use serde::{Deserialize, Serialize};
use serde_lexpr::parse::Options;
use jiff::{SignedDuration, Span, ToSpan, Zoned, civil::{DateTime, Time, Weekday as JiffWeekday}, tz::Dst::No};

use crate::alert::{alert_off, alert_on};

mod alert;

fn main() {
	tracing_subscriber::fmt::init();

	let config = fetch_cfg();

	loop {
		let (next_alarm, alarm_duration) = match find_nearest_alarm(&config) {
			Some(r) => r,
			None => {
				let now = Zoned::now();
				let tomorrow = now.tomorrow().unwrap();
				let tomorrow_morning = tomorrow.with().time(Time::MIN).build().unwrap();
				let till_tomorrow = now.duration_until(&tomorrow_morning).unsigned_abs();
				info!("no alarms left, sleeping till tomorrow: {till_tomorrow:#?}");
				sleep(till_tomorrow);
				continue;
			},
		};
		
		info!("valid alarm found: {next_alarm:?}");

		sleep(next_alarm.try_into().unwrap());
		alert_on();
		sleep(alarm_duration.try_into().unwrap());
		alert_off();
	}
}

fn find_nearest_alarm(config: &Config) -> Option<(SignedDuration, SignedDuration)> {
	let now = Zoned::now();
	let mut next_alarm = None;

	info!("current time: {now}");

	for alarm in config.alarms.iter().filter(|alarm| alarm.weekdays.contains(&now.weekday().into())) {		
		let alarm_delta = now.time().duration_until(alarm.time);

		// checks if the alarm already happened
		if alarm_delta.is_negative() {
			info!("alarm has already happened!");
			continue;
		}

		// checks if next_alarm (current alarm) is sooner then the next_alarm variable
		if let Some((next_alarm_inner, _)) = next_alarm && alarm_delta >= next_alarm_inner {
			info!("time till next alarm is not sooner");
			continue;
		}
		info!("found sooner alarm! {alarm:?}");
		next_alarm = Some((alarm_delta, alarm.duration));
	}
	next_alarm
}

fn fetch_cfg() -> Config {
	let sexp = std::fs::read("alarms.sexpr").unwrap();
	let cfg: Config = serde_lexpr::from_slice_custom(&sexp, Options::elisp()).unwrap();
	println!("{cfg:#?}");
	cfg
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
	alarms: Vec<AlarmConfig>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AlarmConfig {
	weekdays: Vec<Weekday>,
	time: Time,
	duration: SignedDuration,
}

impl AlarmConfig {
	fn new(weekdays: impl Into<Vec<Weekday>>, time: Time, duration: SignedDuration) -> Self {
		Self { weekdays: weekdays.into(), time, duration }
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Weekday {
	Monday,
	Tuesday,
	Wednesday,
	Thursday,
	Friday,
	Saturday,
	Sunday
}

impl From<Weekday> for JiffWeekday {
	fn from(value: Weekday) -> Self {
		match value {
			Weekday::Monday => JiffWeekday::Monday,
			Weekday::Tuesday => JiffWeekday::Tuesday,
			Weekday::Wednesday => JiffWeekday::Wednesday,
			Weekday::Thursday => JiffWeekday::Thursday,
			Weekday::Friday => JiffWeekday::Friday,
			Weekday::Saturday => JiffWeekday::Saturday,
			Weekday::Sunday => JiffWeekday::Sunday,
		}
	}
}

impl From<JiffWeekday> for Weekday {
	fn from(value: JiffWeekday) -> Self {
		match value {
			JiffWeekday::Monday => Weekday::Monday,
			JiffWeekday::Tuesday => Weekday::Tuesday,
			JiffWeekday::Wednesday => Weekday::Wednesday,
			JiffWeekday::Thursday => Weekday::Thursday,
			JiffWeekday::Friday => Weekday::Friday,
			JiffWeekday::Saturday => Weekday::Saturday,
			JiffWeekday::Sunday => Weekday::Sunday,
		}
	}
}