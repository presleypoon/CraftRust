/// Where the code for the AABB lives
mod aabb;

use crate::{
	DEBUG, Player, world::World,
};

use macroquad::prelude::*;

const DRAG: Vec3 = vec3(0.91, 0.98, 0.91);
const GRAVITY: Vec3 = vec3(0.0, -0.08, 0.0);

impl Player {
	/// Moves the player
	///
	/// # Arguments
	///
	/// * `world` - the world the player is interacting
	pub fn move_player(&mut self, world: &World) {
		let accel: Vec3 = self.find_accel();
		self.change_pos(&world);
		self.change_vel(accel);
	}

	/// Find the acceleration as Vec3 for the player using the angle we're looking from and key
	/// presses
	///
	/// # Returns
	///
	/// The acceleration to the player
	fn find_accel(&self) -> Vec3 {
		let yaw: f32 = self.look_angle.x.to_radians();
		let forward: Vec3 = vec3(yaw.cos(), 0.0, yaw.sin());
		let right: Vec3 = vec3(-yaw.sin(), 0.0, yaw.cos());

		let f: f32 = (is_key_down(KeyCode::W) as i32 - is_key_down(KeyCode::S) as i32) as f32;
		let r: f32 = (is_key_down(KeyCode::D) as i32 - is_key_down(KeyCode::A) as i32) as f32;

		let gravity = if DEBUG { Vec3::ZERO } else { GRAVITY };
		(forward * f + right * r).normalize_or_zero() * 0.1 + gravity
	}

	/// Change the velocity of the player
	///
	/// # Arguments
	///
	/// * `accel` - the acceleration that we're adding to the velocity
	fn change_vel(&mut self, accel: Vec3) {
		self.vel = DRAG * (self.vel + accel);
	}
}
