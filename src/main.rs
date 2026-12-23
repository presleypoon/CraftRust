use cave_game_tech_test::{
	run as cgtt_run,
	conf as cgtt_conf,
};
use util::error;
use Version::*;

use std::{
	env::args,
	process::exit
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
	}
}

/// The main function out of all of the game, the caller of everything I write
#[macroquad::main(conf)]
async fn main() {
	let version: Version = get_version();
	info!("Version: {:?}", version);
	if let Err(err) = match version {
		CaveGameTechTest => cgtt_run().await,
	} {
		error!("{err}");
		exit(1)
	}
}

/// Tells us what version this instance of CraftRust this is running
#[derive(Clone, Copy, Debug, PartialEq)]
enum Version {
	/// The 1st update, [Cave Game Tech Test](https://minecraft.wiki/w/Cave_game_tech_test)
	CaveGameTechTest,
}

/// Get the current version of the game from flags in the compiler
///
/// # Returns
///
/// The version of the game we're running
fn get_version() -> Version {
	#[allow(clippy::match_single_binding)]
	match args().collect::<Vec<String>>().get(1) {
		_ => CaveGameTechTest,
	}
}
