use util::NO_CLIP;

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
