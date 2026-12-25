use cave_game_tech_test::{
	run as cgtt_run,
	conf as cgtt_conf,
};
use rd_132211::{
	run as rd_132211_run,
	conf as rd_132211_conf,
};
use util::{
	info,
	error,
};
use Version::*;

use std::{
	env::args, fmt::{self, Debug, Formatter}, process::exit
};
use macroquad::prelude::*;

/// Returns the window's config
///
/// # Returns
///
/// The config we have the default for for that version of the game
fn conf() -> Conf {
	match get_version() {
		CaveGameTechTest => cgtt_conf(),
		Rd132211 => rd_132211_conf(),
	}
}

/// The main function out of all of the game, the caller of everything I write
#[macroquad::main(conf)]
async fn main() {
	let version: Version = get_version();
	info!("Version: {:?}", version);
	if let Err(err) = match version {
		CaveGameTechTest => cgtt_run().await,
		Rd132211 => rd_132211_run().await,
	} {
		error!("{err}");
		exit(1)
	}
}

/// Tells us what version this instance of CraftRust this is running
#[derive(Clone, Copy, PartialEq)]
enum Version {
	/// The 1st update, [Cave Game Tech Test](https://minecraft.wiki/w/Cave_game_tech_test)
	CaveGameTechTest,

	/// The 2nd update, [rd-132211](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-132211)
	Rd132211,
}
impl Debug for Version {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		match self {
			CaveGameTechTest => write!(f, "Cave Game Tech Test"),
			Rd132211 => write!(f, "rd-132211"),
		}
	}
}

/// Get the current version of the game from flags in the compiler
///
/// # Returns
///
/// The version of the game we're running
fn get_version() -> Version {
	const DEF: Version = Rd132211;
	match args().collect::<Vec<String>>().get(1) {
		Some(arg) => {
			match arg.to_ascii_lowercase().as_str() {
				"cgtt" | "cave game tech test" | "cavegametechtest" => CaveGameTechTest,
				_ => DEF,
			}
		}
		None => DEF,
	}
}
