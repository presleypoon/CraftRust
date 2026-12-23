<!-- markdownlint-disable MD007 MD024 MD025 MD036 -->
# Preclassic

## [Cave Game Tech Test](https://minecraft.wiki/w/Cave_game_tech_test)

### Blocks

- [x] Air
- [x] Grass
- [x] Stone

### Non-mob entities

#### Player

- [x] Add collision
- [x] Has a height of 1.7 blocks
- [x] Move

### World generation

#### Chunks

- [x] The size of each chunk are 16x16
- [x] The player spawns in a 256×64×256 tile map
- [x] It was possible to fall out of the world, but it would not kill the player

### Gameplay

#### Controls

- [x] WASD key use for movement
- [x] Space key for jumping
- [x] Holding down R causes the player to respawn in a random X and Z coordinate at Y=74 every game tick
- [x] If the player falls into the void, they fall indefinitely until they press R

### General

#### Light

- [x] The lighting engine in Classic and pre-Classic was simple, with only 2 light levels, bright and dark
- [x] "Sunlight" is emitted by the top edge of the map and hits any block that is under it, regardless of distance It passes through transparent blocks to light blocks underneath
- [x] Blocks that do not receive light are in a dim shadow that remains at the same level of brightness no matter how far they are from a light source

## [rd-132211](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-132211)

### Additions

#### Gameplay

##### Controls

- [ ] Placing and destroying blocks
	- [ ] Left-click places a block. Right-click destroys a block
	- [ ] Blocks cannot be placed beyond the world boundary
	- [ ] The build limit is Y=64
	- [ ] Added a flashing white overlay highlighting the face of the targeted block when hovering with the mouse
- [ ] The level is saved when RETURN or NUMPAD ENTER is pressed or when the game is exited.

### Changes

#### World Generation

##### General

- [ ] Level generation was redesigned from the irregular terrain shown in [Cave Game Tech Test](https://minecraft.wiki/w/Cave_game_tech_test) to produce a completely flat world, similar to a modern superflat world
- [ ] Terrain generates from Y=0 to Y=43
- [ ] Space below Y=0 is empty
- [ ] Rename "Cobblestone" to Stone (like the real game in this version)
- [ ] Top layer at Y=43 consists of grass blocks, while all lower terrain consists of cobblestone.

##### Non-mob entities

###### Player

- [ ] Increased hitbox height to 1.8 blocks tall

### Removals

#### World Generation

##### Cave

- [ ] No longer generate

## [rd-132328](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-132328)

### Additions

#### Mobs

##### Mobs

- [ ] Run randomly around the map, flailing their arms with no proper AI or movement animation
- [ ] The first mob to be added into the game
- [ ] 100 spawn at random position upon world generation and loading
- [ ] Does not save into  `level.dat` file
	- [ ] Once the world is closed and reopened, all mobs previously there would have despawned and new ones would spawn in
- [ ] Are referred to as zombies in the code
- [ ] Their texture is now known as Steve

#### General

##### World Spawn

- [ ] The player is supposed to slowly rise up to the ground level if they spawn under the world. However it is impossible to spawn under the world without modding, hence why it is unused

## [rd-20090515](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-20090515)

### Additions

#### Blocks

##### Cobblestone

- [ ] Recycles the previous texture for rock. although with modified contrast

##### Dirt

- [ ] Generate under grass blocks
- [ ] Transforms to grass when next to a grass block

##### Planks

- [ ] A new wood-type block

#### Gameplay

##### Controls

- [ ] Crosshair (+)
	- [ ] In this version, it was very thin
- [ ] Block placed using the number keys 1 to 4
	- [ ] The currently selecte building block now displays in the top-right corner of the screen
- [ ] Presses `G` to spawns mobs

##### General

- [ ] Supports for different block types and dynamic blocks
- [ ] A subtle layer of fog can now be seen in the distance of lit block surfaces

### Changes

#### Blocks

##### Grass Block

- [ ] Grass blocks become dirt over time when they have no light or when a block is on top of it.
- [ ] Removed the ability to place glass blocks directly

#### Stone

- [ ] Texture changed from cobblestone

#### Mobs

##### Mob

- [ ] Reduced the number of mobs who spawn from 100 to 10
- [ ] Mobs who fall below level Y = -100 are now removed from the world
- [ ] Mobs now appear darker when in shade

#### Non-mob entities

##### Player

- [ ] Moving is much slower when in midair

#### World Generation

##### General

- [ ] Bumps may now appear, making hills and sometimes cliffs

#### General

##### Light

- [ ] Shadoews have been brightened

### Technical

#### Level Generation

- [ ] Unless a `level.dat` from an older version is launched, the world is no longer flat

## [rd-160052](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-160052)

### Additions

#### General

##### Particles

- [ ] Added blocks particles entities
	- [ ] Appear when blocks are broken
	- [ ] Falls to the ground before disappearing
	- [ ] Exactly 64 particles are generated when a block is broken

## [rd-161348](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-161348)

### Additions

#### Blocks

##### Saplings

- [ ] Press 6 to select it

# Classic

_Will add_

# Indev

_Will add_

# Infdev

_Will add_

# Alpha

_Will add_

# Beta

_Will add_

# Full Release

_Will add_

# Any time in the future

## `t\render.rs`

- [ ] Fix the frame rate
