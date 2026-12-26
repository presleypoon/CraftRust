/// Where the code for the player lives
mod player;

use player::*;
use crate::{
	CHUNK_X, CHUNK_Y, CHUNK_Z,
	texture::{
		Texture,
		render::build_chunk,
	},
};

use std::{
	collections::HashMap,
	fmt::{
		self,
		Debug,
		Formatter,
	},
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
}
