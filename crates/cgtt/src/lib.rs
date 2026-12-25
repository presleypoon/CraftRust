/// Where the code for the player lives
mod player;

/// Where the code for textures lives
mod texture;

/// Where the code for the world lives
mod world;

pub use player::*;
pub use texture::{
	render::render,
	*,
};
pub use world::*;

use util::{
	TPS,
	info,
};

use std::{
	error::Error,
	time::{
		Duration,
		Instant,
	},
	ops::Range,
};
use enigo::{
	Enigo,
	Mouse,
	Settings
};
use macroquad::{
	prelude::*,
	miniquad::date::now,
	rand::srand
};

const CHUNK_X: Range<i32> = -8..8;
const CHUNK_Y: Range<i32> = 0..4;
const CHUNK_Z: Range<i32> = -8..8;

/// Runs this version of the game
///
/// # Returns
///
/// `Ok(())` if nothing goes wrong, else `Err(Box<dyn Error>>)`
pub async fn run() -> Result<(), Box<dyn Error>> {
	info!("Program start");

	let tick_rate: Duration = Duration::from_secs_f32(1.0 / TPS);
	let mut last_tick: Instant = Instant::now();
	let mut accumlator: Duration = Duration::ZERO;
	info!("Tick rate init");

	let mut enigo: Enigo = Enigo::new(&Settings::default())?;
	info!("Enigo init");

	let mut player: Player = Player::default();
	let textures: Texture = Texture::new().await?;
	let mut world: World = World::new(&textures);
	let mut running: bool = false;
	info!("Game var init");

	srand(now() as u64);
	info!("srand done");

	macroquad::texture::build_textures_atlas();
	info!("Atlas init");

	set_cursor_grab(true);
	show_mouse(false);
	info!("mouse init");

	let (ww, wh) = enigo.main_display()?;
	let window_width: f32 = ww as f32;
	let window_height: f32 = wh as f32;
	let centre_x: f32 = window_width / 2.0;
	let centre_y: f32 = window_height / 2.0;
	info!("Get window width and height");

	info!("Game start");
	loop {
		if is_key_pressed(KeyCode::Escape) {
			info!("Detect esc, game stopping");
			break;
		}

		let elapsed: Duration = last_tick.elapsed();
		last_tick = Instant::now();
		accumlator += elapsed;

		if is_any_key_down() {
			running = true;
		}

		if running {
			while accumlator >= tick_rate {
				game_tick(&mut player, &world);
				accumlator -= tick_rate;
			}
		} else {
			accumlator = Duration::ZERO;
		}

		player.camera_move(centre_x, centre_y, &mut enigo)?;
		render(&player, &mut world);

		next_frame().await;
	}

	info!("Game ends");
	Ok(())
}

/// Returns the macroquad config for this version
///
/// # Returns
///
/// The macroquad config for this version
pub fn conf() -> Conf {
	Conf {
		window_title: "CraftRust: Cave Game Tech Test".to_string(),
		fullscreen: true,
		window_resizable: false,
		sample_count: 1,
		..Default::default()
	}
}

/// The code that runs every game tick
///
/// # Arguments
///
/// * `player` - the player who we're processing
/// * `world` - the world where we're interacting
fn game_tick(player: &mut Player, world: &World) {
	player.move_player(world);
	player.r_key_hand();
}
