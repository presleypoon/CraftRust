use super::{
	Texture,
};
use crate::{
	Block,
	Player,
	World,
};

use Face::*;
use macroquad::prelude::*;

/// Which face we're rendering
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
	/// The top face
	Top,

	/// The down face
	Down,

	/// The left face
	Left,

	/// The right face
	Right,

	/// The front face
	Front,

	/// The back face
	Back,
}

/// Render the worlds
///
/// # Arguments
///
/// * `player` - the player which tells us where the POV is
/// * `world` - the world we're rendering
pub fn render(player: &Player, world: &mut World) {
	clear_background(Color::from_hex(0x7FCCFFFF));

	let head_pos: Vec3 = player.pos + vec3(0.0, 1.62, 0.0);
	let yaw_rad: f32 = player.look_angle.x.to_radians();
	let pitch_rad: f32 = player.look_angle.y.to_radians();
	let front: Vec3 = vec3(
		yaw_rad.cos() * pitch_rad.cos(),
		pitch_rad.sin(),
		yaw_rad.sin() * pitch_rad.cos(),
	);
	let target: Vec3 = head_pos + front;

	set_camera(&Camera3D {
		position: head_pos,
		target,
		up: vec3(0.0, 1.0, 0.0),
		fovy: 90.0_f32.to_radians(),
		..Default::default()
	});

	for chunk in world.data.values_mut() {
		for mesh in chunk.meshes.iter_mut() {
			draw_mesh(mesh);
		}
	}
}

/// Creates a vertex
///
/// # Arguments
///
/// * `pos` - the position of the vertex
/// * `uv` - the texture coordinate
/// * `tint` - the tint for the darker face
///
/// # Returns
///
/// The vertex we just create
fn create_vertex(pos: Vec3, uv: Vec2, tint: Color) -> Vertex {
	Vertex {
		position: pos,
		uv,
		normal: vec4(0.0, 1.0, 0.0, 0.0),
		color: tint.into(),
	}
}

/// Build a chunk
///
/// # Argument
///
/// * `data` - the chunk we're building
/// * `coord` - the coordinate of the chunk
/// * `texture` - the texture we're using the render
///
/// # Returns
///
/// A vector of Mesh for that chunk
pub fn build_chunk(
	data: &[[[Block; 16]; 16]; 16],
	coord: IVec3,
	textures: &Texture,
) -> Vec<Mesh> {
	let mut meshes: Vec<Mesh> = Vec::new();

	let mut vertices: [Vec<Vertex>; 4] = [const { Vec::new() }; 4];
	let mut indices: [Vec<u16>; 4] = [const { Vec::new() }; 4];
	let mut counter: [u16; 4] = [0; 4];

	let chunk_offset: Vec3 = vec3(coord.x as f32 * 16.0, coord.y as f32 * 16.0, coord.z as f32 * 16.0);

	for z in 0..16  {
		for y in 0..16  {
			for x in 0..16  {
				build_block(data, (x, y, z), &mut counter, &mut indices, &mut vertices, &mut meshes, textures, chunk_offset);
			}
		}
	}

	for i in 0..4 {
		if !vertices[i].is_empty() {
			let tex_handle = match i {
				0 => Some(textures.grass.top.clone()),
				1 => Some(textures.grass.side.clone()),
				2 => Some(textures.dirt.clone()),
				3 => Some(textures.cobblestone.clone()),
				_ => None,
			};

			meshes.push(Mesh {
				vertices: std::mem::take(&mut vertices[i]),
				indices: std::mem::take(&mut indices[i]),
				texture: tex_handle,
			});
		}
	}

	meshes
}

/// Builds a block
/// 
/// # Arguments
/// 
/// * `data` - the chunk surrounding our block
/// * `coord` - the coordinate of the block within the chunk
/// * `counter` - the counter for `build`
/// * `indices` - the indicies of the block in the chunk
/// * `vertices` - the vertices of the block in the chunk
/// * `meshes` - the mesh that the previous iteration has made
/// * `textures` - the texture to make the mesh
/// * `chunk_offset` - the offset because of the chunk
#[allow(clippy::too_many_arguments)]
fn build_block(
	data: &[[[Block; 16]; 16]; 16],
	coord: (usize, usize, usize),
	counter: &mut [u16; 4],
	indices: &mut [Vec<u16>; 4],
	vertices: &mut [Vec<Vertex>; 4],
	meshes: &mut Vec<Mesh>,
	textures: &Texture,
	chunk_offset: Vec3,
) {
	let block: Block = data[coord.2][coord.1][coord.0];
	if block == Block::Air {
		return;
	}

	for i in 0..4 {
		if counter[i] > 9990 || indices[i].len() > 4990 {
			meshes.push(Mesh {
				vertices: std::mem::take(&mut vertices[i]),
				indices: std::mem::take(&mut indices[i]),
				texture: match i {
					0 => Some(textures.grass.top.clone()),
					1 => Some(textures.grass.side.clone()),
					2 => Some(textures.dirt.clone()),
					3 => Some(textures.cobblestone.clone()),
					_ => unreachable!(),
				}
			});

			counter[i] = 0;
			indices[i] = Vec::new();
		}
	}

	let bx: f32 = coord.0 as f32;
	let by: f32 = 15.0 - coord.1 as f32;
	let bz: f32 = coord.2 as f32;

	let p: [Vec3; 8] = [
		chunk_offset + vec3(bx, by, bz),
		chunk_offset + vec3(bx + 1.0, by, bz),
		chunk_offset + vec3(bx + 1.0, by + 1.0, bz),
		chunk_offset + vec3(bx, by + 1.0, bz),
		chunk_offset + vec3(bx, by, bz + 1.0),
		chunk_offset + vec3(bx + 1.0, by, bz + 1.0),
		chunk_offset + vec3(bx + 1.0, by + 1.0, bz + 1.0),
		chunk_offset + vec3(bx, by + 1.0, bz + 1.0),
	];

	let i_top: usize = match block {
		Block::Grass => 0,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Top,
		coord,
		p,
		data,
		&mut indices[i_top],
		&mut vertices[i_top],
		&mut counter[i_top],
	);

	let i_bottom: usize = match block {
		Block::Grass => 2,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Down,
		coord,
		p,
		data,
		&mut indices[i_bottom],
		&mut vertices[i_bottom],
		&mut counter[i_bottom],
	);

	let i_left: usize = match block {
		Block::Grass => 1,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Left,
		coord,
		p,
		data,
		&mut indices[i_left],
		&mut vertices[i_left],
		&mut counter[i_left],
	);

	let i_right: usize = match block {
		Block::Grass => 1,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Right,
		coord,
		p,
		data,
		&mut indices[i_right],
		&mut vertices[i_right],
		&mut counter[i_right],
	);

	let i_front: usize = match block {
		Block::Grass => 1,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Front,
		coord,
		p,
		data,
		&mut indices[i_front],
		&mut vertices[i_front],
		&mut counter[i_front],
	);

	let i_back: usize = match block {
		Block::Grass => 1,
		Block::Cobblestone => 3,
		_ => unreachable!(),
	};
	build(
		Back,
		coord,
		p,
		data,
		&mut indices[i_back],
		&mut vertices[i_back],
		&mut counter[i_back],
	);
}

/// Builds the texture
///
/// # Arguments
///
/// * `face` - which face we're building
/// * `coord` - the coordinate of the upper texture
/// * `p` - the positions of the 8 corner of the 3D cube it's part of
/// * `data` - the chunk the texture belongs in
/// * `indicies` - the indicies that joins to form triangles
/// * `vertices` - the corner pieces to form all the block face
/// * `counter` - the total amount to vertices there are
fn build(
	face: Face,
	coord: (usize, usize, usize),
	p: [Vec3; 8],
	data: &[[[Block; 16]; 16]; 16],
	indices: &mut Vec<u16>,
	vertices: &mut Vec<Vertex>,
	counter: &mut u16,
) {
	if (
		if face == Top || face == Down { coord.1 }
		else if face == Left || face == Right { coord.2 }
		else { coord.0 }
	) != (
		if face == Top || face == Left || face == Front { 0 }
		else { 15 }
	) &&
		data
			[coord.2 + (face == Right) as usize - (face == Left) as usize]
			[coord.1 + (face == Down) as usize - (face == Top) as usize]
			[coord.0 + (face == Back) as usize - (face == Front) as usize]
				!= Block::Air
	{
		return;
	}
	const TINT_COLOUR: Color = GRAY;
	vertices.push(create_vertex(
		p[
			match face {
				Down | Left | Front => 0,
				Back => 1,
				Top => 3,
				Right => 4,
			}
		],
		match face {
			Top | Down => vec2(0.0, 0.0),
			Left | Right => vec2(1.0, 1.0),
			Front | Back => vec2(0.0, 1.0),
		},
		match face {
			Down => TINT_COLOUR,
			_ => WHITE,
		}
	));
	vertices.push(create_vertex(
		p[
			match face {
				Down | Left => 1,
				Top | Back => 2,
				Front => 3,
				Right => 5,
			}
		],
		match face {
			Top | Down => vec2(1.0, 0.0),
			Left | Right => vec2(0.0, 1.0),
			Front | Back => vec2(0.0, 0.0),
		},
		match face {
			Down => TINT_COLOUR,
			_ => WHITE,
		}
	));
	vertices.push(create_vertex(
		p[
			match face {
				Left => 2,
				Down => 5,
				Top | Right | Back => 6,
				Front => 7,
			}
		],
		match face {
			Top | Down => vec2(1.0, 1.0),
			Left | Right => vec2(0.0, 0.0),
			Front | Back => vec2(1.0, 0.0),
		},
		match face {
			Down => TINT_COLOUR,
			_ => WHITE,
		}
	));
	vertices.push(create_vertex(
		p[
			match face {
				Left => 3,
				Down | Front => 4,
				Back => 5,
				Top | Right => 7,
			}
		],
		match face {
			Top | Down => vec2(0.0, 1.0),
			Left | Right => vec2(1.0, 0.0),
			Front | Back => vec2(1.0, 1.0),
		},
		match face {
			Down => TINT_COLOUR,
			_ => WHITE,
		}
	));

	indices.extend_from_slice(&[
		*counter,
		*counter
			+ match face {
				Top | Right | Front => 1,
				Down | Left | Back => 2,
			},
		*counter
			+ match face {
				Down | Left | Back => 1,
				Top | Right | Front => 2,
			},
		*counter,
		*counter
			+ match face {
				Top | Right | Front => 2,
				Down | Left | Back => 3,
			},
		*counter
			+ match face {
				Top | Right | Front => 3,
				Down | Left | Back => 2,
			},
	]);
	*counter += 4;
}
