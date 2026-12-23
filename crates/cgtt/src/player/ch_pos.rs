/// Where the code for the AABB lives
mod aabb;

use util::DEBUG;

use super::{
	Player,
};
use crate::{
	world::World,
	CHUNK_X,
	CHUNK_Z,
};

use macroquad::{
	prelude::*,
	rand
};

/// The drag for the player
const DRAG: Vec3 = vec3(0.91, 0.98, 0.91);

/// The gravity for the player when not in DEBUG
const GRAVITY: Vec3 = vec3(0.0, -0.08, 0.0);

impl Player {
	/// Moves the player
	///
	/// # Arguments
	///
	/// * `world` - the world the player is interacting
	pub fn move_player(&mut self, world: &World) {
		self.change_vel();
		self.change_pos(world);
	}

	/// Change the velocity of the player
	fn change_vel(&mut self) {
		self.vel += self.find_accel();
		self.on_ground = false;
		self.vel *= DRAG;
	}

	/// Find the acceleration as Vec3 for the player using the angle we're looking from and key presses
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
		let up: Vec3 = vec3(
			0.0,
			if is_key_down(KeyCode::Space) && self.on_ground {
				0.42
			} else {
				0.0
			},
			0.0
		);

		let gravity = if DEBUG { Vec3::ZERO } else { GRAVITY };
		(forward * f + right * r).normalize_or_zero() * 0.1 + gravity + up
	}

	/// Handle the `r` key
	pub fn r_key_hand(&mut self) {
		if !is_key_down(KeyCode::R) { return; }
		self.pos = vec3(
			rand::gen_range(CHUNK_X.start * 16, CHUNK_X.end * 16) as f32,
			72.0,
			rand::gen_range(CHUNK_Z.start * 16, CHUNK_Z.end * 16) as f32
		)
	}
}
