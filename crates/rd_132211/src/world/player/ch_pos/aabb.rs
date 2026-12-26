use util::{
	NO_CLIP,
	DEBUG,
};
use crate::world::player::ch_pos::aabb::Ord::*;

use crate::world::{
	Block,
	World,
};

use macroquad::prelude::*;

/// Holds which ordinate we're moving in
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ord {
	/// The x ordinate
	X,

	/// The y ordinate
	Y,

	/// The z ordinate
	Z,
}

/// Holds the coordinate of the smallest corner (x, y and z) and the largest corner
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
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
	pub fn from_feet(pos: Vec3) -> Self {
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
	pub fn is_in_air(&self, world: &World) -> bool {
		if NO_CLIP { return true; }
		const EPS: f32 = 1.0 / 128.0;
		for x_i in self.min.x.floor() as i32..=(self.max.x - EPS).floor() as i32 {
			for y_i in self.min.y.floor() as i32..=(self.max.y - EPS).floor() as i32 {
				for z_i in self.min.z.floor() as i32..=(self.max.z - EPS).floor() as i32 {
					if world.safe_get_block(ivec3(x_i, y_i, z_i)) != Block::Air {
						return false;
					}
				}
			}
		}

		true
	}
}

impl World {

	/// Changes the position of the player
	///
	/// # Arguments
	///
	/// * `world` - the world we're moving in
	pub fn change_pos(&mut self) {
		self.cal_player_pos();
	}

	/// Calculate the player position using its velocity, its surrounding and the AABB
	///
	/// # Arguments
	///
	/// * `world` - the world to check for collusion
	fn cal_player_pos(&mut self) {
		const DEBUG_VER_SPEED: f32 = 0.25;
		let debug_y = if DEBUG {
			(is_key_down(KeyCode::Space) as i32 - is_key_down(KeyCode::LeftShift) as i32) as f32
				* DEBUG_VER_SPEED
		} else {
			0.0
		};

		let mut remaining: Vec3 = self.player.vel;
		self.player.vel.y += debug_y;

		self.move_one_axis(&mut remaining.x, X);
		self.move_one_axis(&mut remaining.y, Y);
		self.move_one_axis(&mut remaining.z, Z);
	}

	fn move_one_axis(&mut self, remaining: &mut f32, ord: Ord) {
		let mut candidate_pos: Vec3 = self.player.pos;

		const STEP_SIZE: f32 = 1.0 / 16.0;
		while *remaining != 0.0 {
			let step: f32;
			if remaining.abs() < STEP_SIZE {
				step = *remaining;
				*remaining = 0.0;
			} else {
				step = remaining.signum() * STEP_SIZE;
				*remaining -= step;
			}

			match ord {
				X => candidate_pos.x += step,
				Y => candidate_pos.y += step,
				Z => candidate_pos.z += step,
			};
			let aabb: Aabb = Aabb::from_feet(candidate_pos);

			if !aabb.is_in_air(self) {
				let (pos, vel) = match ord {
					X => (&mut self.player.pos.x, &mut self.player.vel.x),
					Y => (&mut self.player.pos.y, &mut self.player.vel.y),
					Z => (&mut self.player.pos.z, &mut self.player.vel.z),
				};
				*pos = if step > 0.0 {
					(*pos / STEP_SIZE).floor()
				} else {
					(*pos / STEP_SIZE).ceil()
				} * STEP_SIZE
					+ if step > 0.0 {
						if ord == Y { -1.8 } else { -0.3 }
					} else {
						if ord == Y { 0.0 } else { 0.3 }
					};

				if ord == Y {
					self.player.on_ground = true;
				}
				*vel = 0.0;
				break;
			}
			let pos: &mut f32 = match ord {
				X => &mut self.player.pos.x,
				Y => &mut self.player.pos.y,
				Z => &mut self.player.pos.z,
			};

			*pos += step;
		}
	}
}
