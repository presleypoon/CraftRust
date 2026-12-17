/// Prints with info syntax
#[macro_export]
macro_rules! info {
	($($arg:tt)*) => {{
		use chrono::Local;
		println!(
			"[INFO {}:{}][{}] {}",
			file!(),
			line!(),
			Local::now().format("%Y-%m-%d %H:%M:%S"),
			format!($($arg)*)
		);
	}};
}

/// Prints with warning syntax
#[macro_export]
macro_rules! warn {
	($($arg:tt)*) => {{
		use colored::Colorize;
		use chrono::Local;
		println!(
			"{}",
			format!(
				"[WARN {}:{}][{}] {}",
				file!(),
				line!(),
				Local::now().format("%Y-%m-%d %H:%M:%S"),
				format!($($arg)*)
			).yellow()
		);
	}};
}

/// Prints with error syntax
#[macro_export]
macro_rules! error {
	($($arg:tt)*) => {{
		use colored::Colorize;
		use chrono::Local;
		println!(
			"{}",
			format!(
				"[ERROR {}:{}][{}] {}",
				file!(),
				line!(),
				Local::now().format("%Y-%m-%d %H:%M:%S"),
				format!($($arg)*)
			).red()
		);
	}};
}
