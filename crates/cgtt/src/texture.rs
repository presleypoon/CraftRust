/// Where the code for rendering lives
pub mod render;

use util::ASSETS;

use macroquad::prelude::*;
use std::error::Error;

/// Stores all the textures
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
	/// Stores the grass texture
	pub grass: GrassTexture,

	/// Stores the dirt texture
	pub dirt: Texture2D,

	/// Stores the cobblestone texture
	pub stone: Texture2D,
}
impl Texture {
	/// Create a new set of textures
	///
	/// # Returns
	///
	/// `Ok(Self)` if nothing goes wrong, else `Err(Box<dyn Error>)`
	pub async fn new() -> Result<Self, Box<dyn Error>> {
		let paths: [&str; 4] = [
			"blocks/grass_top.png",
			"blocks/grass_side.png",
			"blocks/dirt.png",
			"blocks/stone.png",
		];

		let mut loaded: Vec<Texture2D> = Vec::with_capacity(paths.len());
		for path in paths {
			let path: String = "cgtt/textures/".to_string() + path;
			let tex: Texture2D = Texture2D::from_file_with_format(
				ASSETS
					.get_file(&path)
					.ok_or("Cannot decode None")?
					.contents(),
				Some(ImageFormat::from_path(&path)?),
			);
			tex.set_filter(FilterMode::Nearest);
			loaded.push(tex);
		}

		let [grass_top, grass_side, dirt, cobblestone]: [Texture2D; 4] = loaded
			.try_into()
			.map_err(|_| -> &str { "Failed to unpack loaded texture" })?;

		Ok(Self {
			grass: GrassTexture::new(grass_top, grass_side),
			dirt,
			stone: cobblestone,
		})
	}
}

/// Stores the GrassTexture
#[derive(Clone, Debug, PartialEq)]
pub struct GrassTexture {
	/// The top side of the grass
	top: Texture2D,

	/// The side side of the grass
	side: Texture2D,
}
impl GrassTexture {
	/// Create a new [GrassTexture]
	///
	/// # Returns
	///
	/// The new self
	fn new(top: Texture2D, side: Texture2D) -> Self {
		Self { top, side }
	}
}
