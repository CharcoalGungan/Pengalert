use std::{thread::sleep, time::Duration};

mod alert;

fn main() {
	alert::alert_on();
	sleep(Duration::from_millis(1000));
	alert::alert_off();
}
