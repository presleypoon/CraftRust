use crate::texture::{Texture, render::build_chunk};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Stores different block types
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Block {
	Air,
	Grass,
	Cobblestone,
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

/// Stores everything about the world
pub struct World {
	/// The blocks we have
	pub data: HashMap<IVec3, Chunk>,
}
impl World {
	/// Add a new chunk to self
	///
	/// # Arguments
	///
	/// * `coord` - the coordinate of the new chunk
	/// * `texture` - the texture that the chunk uses
	/// * `chunk_type` - the type of the chunk we're generating
	pub fn new_chunk(&mut self, coord: IVec3, textures: &Texture, chunk_type: ChunkType) {
		let data: Box<[[[Block; 16]; 16]; 16]> = match chunk_type {
			ChunkType::OnGround => Box::new(gen_on_ground()),
			ChunkType::BelowGround => Box::new([[[Block::Cobblestone; 16]; 16]; 16]),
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
	/// Ok(Block) if that exist, else Err(Box<dyn Error>)
	pub fn get_block(&self, coord: IVec3) -> Block {
		self.data
			.get( &ivec3(
					coord.x / 16,
					coord.y / 16,
					coord.z / 16,
			) )
			.unwrap_or(
				&Chunk { data: Box::new([[[Block::Air; 16]; 16]; 16]), meshes: Vec::new() }
			)
			.get_block( ivec3(
					coord.x.rem_euclid(16),
					coord.y.rem_euclid(16),
					coord.z.rem_euclid(16),
			) )
	}
}

/// Return on ground type's default block
///
/// # Returns
///
/// The default blocks
fn gen_on_ground() -> [[[Block; 16]; 16]; 16] {
	let mut data: [[[Block; 16]; 16]; 16] = [[[Block::Cobblestone; 16]; 16]; 16];
	for data_z in &mut data {
		data_z[0] = [Block::Grass; 16];
	}
	data
}
impl Default for World {
	/// Returns a default [World]
	///
	/// # Returns
	///
	/// The default self
	fn default() -> Self {
		World {
			data: HashMap::new(),
		}
	}
}
