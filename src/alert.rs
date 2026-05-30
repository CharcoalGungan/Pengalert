use std::process::Command;

pub fn alert_on() {
    if cfg!(not(feature = "i2c")) {
        println!("ALERT !!!");
        return;
    }

	if !Command::new("i2cset")
		.args(["-y", "1", "0x10", "0x01", "0xFF"])
		.status()
		.expect("i2cset high command failed")
		.success() {
			panic!("process failed")
		}
}

pub fn alert_off() {
    if cfg!(not(feature = "i2c")) {
        println!("sleep ---");
        return;
    }

	if !Command::new("i2cset")
		.args(["-y", "1", "0x10", "0x01", "0x00"])
		.status()
		.expect("i2cset low command failed")
		.success() {
			panic!("process failed")
		}
}
