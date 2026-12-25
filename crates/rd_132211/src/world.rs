/// Where the code for the player lives
mod player;

use player::{
	Ord::*,
	*,
};
use crate::{
	CHUNK_X, CHUNK_Y, CHUNK_Z,
	texture::{
		Texture,
		render::build_chunk,
	},
};
use util::DEBUG;

use std::{
	collections::HashMap,
	error::Error,
	fmt::{
		self,
		Debug,
		Formatter,
	},
};
use enigo::{
	Coordinate,
	Enigo,
	Mouse,
};
use macroquad::prelude::*;

/// Stores different block types
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Block {
	Air,
	Grass,
	Stone,
}

/// Stores which type of chunk we have
pub enum ChunkType {
	/// The chunk is a ground type
	OnGround,

	/// The chunk is below the ground
	BelowGround,
}

/// Stores everything about a chunk
pub struct Chunk {
	/// The blocks in the chunk
	pub data: Box<[[[Block; 16]; 16]; 16]>,

	/// The mesh of the chunk
	pub meshes: Vec<Mesh>,
}
impl Chunk {
	/// Get the block in the chunk
	///
	/// # Arguments
	///
	/// * `coord` - the coord in the chunk where the block is
	///
	/// # Returns
	///
	/// The block we're getting
	fn get_block(&self, coord: IVec3) -> Block {
		self.data[coord.z as usize][coord.y as usize][coord.x as usize]
	}
}
impl Debug for Chunk {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Chunk").field("data", &self.data).finish()
	}
}
impl PartialEq for Chunk {
	fn eq(&self, other: &Self) -> bool {
		self.data == other.data
	}
}
impl Eq for Chunk {}

/// Stores everything about the world
#[derive(Debug, Default, PartialEq, Eq)]
pub struct World {
	/// The blocks we have
	pub data: HashMap<IVec3, Chunk>,

	/// The data for player
	pub player: Player,
}
impl World {
	/// Returns a new [World]
	///
	/// # Returns
	///
	/// The new self
	pub fn new(textures: &Texture) -> Self {
		let mut ret = World {
			data: HashMap::new(),
			player: Player::default(),
		};

		for z in CHUNK_Z {
			for y in CHUNK_Y {
				for x in CHUNK_X {
					ret.new_chunk(
						ivec3(x, y, z),
						if y == 3 {
							ChunkType::OnGround
						} else {
							ChunkType::BelowGround
						},
						textures,
					);
				}
			}
		}

		ret
	}

	/// Add a new chunk to self
	///
	/// # Arguments
	///
	/// * `coord` - the coordinate of the new chunk
	/// * `texture` - the texture that the chunk uses
	/// * `chunk_type` - the type of the chunk we're generating
	fn new_chunk(&mut self, coord: IVec3, chunk_type: ChunkType, textures: &Texture) {
		let data: Box<[[[Block; 16]; 16]; 16]> = match chunk_type {
			ChunkType::OnGround => Box::new({
				let mut data: [[[Block; 16]; 16]; 16] = [[[Block::Stone; 16]; 16]; 16];
				for data_z in &mut data {
					data_z[0] = [Block::Grass; 16];
				}
				data
			}),
			ChunkType::BelowGround => Box::new([[[Block::Stone; 16]; 16]; 16]),
		};
		let meshes: Vec<Mesh> = build_chunk(&data, coord, textures);

		self.data.insert(coord, Chunk { data, meshes });
	}

	/// Get block from a coordinate
	///
	/// # Arguments
	///
	/// * `coord` - the coordinate for the block
	///
	/// # Returns
	///
	/// If it exist, just then it is in the one is &self, but if it don't exist, it'll default to Air
	pub fn safe_get_block(&self, coord: IVec3) -> Block {
		self
			.data
			.get(&ivec3(
				coord.x.div_euclid(16),
				coord.y.div_euclid(16),
				coord.z.div_euclid(16),
			))
			.unwrap_or(&Chunk {
				data: Box::new([[[Block::Air; 16]; 16]; 16]),
				meshes: Vec::new(),
			})
			.get_block(ivec3(
				coord.x.rem_euclid(16),
				coord.y.rem_euclid(16),
				coord.z.rem_euclid(16),
			))
	}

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
		self.player.look_angle += mouse_rel_pos;
		self.player.look_angle.x = (self.player.look_angle.x + 180.0) % 360.0 - 180.0;
		self.player.look_angle.y = self.player.look_angle.y.clamp(-89.99, 89.99);

		enigo.move_mouse(centre_x as i32, centre_y as i32, Coordinate::Abs)?;

		Ok(())
	}

	/// Moves the player
	///
	/// # Arguments
	///
	/// * `world` - the world the player is interacting
	pub fn move_player(&mut self) {
		self.player.change_vel();
		self.change_pos();
	}

	/// Changes the position of the player
	///
	/// # Arguments
	///
	/// * `world` - the world we're moving in
	fn change_pos(&mut self) {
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
