mod log;

use include_dir::{
	Dir,
	include_dir,
};

pub const TPS: f32 = 20.0;
pub const DEBUG: bool = false;
pub static ASSETS: Dir = include_dir!("assets");
