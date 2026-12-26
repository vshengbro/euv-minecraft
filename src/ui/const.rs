use super::*;

pub(crate) const MENU_BADGE_ZH: &str = "METAL PBR · 实时体素光影无限世界";
pub(crate) const MENU_TITLE_EN: &str = "EUVCRAFT";
pub(crate) const MENU_SUBTITLE_ZH: &str =
    "四维世界(主世界/地狱/天堂/末地) · 全生物Boss · 全套合成附魔酿造";
pub(crate) const MENU_FOOTER_ZH: &str =
    "Enter 快速进入 · 支持传送门、工作台、附魔台、酿造台、铁砧、锻造台与村民交易";
pub(crate) const MENU_FOOTER_TOUCH_ZH: &str = "点选模式立即进入 · 触控与桌面双端自适应";
pub(crate) const BTN_WORLD_SELECT_ZH: &str = "单人游戏 · 世界存档";
pub(crate) const BTN_START_SURVIVAL_ZH: &str = "快速生存冒险";
pub(crate) const BTN_RESUME_ZH: &str = "继续游戏";
pub(crate) const BTN_SAVE_WORLD_ZH: &str = "立即保存存档";
pub(crate) const BTN_TOGGLE_MODE_ZH: &str = "切换游戏模式";
pub(crate) const BTN_SETTINGS_ZH: &str = "画质与系统设置";
pub(crate) const BTN_CONTROLS_ZH: &str = "按键与操作指南";
pub(crate) const BTN_RETURN_MAIN_ZH: &str = "保存并返回主菜单";
pub(crate) const BTN_QUIT_ZH: &str = "退出游戏";
pub(crate) const BTN_BACK_ZH: &str = "返回";
pub(crate) const BTN_PLAY_WORLD_ZH: &str = "进入选中世界";
pub(crate) const BTN_CREATE_WORLD_ZH: &str = "新建世界";
pub(crate) const BTN_RENAME_WORLD_ZH: &str = "重命名";
pub(crate) const BTN_DELETE_WORLD_ZH: &str = "删除";
pub(crate) const BTN_CONFIRM_CREATE_ZH: &str = "创建并开始游戏";
pub(crate) const BTN_RANDOM_SEED_ZH: &str = "随机种子";
pub(crate) const WORLDS_TITLE_ZH: &str = "选择世界存档";
pub(crate) const WORLDS_SUB_ZH: &str = "持久化存储世界种子、方块修改、背包装备、熔炉与储物箱";
pub(crate) const WORLDS_EMPTY_ZH: &str = "暂无存档世界，点击下方「新建世界」开始冒险";
pub(crate) const CREATE_TITLE_ZH: &str = "创建新世界";
pub(crate) const CREATE_SUB_ZH: &str = "输入世界名称与种子（直接键盘输入 / Backspace 删除）";
pub(crate) const CREATE_NAME_LABEL_ZH: &str = "世界名称";
pub(crate) const CREATE_SEED_LABEL_ZH: &str = "世界种子";
pub(crate) const CREATE_MODE_LABEL_ZH: &str = "游戏模式";
pub(crate) const CREATE_GEN_LABEL_ZH: &str = "地形类型";
pub(crate) const PAUSE_TITLE_ZH: &str = "游戏已暂停";
pub(crate) const PAUSE_FOOTER_ZH: &str = "按 Esc 键继续 · 暂停时自动持久化当前世界";
pub(crate) const SETTINGS_TITLE_ZH: &str = "画质与系统设置";
pub(crate) const SETTINGS_SUB_ZH: &str = "实时调整视距、光影色调、FOV、灵敏度、天气与小地图";
pub(crate) const SET_RADIUS_LABEL_ZH: &str = "视距半径（区块）";
pub(crate) const SET_FOV_LABEL_ZH: &str = "视野角度（FOV）";
pub(crate) const SET_SHADER_LABEL_ZH: &str = "光影色调预设";
pub(crate) const SET_SENS_LABEL_ZH: &str = "视角操控灵敏度";
pub(crate) const SET_AUDIO_LABEL_ZH: &str = "空间音频音效";
pub(crate) const SET_WEATHER_LABEL_ZH: &str = "实时动态天气";
pub(crate) const SET_TIME_LABEL_ZH: &str = "当前昼夜时段";
pub(crate) const SET_MINIMAP_LABEL_ZH: &str = "小地图与顶部罗盘";
pub(crate) const SET_TOUCH_LABEL_ZH: &str = "移动端触控界面";
pub(crate) const SET_AUDIO_ON_ZH: &str = "已开启";
pub(crate) const SET_AUDIO_OFF_ZH: &str = "已静音";
pub(crate) const SET_MINIMAP_ON_ZH: &str = "显示";
pub(crate) const SET_MINIMAP_OFF_ZH: &str = "隐藏";
pub(crate) const TOUCH_MODE_AUTO_ZH: &str = "自动适配";
pub(crate) const TOUCH_MODE_ON_ZH: &str = "强制开启";
pub(crate) const TOUCH_MODE_OFF_ZH: &str = "桌面键鼠";
pub(crate) const CONTROLS_TITLE_ZH: &str = "操作指南";
pub(crate) const CONTROLS_SUB_ZH: &str = "桌面键鼠、容器交互与移动端触控操作一览";
pub(crate) const CONTROLS_LEFT_HEADER_ZH: &str = "移动、挖掘与交互";
pub(crate) const CONTROLS_RIGHT_HEADER_ZH: &str = "背包、容器与快捷键";
pub(crate) const CONTROLS_LEFT_LINES_ZH: [&str; 7] = [
    "W A S D / Shift      移动角色 / 疾跑加速",
    "Space / 双击 Space   跳跃·游泳 / 创造·旁观飞行",
    "Ctrl                 潜行防坠崖 / 飞行下降",
    "鼠标左键             工具挖掘（带裂纹）/ 近战攻击",
    "鼠标右键             放置 / 工作台·熔炉·箱子·床 / 进食",
    "长按右键（持弓）     蓄力拉弓 · 松开发射暴击箭",
    "Esc / F3 / F5        暂停菜单 / 调试信息 / 切换视角",
];
pub(crate) const CONTROLS_RIGHT_LINES_ZH: [&str; 7] = [
    "E                    打开 36格背包 + 2x2 合成与装备栏",
    "左键 / 右键 / Shift  拾取交换 / 拆分一半 / 快速转移",
    "1-9 / 滚轮 / F / Q   快捷栏 / 副手切换 / 丢弃物品",
    "N / P / [ ]          开关小地图 / 手动存档 / 调整视距",
    "G / V / M / U        切换昼夜 / 切换天气 / 切模式 / 静音",
    "T 或 /               打开命令栏（/save /gamemode 等）",
    "移动端摇杆与图标按键  全向移动、滑动视角、挖掘放置",
];
pub(crate) const UI_F3_TITLE: &str = "EuvCraft 1.21+ (Infinite Voxel PBR · BFS Light · Persistent)";
pub(crate) const UI_NONE_ZH: &str = "无";
pub(crate) const UI_INVENTORY_TITLE: &str = "背包与随身合成 (左键移动 / 右键拆分 / Shift快移)";
pub(crate) const UI_INVENTORY_TITLE_SHORT: &str = "背包与随身合成";
pub(crate) const UI_TABLE_TITLE: &str = "工作台 3x3 合成与配方书";
pub(crate) const UI_TABLE_TITLE_SHORT: &str = "工作台 3x3";
pub(crate) const UI_FURNACE_TITLE: &str = "熔炉冶炼 (原料 / 燃料 / 产物)";
pub(crate) const UI_FURNACE_TITLE_SHORT: &str = "熔炉冶炼";
pub(crate) const UI_CHEST_TITLE: &str = "储物箱 (27格容器)";
pub(crate) const UI_CHEST_TITLE_SHORT: &str = "储物箱";
pub(crate) const UI_BREWING_TITLE: &str = "酿造台 (烈焰粉供能 · 药水炼制)";
pub(crate) const UI_BREWING_TITLE_SHORT: &str = "酿造台";
pub(crate) const UI_ENCHANT_TITLE: &str = "附魔台 (装备 + 青金石 · 书架加成)";
pub(crate) const UI_ENCHANT_TITLE_SHORT: &str = "附魔台";
pub(crate) const UI_ANVIL_TITLE: &str = "铁砧 (修复 / 附魔合并)";
pub(crate) const UI_ANVIL_TITLE_SHORT: &str = "铁砧";
pub(crate) const UI_SMITHING_TITLE: &str = "锻造台 (下界合金 / 重力圣装升级)";
pub(crate) const UI_SMITHING_TITLE_SHORT: &str = "锻造台";
pub(crate) const UI_STONECUTTER_TITLE: &str = "切石机 (精密石材雕琢)";
pub(crate) const UI_STONECUTTER_TITLE_SHORT: &str = "切石机";
pub(crate) const UI_TRADING_TITLE: &str = "村民交易所 (绿宝石物物交换)";
pub(crate) const UI_TRADING_TITLE_SHORT: &str = "村民交易";
pub(crate) const UI_BREW_REAGENT_ZH: &str = "药材";
pub(crate) const UI_BREW_FUEL_ZH: &str = "烈焰粉";
pub(crate) const UI_BREW_BOTTLES_ZH: &str = "药瓶 (3格)";
pub(crate) const UI_BREW_HINT_ZH: &str =
    "水瓶+下界疣→粗制药水，再加金西瓜/糖/烈焰粉/岩浆膏/金萝卜/恶魂泪";
pub(crate) const UI_ENCHANT_ITEM_ZH: &str = "装备";
pub(crate) const UI_ENCHANT_LAPIS_ZH: &str = "青金石";
pub(crate) const UI_ENCHANT_HINT_ZH: &str = "放入工具/武器/护甲/书 + 青金石，点击右侧附魔条目";
pub(crate) const UI_ANVIL_LEFT_ZH: &str = "主装备";
pub(crate) const UI_ANVIL_RIGHT_ZH: &str = "材料/附魔书";
pub(crate) const UI_ANVIL_OUT_ZH: &str = "锻造结果";
pub(crate) const UI_ANVIL_HINT_ZH: &str = "修复耐久、合并同类附魔或打入附魔书";
pub(crate) const UI_SMITH_BASE_ZH: &str = "钻石/紫晶装";
pub(crate) const UI_SMITH_INGOT_ZH: &str = "合金/重力锭";
pub(crate) const UI_SMITH_OUT_ZH: &str = "进阶圣装";
pub(crate) const UI_SMITH_HINT_ZH: &str =
    "钻石装+下界合金锭→合金装 · 钻石/紫晶装+重力圣锭→重力圣装";
pub(crate) const UI_CUTTER_IN_ZH: &str = "原石材";
pub(crate) const UI_CUTTER_HINT_ZH: &str = "放入原石/黑石/神圣石/末地石，点击右侧切石样式";
pub(crate) const UI_TRADING_HINT_ZH: &str = "点击交易行即可使用绿宝石或材料与村民实时成交";
pub(crate) const UI_DIM_BAR_OVERWORLD: &str = "主世界";
pub(crate) const UI_DIM_BAR_NETHER: &str = "地狱";
pub(crate) const UI_DIM_BAR_HEAVEN: &str = "天堂";
pub(crate) const UI_DIM_BAR_END: &str = "末地";
pub(crate) const UI_ENCHANT_EMPTY_ZH: &str = "请放入可附魔装备或书";
pub(crate) const UI_CUTTER_EMPTY_ZH: &str = "请放入石材方块";
pub(crate) const UI_TOGGLE_RECIPES_ZH: &str = "配方书";
pub(crate) const UI_TOGGLE_CATALOG_ZH: &str = "物品库";
pub(crate) const UI_TOGGLE_SLOTS_ZH: &str = "背包";
pub(crate) const MAX_TOUCH_CONTACTS: usize = 8;
pub(crate) const UI_RECIPE_BOOK_TITLE: &str = "配方书 (点击快捷合成)";
pub(crate) const UI_ARMOR_HEADER_ZH: &str = "护甲与副手";
pub(crate) const UI_CRAFT_GRID_HEADER_ZH: &str = "合成格";
pub(crate) const UI_FURNACE_IN_ZH: &str = "原料";
pub(crate) const UI_FURNACE_FUEL_ZH: &str = "燃料";
pub(crate) const UI_FURNACE_OUT_ZH: &str = "产物";
pub(crate) const UI_CREATIVE_PICKER_ZH: &str = "创造物品目录 (点击拿取)";
pub(crate) const UI_DEFAULT_WORLD_NAME_ZH: &str = "我的新世界";
pub(crate) const UI_CAT_ALL_ZH: &str = "全部";
pub(crate) const UI_ARMOR_SLOT_TAGS: [&str; 4] = ["头", "胸", "腿", "靴"];
pub(crate) const UI_OFFHAND_TAG_ZH: &str = "副";
pub(crate) const UI_BACKPACK_TAG_ZH: &str = "背包 (27格)";
pub(crate) const UI_FURNACE_HINT_ZH: &str = "放入矿石/生肉 + 煤炭/木板自动冶炼";
pub(crate) const UI_CHEST_HINT_ZH: &str = "左键拾放 · 右键拆分 · Shift快速存取";
pub(crate) const UI_RENAME_TITLE_ZH: &str = "重命名世界";
pub(crate) const UI_RENAME_CONFIRM_ZH: &str = "保存名称";
pub(crate) const UI_CMD_HELP_HINT: &str = "命令: /tp nether|heaven|end|overworld /summon <mob> /give <item> /gamemode /time /weather /fly /heal /save";
pub(crate) const UI_CMD_EMPTY: &str = "空命令";
pub(crate) const UI_CMD_GAMEMODE_USAGE: &str =
    "用法: /gamemode creative | survival | hardcore | spectator";
pub(crate) const UI_CMD_TIME_USAGE: &str = "用法: /time set day|noon|sunset|night|<ticks>";
pub(crate) const UI_CMD_WEATHER_USAGE: &str = "用法: /weather clear | rain | thunder";
pub(crate) const UI_CMD_TP_USAGE: &str = "用法: /tp <x> <y> <z> 或 /tp overworld|nether|heaven|end";
pub(crate) const UI_CMD_RADIUS_USAGE: &str = "用法: /radius <4..28>";
pub(crate) const UI_CMD_GIVE_USAGE: &str = "用法: /give sword|netherite|gravitite|trident|crossbow|elytra|flint_and_steel|eye|obsidian|glowstone|brew|enchant|anvil|smith|potion [数量]";
pub(crate) const UI_CMD_SUMMON_USAGE: &str = "用法: /summon ender_dragon|wither|sun_spirit|warden|ghast|blaze|enderman|shulker|villager|iron_golem|horse|wolf|aerwhale|valkyrie ...";
pub(crate) const CMD_GAMEMODE: &str = "gamemode";
pub(crate) const CMD_CREATIVE: &str = "creative";
pub(crate) const CMD_SURVIVAL: &str = "survival";
pub(crate) const CMD_HARDCORE: &str = "hardcore";
pub(crate) const CMD_SPECTATOR: &str = "spectator";
pub(crate) const CMD_TIME: &str = "time";
pub(crate) const CMD_MORNING: &str = "morning";
pub(crate) const CMD_NOON: &str = "noon";
pub(crate) const CMD_SUNSET: &str = "sunset";
pub(crate) const CMD_DUSK: &str = "dusk";
pub(crate) const CMD_NIGHT: &str = "night";
pub(crate) const CMD_MIDNIGHT: &str = "midnight";
pub(crate) const CMD_WEATHER: &str = "weather";
pub(crate) const CMD_CLEAR: &str = "clear";
pub(crate) const CMD_RAIN: &str = "rain";
pub(crate) const CMD_THUNDER: &str = "thunder";
pub(crate) const CMD_SEED: &str = "seed";
pub(crate) const CMD_RADIUS: &str = "radius";
pub(crate) const CMD_GIVE: &str = "give";
pub(crate) const CMD_HEAL: &str = "heal";
pub(crate) const CMD_SETSPAWN: &str = "setspawn";
pub(crate) const CMD_SUMMON: &str = "summon";
pub(crate) const CMD_SAVE: &str = "save";
pub(crate) const CMD_KILL: &str = "kill";
pub(crate) const CMD_OVERWORLD: &str = "overworld";
pub(crate) const CMD_NETHER: &str = "nether";
pub(crate) const CMD_HEAVEN: &str = "heaven";
pub(crate) const CMD_AETHER: &str = "aether";
pub(crate) const CMD_END: &str = "end";
pub(crate) const CMD_GIVE_TABLE: [(&str, HotbarItem); 56] = [
    ("sword", HotbarItem::DiamondSword),
    ("netherite_sword", HotbarItem::NetheriteSword),
    ("gravitite_sword", HotbarItem::GravititeSword),
    ("pickaxe", HotbarItem::DiamondPickaxe),
    ("pick", HotbarItem::DiamondPickaxe),
    ("netherite_pickaxe", HotbarItem::NetheritePickaxe),
    ("gravitite_pickaxe", HotbarItem::GravititePickaxe),
    ("axe", HotbarItem::DiamondAxe),
    ("shovel", HotbarItem::DiamondShovel),
    ("bow", HotbarItem::Bow),
    ("crossbow", HotbarItem::Crossbow),
    ("trident", HotbarItem::Trident),
    ("shield", HotbarItem::Shield),
    ("elytra", HotbarItem::Elytra),
    ("arrow", HotbarItem::Arrow),
    ("flint_and_steel", HotbarItem::FlintAndSteel),
    ("lighter", HotbarItem::FlintAndSteel),
    ("eye", HotbarItem::EyeOfEnder),
    ("eye_of_ender", HotbarItem::EyeOfEnder),
    ("pearl", HotbarItem::EnderPearl),
    ("fire_charge", HotbarItem::FireCharge),
    ("totem", HotbarItem::TotemOfUndying),
    ("apple", HotbarItem::Apple),
    ("golden_apple", HotbarItem::GoldenApple),
    ("bread", HotbarItem::Bread),
    ("steak", HotbarItem::CookedSteak),
    ("beef", HotbarItem::CookedSteak),
    ("food", HotbarItem::CookedSteak),
    ("bucket", HotbarItem::EmptyBucket),
    ("water", HotbarItem::WaterBucket),
    ("water_bucket", HotbarItem::WaterBucket),
    ("lava", HotbarItem::LavaBucket),
    ("lava_bucket", HotbarItem::LavaBucket),
    ("wind", HotbarItem::WindCharge),
    ("wind_charge", HotbarItem::WindCharge),
    ("coal", HotbarItem::Coal),
    ("iron", HotbarItem::IronIngot),
    ("gold", HotbarItem::GoldIngot),
    ("diamond", HotbarItem::Diamond),
    ("emerald", HotbarItem::Emerald),
    ("netherite", HotbarItem::NetheriteIngot),
    ("gravitite", HotbarItem::GravititeIngot),
    ("lapis", HotbarItem::LapisLazuli),
    ("stick", HotbarItem::Stick),
    ("torch", HotbarItem::Block(BlockId::Torch)),
    ("table", HotbarItem::Block(BlockId::CraftingTable)),
    ("furnace", HotbarItem::Block(BlockId::Furnace)),
    ("chest", HotbarItem::Block(BlockId::Chest)),
    ("bed", HotbarItem::Block(BlockId::Bed)),
    ("obsidian", HotbarItem::Block(BlockId::Obsidian)),
    ("glowstone", HotbarItem::Block(BlockId::Glowstone)),
    ("enchant", HotbarItem::Block(BlockId::EnchantingTable)),
    ("brew", HotbarItem::Block(BlockId::BrewingStand)),
    ("anvil", HotbarItem::Block(BlockId::Anvil)),
    ("smith", HotbarItem::Block(BlockId::SmithingTable)),
    ("tnt", HotbarItem::Block(BlockId::Tnt)),
];
pub(crate) const COMPASS_LABELS: [(&str, f32); 8] = [
    ("N", 0.0),
    ("NW", 45.0),
    ("W", 90.0),
    ("SW", 135.0),
    ("S", 180.0),
    ("SE", 225.0),
    ("E", 270.0),
    ("NE", 315.0),
];
pub(crate) const INVENTORY_ALL_ITEMS: [HotbarItem; 72] = [
    HotbarItem::NetheriteSword,
    HotbarItem::GravititeSword,
    HotbarItem::DiamondSword,
    HotbarItem::NetheritePickaxe,
    HotbarItem::GravititePickaxe,
    HotbarItem::DiamondPickaxe,
    HotbarItem::DiamondAxe,
    HotbarItem::DiamondShovel,
    HotbarItem::Bow,
    HotbarItem::Crossbow,
    HotbarItem::Trident,
    HotbarItem::Shield,
    HotbarItem::Elytra,
    HotbarItem::Arrow,
    HotbarItem::FlintAndSteel,
    HotbarItem::EyeOfEnder,
    HotbarItem::EnderPearl,
    HotbarItem::WaterBucket,
    HotbarItem::LavaBucket,
    HotbarItem::WindCharge,
    HotbarItem::NetheriteHelmet,
    HotbarItem::NetheriteChestplate,
    HotbarItem::GravititeHelmet,
    HotbarItem::GravititeChestplate,
    HotbarItem::DiamondHelmet,
    HotbarItem::DiamondChestplate,
    HotbarItem::DiamondLeggings,
    HotbarItem::DiamondBoots,
    HotbarItem::GoldenApple,
    HotbarItem::EnchantedGoldenApple,
    HotbarItem::CookedSteak,
    HotbarItem::PotionHealing,
    HotbarItem::PotionSwiftness,
    HotbarItem::PotionStrength,
    HotbarItem::PotionFireResistance,
    HotbarItem::PotionSlowFalling,
    HotbarItem::Emerald,
    HotbarItem::LapisLazuli,
    HotbarItem::BlazePowder,
    HotbarItem::NetheriteIngot,
    HotbarItem::GravititeIngot,
    HotbarItem::NetherStar,
    HotbarItem::SunRelic,
    HotbarItem::EnchantedBook,
    HotbarItem::Block(BlockId::CraftingTable),
    HotbarItem::Block(BlockId::Furnace),
    HotbarItem::Block(BlockId::BlastFurnace),
    HotbarItem::Block(BlockId::Smoker),
    HotbarItem::Block(BlockId::EnchantingTable),
    HotbarItem::Block(BlockId::BrewingStand),
    HotbarItem::Block(BlockId::Anvil),
    HotbarItem::Block(BlockId::SmithingTable),
    HotbarItem::Block(BlockId::Stonecutter),
    HotbarItem::Block(BlockId::Bookshelf),
    HotbarItem::Block(BlockId::Chest),
    HotbarItem::Block(BlockId::EnderChest),
    HotbarItem::Block(BlockId::ShulkerBox),
    HotbarItem::Block(BlockId::Beacon),
    HotbarItem::Block(BlockId::Obsidian),
    HotbarItem::Block(BlockId::Glowstone),
    HotbarItem::Block(BlockId::EndPortalFrame),
    HotbarItem::Block(BlockId::NetherBricks),
    HotbarItem::Block(BlockId::CrimsonNylium),
    HotbarItem::Block(BlockId::AetherGrass),
    HotbarItem::Block(BlockId::BlueAercloud),
    HotbarItem::Block(BlockId::AetherMarble),
    HotbarItem::Block(BlockId::Sunstone),
    HotbarItem::Block(BlockId::EndStone),
    HotbarItem::Block(BlockId::PurpurBlock),
    HotbarItem::Block(BlockId::EndRod),
    HotbarItem::Block(BlockId::Torch),
    HotbarItem::Block(BlockId::Tnt),
];
