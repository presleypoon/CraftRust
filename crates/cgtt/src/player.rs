/// Where the code for changing the position of the player lives
mod ch_pos;

use macroquad::prelude::*;
use std::error::Error;
use enigo::{
	Coordinate,
	Enigo,
	Mouse,
};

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
impl Player {
	/// The code that move the camera
	///
	/// # Arguments
	///
	/// * `centre_x` - the centre x ordinate of the screen
	/// * `centre_y` - the centre y ordinate of the screen
	/// * `enigo` - the enigo instance that we're using to run this function
	///
	/// # Returns
	///
	/// `Ok(())` if nothing goes wrong, else `Err(Box<dyn Error>>)`
	pub fn camera_move(&mut self, centre_x: f32, centre_y: f32, enigo: &mut Enigo) -> Result<(), Box<dyn Error>> {
		let mouse_loc: (i32, i32) = enigo.location()?;
		let mouse_pos: Vec2 = vec2(mouse_loc.0 as f32, mouse_loc.1 as f32);
		let mut mouse_rel_pos: Vec2 = mouse_pos - vec2(centre_x, centre_y);
		mouse_rel_pos.y *= -1.0;
		mouse_rel_pos *= vec2(0.25, 0.25);
		self.look_angle += mouse_rel_pos;
		self.look_angle.x = (self.look_angle.x + 180.0) % 360.0 - 180.0;
		self.look_angle.y = self.look_angle.y.clamp(-89.9999999999999999, 89.9999999999999);

		enigo.move_mouse(centre_x as i32, centre_y as i32, Coordinate::Abs)?;

		Ok(())
	}
}
impl Default for Player {
	/// Create a default [Player]
	///
	/// # Returns
	///
	/// The default self
	fn default() -> Self {
		Player {
			pos: vec3(0.0, 72.0, 0.0),
			vel: Vec3::ZERO,
			look_angle: Vec2::ZERO,
			on_ground: false,
		}
	}
}
