use super::*;

pub(crate) const ALL_MOB_KINDS: [MobKind; 43] = [
    MobKind::Sheep,
    MobKind::Cow,
    MobKind::Pig,
    MobKind::Chicken,
    MobKind::Wolf,
    MobKind::Zombie,
    MobKind::Skeleton,
    MobKind::Creeper,
    MobKind::Spider,
    MobKind::Horse,
    MobKind::Cat,
    MobKind::Villager,
    MobKind::IronGolem,
    MobKind::Bee,
    MobKind::Fox,
    MobKind::Squid,
    MobKind::Dolphin,
    MobKind::Turtle,
    MobKind::CaveSpider,
    MobKind::Witch,
    MobKind::Slime,
    MobKind::Phantom,
    MobKind::Drowned,
    MobKind::Pillager,
    MobKind::Warden,
    MobKind::Piglin,
    MobKind::ZombifiedPiglin,
    MobKind::Ghast,
    MobKind::Blaze,
    MobKind::MagmaCube,
    MobKind::WitherSkeleton,
    MobKind::Strider,
    MobKind::Hoglin,
    MobKind::Wither,
    MobKind::Moa,
    MobKind::Aerwhale,
    MobKind::Zephyr,
    MobKind::Valkyrie,
    MobKind::SunSpirit,
    MobKind::Enderman,
    MobKind::Shulker,
    MobKind::Endermite,
    MobKind::EnderDragon,
];
pub(crate) const MOB_SHEEP_ZH: &str = "绵羊";
pub(crate) const MOB_COW_ZH: &str = "奶牛";
pub(crate) const MOB_PIG_ZH: &str = "粉红猪";
pub(crate) const MOB_CHICKEN_ZH: &str = "小鸡";
pub(crate) const MOB_WOLF_ZH: &str = "森林狼";
pub(crate) const MOB_ZOMBIE_ZH: &str = "僵尸";
pub(crate) const MOB_SKELETON_ZH: &str = "骷髅";
pub(crate) const MOB_CREEPER_ZH: &str = "苦力怕";
pub(crate) const MOB_SPIDER_ZH: &str = "蜘蛛";
pub(crate) const MOB_HORSE_ZH: &str = "骏马";
pub(crate) const MOB_CAT_ZH: &str = "猫咪";
pub(crate) const MOB_VILLAGER_ZH: &str = "村民";
pub(crate) const MOB_IRON_GOLEM_ZH: &str = "铁傀儡";
pub(crate) const MOB_BEE_ZH: &str = "蜜蜂";
pub(crate) const MOB_FOX_ZH: &str = "赤狐";
pub(crate) const MOB_SQUID_ZH: &str = "鱿鱼";
pub(crate) const MOB_DOLPHIN_ZH: &str = "海豚";
pub(crate) const MOB_TURTLE_ZH: &str = "海龟";
pub(crate) const MOB_CAVE_SPIDER_ZH: &str = "洞穴蜘蛛";
pub(crate) const MOB_WITCH_ZH: &str = "女巫";
pub(crate) const MOB_SLIME_ZH: &str = "史莱姆";
pub(crate) const MOB_PHANTOM_ZH: &str = "幻翼";
pub(crate) const MOB_DROWNED_ZH: &str = "溺尸";
pub(crate) const MOB_PILLAGER_ZH: &str = "掠夺者";
pub(crate) const MOB_WARDEN_ZH: &str = "监守者";
pub(crate) const MOB_PIGLIN_ZH: &str = "猪灵";
pub(crate) const MOB_ZOMBIFIED_PIGLIN_ZH: &str = "僵尸猪灵";
pub(crate) const MOB_GHAST_ZH: &str = "恶魂";
pub(crate) const MOB_BLAZE_ZH: &str = "烈焰人";
pub(crate) const MOB_MAGMA_CUBE_ZH: &str = "岩浆怪";
pub(crate) const MOB_WITHER_SKELETON_ZH: &str = "凋灵骷髅";
pub(crate) const MOB_STRIDER_ZH: &str = "炽足兽";
pub(crate) const MOB_HOGLIN_ZH: &str = "疣猪兽";
pub(crate) const MOB_WITHER_ZH: &str = "凋灵";
pub(crate) const MOB_MOA_ZH: &str = "恐鸟";
pub(crate) const MOB_AERWHALE_ZH: &str = "天鲸";
pub(crate) const MOB_ZEPHYR_ZH: &str = "和风灵";
pub(crate) const MOB_VALKYRIE_ZH: &str = "女武神";
pub(crate) const MOB_SUN_SPIRIT_ZH: &str = "太阳之灵";
pub(crate) const MOB_ENDERMAN_ZH: &str = "末影人";
pub(crate) const MOB_SHULKER_ZH: &str = "潜影贝";
pub(crate) const MOB_ENDERMITE_ZH: &str = "末影螨";
pub(crate) const MOB_ENDER_DRAGON_ZH: &str = "末影龙";
pub(crate) const MOB_NAME_TABLE: &[(&str, MobKind)] = &[
    ("sheep", MobKind::Sheep),
    ("cow", MobKind::Cow),
    ("pig", MobKind::Pig),
    ("chicken", MobKind::Chicken),
    ("wolf", MobKind::Wolf),
    ("zombie", MobKind::Zombie),
    ("skeleton", MobKind::Skeleton),
    ("creeper", MobKind::Creeper),
    ("spider", MobKind::Spider),
    ("horse", MobKind::Horse),
    ("cat", MobKind::Cat),
    ("villager", MobKind::Villager),
    ("iron_golem", MobKind::IronGolem),
    ("irongolem", MobKind::IronGolem),
    ("golem", MobKind::IronGolem),
    ("bee", MobKind::Bee),
    ("fox", MobKind::Fox),
    ("squid", MobKind::Squid),
    ("dolphin", MobKind::Dolphin),
    ("turtle", MobKind::Turtle),
    ("cave_spider", MobKind::CaveSpider),
    ("cavespider", MobKind::CaveSpider),
    ("witch", MobKind::Witch),
    ("slime", MobKind::Slime),
    ("phantom", MobKind::Phantom),
    ("drowned", MobKind::Drowned),
    ("pillager", MobKind::Pillager),
    ("warden", MobKind::Warden),
    ("piglin", MobKind::Piglin),
    ("zombified_piglin", MobKind::ZombifiedPiglin),
    ("zombifiedpiglin", MobKind::ZombifiedPiglin),
    ("zombie_piglin", MobKind::ZombifiedPiglin),
    ("pigman", MobKind::ZombifiedPiglin),
    ("ghast", MobKind::Ghast),
    ("blaze", MobKind::Blaze),
    ("magma_cube", MobKind::MagmaCube),
    ("magmacube", MobKind::MagmaCube),
    ("wither_skeleton", MobKind::WitherSkeleton),
    ("witherskeleton", MobKind::WitherSkeleton),
    ("strider", MobKind::Strider),
    ("hoglin", MobKind::Hoglin),
    ("wither", MobKind::Wither),
    ("moa", MobKind::Moa),
    ("aerwhale", MobKind::Aerwhale),
    ("zephyr", MobKind::Zephyr),
    ("valkyrie", MobKind::Valkyrie),
    ("sun_spirit", MobKind::SunSpirit),
    ("sunspirit", MobKind::SunSpirit),
    ("enderman", MobKind::Enderman),
    ("shulker", MobKind::Shulker),
    ("endermite", MobKind::Endermite),
    ("ender_dragon", MobKind::EnderDragon),
    ("enderdragon", MobKind::EnderDragon),
    ("dragon", MobKind::EnderDragon),
    (MOB_SHEEP_ZH, MobKind::Sheep),
    (MOB_COW_ZH, MobKind::Cow),
    (MOB_PIG_ZH, MobKind::Pig),
    (MOB_CHICKEN_ZH, MobKind::Chicken),
    (MOB_WOLF_ZH, MobKind::Wolf),
    (MOB_ZOMBIE_ZH, MobKind::Zombie),
    (MOB_SKELETON_ZH, MobKind::Skeleton),
    (MOB_CREEPER_ZH, MobKind::Creeper),
    (MOB_SPIDER_ZH, MobKind::Spider),
    (MOB_HORSE_ZH, MobKind::Horse),
    (MOB_CAT_ZH, MobKind::Cat),
    (MOB_VILLAGER_ZH, MobKind::Villager),
    (MOB_IRON_GOLEM_ZH, MobKind::IronGolem),
    (MOB_BEE_ZH, MobKind::Bee),
    (MOB_FOX_ZH, MobKind::Fox),
    (MOB_SQUID_ZH, MobKind::Squid),
    (MOB_DOLPHIN_ZH, MobKind::Dolphin),
    (MOB_TURTLE_ZH, MobKind::Turtle),
    (MOB_CAVE_SPIDER_ZH, MobKind::CaveSpider),
    (MOB_WITCH_ZH, MobKind::Witch),
    (MOB_SLIME_ZH, MobKind::Slime),
    (MOB_PHANTOM_ZH, MobKind::Phantom),
    (MOB_DROWNED_ZH, MobKind::Drowned),
    (MOB_PILLAGER_ZH, MobKind::Pillager),
    (MOB_WARDEN_ZH, MobKind::Warden),
    (MOB_PIGLIN_ZH, MobKind::Piglin),
    (MOB_ZOMBIFIED_PIGLIN_ZH, MobKind::ZombifiedPiglin),
    (MOB_GHAST_ZH, MobKind::Ghast),
    (MOB_BLAZE_ZH, MobKind::Blaze),
    (MOB_MAGMA_CUBE_ZH, MobKind::MagmaCube),
    (MOB_WITHER_SKELETON_ZH, MobKind::WitherSkeleton),
    (MOB_STRIDER_ZH, MobKind::Strider),
    (MOB_HOGLIN_ZH, MobKind::Hoglin),
    (MOB_WITHER_ZH, MobKind::Wither),
    (MOB_MOA_ZH, MobKind::Moa),
    (MOB_AERWHALE_ZH, MobKind::Aerwhale),
    (MOB_ZEPHYR_ZH, MobKind::Zephyr),
    (MOB_VALKYRIE_ZH, MobKind::Valkyrie),
    (MOB_SUN_SPIRIT_ZH, MobKind::SunSpirit),
    (MOB_ENDERMAN_ZH, MobKind::Enderman),
    (MOB_SHULKER_ZH, MobKind::Shulker),
    (MOB_ENDERMITE_ZH, MobKind::Endermite),
    (MOB_ENDER_DRAGON_ZH, MobKind::EnderDragon),
];
pub(crate) const MOB_DESPAWN_RADIUS: f32 = 72.0;
pub(crate) const MOB_BOSS_DESPAWN_RADIUS: f32 = 220.0;
pub(crate) const MOB_CRYSTAL_HEAL_RANGE: f32 = 42.0;
pub(crate) const MOB_CRYSTAL_HEAL_RATE: f32 = 3.0;
pub(crate) const MOB_CRYSTAL_SHOCK_RANGE: f32 = 52.0;
pub(crate) const MOB_CRYSTAL_SHOCK_DAMAGE: f32 = 20.0;
pub(crate) const MOB_INVISIBLE_DETECT_SCALE: f32 = 0.30;
pub(crate) const MOB_SPLIT_SCALE_THRESHOLD: f32 = 0.6;
pub(crate) const MOB_SPLIT_CHILD_SCALE: f32 = 0.5;
pub(crate) const MOB_RENDER_DIST_NORMAL: f32 = 68.0;
pub(crate) const MOB_RENDER_DIST_GIANT: f32 = 148.0;
pub(crate) const MOB_DEFAULT_FINISH: [u8; 3] = [10, 168, 0];
pub(crate) const MOB_METAL_FINISH: [u8; 3] = [160, 86, 0];
pub(crate) const MOB_GLOW_FINISH: [u8; 3] = [10, 96, 220];
pub(crate) const MOB_SOLAR_FINISH: [u8; 3] = [30, 64, 245];
