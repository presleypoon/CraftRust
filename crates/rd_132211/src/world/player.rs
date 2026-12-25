/// Where the code for changing the position of the player lives
mod ch_pos;

pub use ch_pos::*;

use macroquad::prelude::*;

/// Stores everything player-related
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
	/// The position of the player
	pub pos: Vec3,

	/// The velocity of the player
	pub vel: Vec3,

	/// The angle the player is looking at
	pub look_angle: Vec2,

	/// Checks are we on ground
	pub on_ground: bool,
}
impl Default for Player {
	fn default() -> Self {
		Player {
			pos: vec3(0.0, 72.0, 0.0),
			vel: Vec3::ZERO,
			look_angle: Vec2::ZERO,
			on_ground: false,
		}
	}
}
impl Eq for Player { }
