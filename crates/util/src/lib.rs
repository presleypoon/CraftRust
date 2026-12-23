mod log;

use include_dir::{
	Dir,
	include_dir,
};

/// How many ticks per second there are
pub const TPS: f32 = 20.0;

/// Are we in debug mode (true mean you can fly)
pub const DEBUG: bool = false;

/// Do we have clip (true means we can go through blocks)
pub const NO_CLIP: bool = false;

/// All the assets in the game
pub static ASSETS: Dir = include_dir!("assets");

/// Finds how long it took to run a piece of code
#[macro_export]
macro_rules! elapsed {
	($text:expr, $block:block) => {
		let start = std::time::Instant::now();
		$block;
		let duration = start.elapsed();
		info!("{} took {:?}", $text, duration);
	};
}

