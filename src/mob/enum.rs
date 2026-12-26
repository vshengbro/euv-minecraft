/// Behavioral faction determining AI hostility and player interaction.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MobFaction {
    /// Peaceful non-hostile animal that flees when injured.
    Passive = 0,
    /// Neutral creature that retaliates when provoked.
    Neutral = 1,
    /// Tameable companion that follows and defends the player.
    Tameable = 2,
    /// Interactive villager NPC offering Emerald trade deals.
    Trader = 3,
    /// Aggressive enemy attacking the player on sight.
    Hostile = 4,
    /// Legendary multi-phase dimensional Boss displaying a top health bar.
    Boss = 5,
}

/// Visual theme for the HUD top Boss Health Bar.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum BossBarStyle {
    /// Magenta-purple End Dragon health bar.
    EnderDragon = 0,
    /// Obsidian-crimson Wither Boss health bar.
    Wither = 1,
    /// Radiant gold-azure Sun Spirit Boss health bar.
    SunSpirit = 2,
    /// Deep-teal Warden mini-boss alert bar.
    Warden = 3,
}

/// Ranged projectile or breath attack launched by a mob or boss.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MobProjectileKind {
    /// Wooden skeleton arrow.
    Arrow = 0,
    /// Explosive Ghast fireball.
    GhastFireball = 1,
    /// Incendiary Blaze flame bolt.
    BlazeBolt = 2,
    /// Explosive Wither Boss skull projectile.
    WitherSkull = 3,
    /// Violet Ender Dragon breath orb.
    DragonBreath = 4,
    /// Blazing Sun Spirit celestial solar flare.
    SolarFlare = 5,
    /// Homing Shulker levitation bullet.
    ShulkerBullet = 6,
    /// Throwable Witch splash poison/harming potion.
    WitchPotion = 7,
    /// Piercing Deep Dark Warden sonic boom pulse.
    SonicBoom = 8,
    /// Knockback Zephyr cloud gust snowball.
    ZephyrGust = 9,
}

/// Species of living 3D mobs and dimensional bosses populating the four realms.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MobKind {
    /// Woolly grazing Overworld sheep.
    Sheep = 0,
    /// Gentle leather and beef Overworld cow.
    Cow = 1,
    /// Pink snouted Overworld pig.
    Pig = 2,
    /// Feathered flapping Overworld chicken.
    Chicken = 3,
    /// Tameable loyal woodland wolf.
    Wolf = 4,
    /// Nocturnal undead Overworld zombie.
    Zombie = 5,
    /// Bow-wielding undead Overworld skeleton.
    Skeleton = 6,
    /// Silent explosive green creeper.
    Creeper = 7,
    /// Agile red-eyed climbing spider.
    Spider = 8,
    /// Swift rideable plains steed.
    Horse = 9,
    /// Agile village feline scaring creepers.
    Cat = 10,
    /// Interactive Emerald-trading village merchant.
    Villager = 11,
    /// Towering metallic village protector golem.
    IronGolem = 12,
    /// Fuzzy hovering meadow honeybee.
    Bee = 13,
    /// Clever auburn woodland fox.
    Fox = 14,
    /// Eight-tentacled aquatic ocean squid.
    Squid = 15,
    /// Playful fast-swimming ocean dolphin.
    Dolphin = 16,
    /// Shelled coastal sea turtle.
    Turtle = 17,
    /// Venomous compact blue-black cave spider.
    CaveSpider = 18,
    /// Potion-brewing nocturnal swamp witch.
    Witch = 19,
    /// Translucent bouncing green slime that splits on defeat.
    Slime = 20,
    /// Swooping nocturnal winged phantom sky predator.
    Phantom = 21,
    /// Aquatic trident-bearing undead drowned.
    Drowned = 22,
    /// Crossbow-armed raiding pillager.
    Pillager = 23,
    /// Towering blind Deep Dark sonic-boom guardian.
    Warden = 24,
    /// Gold-loving Nether fortress piglin warrior.
    Piglin = 25,
    /// Neutral golden-sword zombified piglin.
    ZombifiedPiglin = 26,
    /// Huge hovering weeping Nether fireball ghast.
    Ghast = 27,
    /// Hovering fiery rod-ringed Nether Fortress blaze.
    Blaze = 28,
    /// Springy glowing volcanic Nether magma cube.
    MagmaCube = 29,
    /// Tall charred Nether Fortress wither skeleton.
    WitherSkeleton = 30,
    /// Lava-walking warm Nether strider.
    Strider = 31,
    /// Tusked Crimson Forest charging hoglin.
    Hoglin = 32,
    /// Legendary three-headed flying Wither Boss.
    Wither = 33,
    /// Graceful crested Heaven Aether flightless sky bird.
    Moa = 34,
    /// Majestic giant floating celestial sky whale.
    Aerwhale = 35,
    /// Floating cloud-spirit firing knockback wind gusts.
    Zephyr = 36,
    /// Golden-winged Heaven sanctuary knight.
    Valkyrie = 37,
    /// Legendary blazing celestial Sun Spirit Boss.
    SunSpirit = 38,
    /// Tall void-black teleporting Enderman.
    Enderman = 39,
    /// Armored End City turret firing levitation bullets.
    Shulker = 40,
    /// Scurrying violet dimensional Endermite.
    Endermite = 41,
    /// Legendary multi-segment flapping Ender Dragon Boss.
    EnderDragon = 42,
}
