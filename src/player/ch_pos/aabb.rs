use crate::{
	DEBUG, Player, world::{Block, World},
};

use macroquad::prelude::*;

/// Holds the coordinate of the smallest corner (x, y and z) and the largest corner
struct Aabb {
	/// The coordinate of the smallest corner
	min: Vec3,

	/// The coordinate of the largest corner
	max: Vec3,
}
impl Aabb {
	/// Calculate the AABB from the position of the player
	///
	/// # Arguments
	///
	/// * `pos` - the position of the player
	///
	/// # Returns
	///
	/// The AABB from the position of the player
	fn from_feet(pos: Vec3) -> Self {
		Self {
			min: pos - vec3(0.3, 0.0, 0.3),
			max: pos + vec3(0.3, 1.7, 0.3),
		}
	}

	/// Checks is the player in the air or overlapping the block
	///
	/// # Returns
	///
	/// `true` if no blocks is in the AABB, `false` if there's any
	fn is_in_air(&self, world: &World) -> bool {
		const EPS: f32 = 1.0 / 128.0;
		for x_i in self.min.x.floor() as i32 ..= (self.max.x - EPS).floor() as i32 {
			for y_i in self.min.y.floor() as i32 ..= (self.max.y - EPS).floor() as i32 {
				for z_i in self.min.z.floor() as i32 ..= (self.max.z - EPS).floor() as i32 {
					if world.get_block(ivec3(x_i, y_i, z_i)) != Block::Air {
						return false;
					}
				}
			}
		}

		true
	}
}

impl Player {
	/// Changes the position of the player
	///
	/// # Arguments
	///
	/// * `world` - the world we're moving in
	pub fn change_pos(&mut self, world: &World) {
		self.cal_player_pos(world);
	}

	/// Calculate the player position using its velocity, its surrounding and the AABB
	///
	/// # Arguments
	///
	/// * `world` - the world to check for collusion
	fn cal_player_pos(&mut self, world: &World) {
		const STEP_SIZE: f32 = 1.0 / 16.0;
		const DEBUG_VER_SPEED: f32 = 1.1;
		let debug_y = if DEBUG {
			(is_key_down(KeyCode::Space) as i32 - is_key_down(KeyCode::LeftShift) as i32) as f32
				* DEBUG_VER_SPEED
		} else { 0.0 };

		let mut remaining: Vec3 = self.vel.clone();
		self.vel.y += debug_y;

		while remaining.x != 0.0 {
			let step: f32;
			if remaining.x.abs() < STEP_SIZE {
				step = remaining.x;
				remaining.x = 0.0;
			} else {
				step = remaining.x.signum() * STEP_SIZE;
				remaining.x -= step;
			}

			let candidate_pos: Vec3 = self.pos + vec3(step, 0.0, 0.0);
			let aabb: Aabb = Aabb::from_feet(candidate_pos);

			if !aabb.is_in_air(world) {
				self.pos.x = if step > 0.0 {
					(self.pos.x / STEP_SIZE).floor()
				} else {
					(self.pos.x / STEP_SIZE).ceil()
				}
					* STEP_SIZE
					+ if step > 0.0 {
						-0.3
					} else {
						0.3
					};

				self.vel.x = 0.0;
				break;
			}

			self.pos.x += step;
		}

		while remaining.y != 0.0 {
			let step: f32;
			if remaining.y.abs() < STEP_SIZE {
				step = remaining.y;
				remaining.y = 0.0;
			} else {
				step = remaining.y.signum() * STEP_SIZE;
				remaining.y -= step;
			}

			let candidate_pos: Vec3 = self.pos + vec3(0.0, step, 0.0);
			let aabb: Aabb = Aabb::from_feet(candidate_pos);

			if !aabb.is_in_air(world) {
				self.on_ground = true;
				self.pos.y = if step > 0.0 {
					(self.pos.y / STEP_SIZE).floor()
				} else {
					(self.pos.y / STEP_SIZE).ceil()
				}
					* STEP_SIZE
					+ if step > 0.0 {
						-1.8
					} else {
						0.0
					};

				self.vel.y = 0.0;
				break;
			}

			self.pos.y += step;
		}

		while remaining.z != 0.0 {
			let step: f32;
			if remaining.z.abs() < STEP_SIZE {
				step = remaining.z;
				remaining.z = 0.0;
			} else {
				step = remaining.z.signum() * STEP_SIZE;
				remaining.z -= step;
			}

			let candidate_pos: Vec3 = self.pos + vec3(0.0, 0.0, step);
			let aabb: Aabb = Aabb::from_feet(candidate_pos);

			if !aabb.is_in_air(world) {
				self.pos.z = if step > 0.0 {
					(self.pos.z / STEP_SIZE).floor()
				} else {
					(self.pos.z / STEP_SIZE).ceil()
				}
					* STEP_SIZE
					+ if step > 0.0 {
						-0.3
					} else {
						0.3
					};

				self.vel.z = 0.0;
				break;
			}

			self.pos.z += step;
		}
	}
}
