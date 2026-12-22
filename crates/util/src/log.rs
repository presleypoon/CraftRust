/// Prints with info syntax
#[macro_export]
macro_rules! info {
	($($arg:tt)*) => {{
		use chrono::Local;
		println!(
			"[{}] [INFO {}:{}] {}",
			Local::now().format("%Y-%m-%d %H:%M:%S"),
			file!(),
			line!(),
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
				"[{}] [WARN {}:{}] {}",
				Local::now().format("%Y-%m-%d %H:%M:%S"),
				file!(),
				line!(),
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
				"[{}] [ERROR {}:{}] {}",
				Local::now().format("%Y-%m-%d %H:%M:%S"),
				file!(),
				line!(),
				format!($($arg)*)
			).red()
		);
	}};
}
