# Todo

## [Cave Game Tech Test](https://minecraft.wiki/w/Cave_game_tech_test)

### Blocks

- [x] Air
- [x] Grass
- [x] Rock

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

### Bugs and improvements

### Before Commit

- [ ] Check all the docs are correct

## [rd-132211](https://minecraft.wiki/w/Java_Edition_pre-Classic_rd-132211)

_Will add_

## Any time in the future

### `t\render.rs`

- [ ] Fix the frame rate
