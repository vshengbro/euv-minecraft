use super::*;

pub(crate) const MENU_BADGE_ZH: &str = "METAL PBR · 29×512 无限开放世界";
pub(crate) const MENU_TITLE_EN: &str = "EUVCRAFT";
pub(crate) const MENU_SUBTITLE_ZH: &str = "樱花镜湖 · 遗迹秘宝 · 物理流体 · 自由建造";
pub(crate) const MENU_FOOTER_ZH: &str = "按 Enter 快速开始 · 实时 3D 开放世界环绕预览";
pub(crate) const MENU_FOOTER_TOUCH_ZH: &str = "点选模式立即进入 · 触控与桌面双端自适应";

pub(crate) const BTN_START_SURVIVAL_ZH: &str = "开始冒险（生存模式）";
pub(crate) const BTN_START_CREATIVE_ZH: &str = "自由创造（创造模式）";
pub(crate) const BTN_RESUME_ZH: &str = "继续游戏";
pub(crate) const BTN_TOGGLE_MODE_ZH: &str = "切换模式（生存 / 创造）";
pub(crate) const BTN_SETTINGS_ZH: &str = "系统设置";
pub(crate) const BTN_CONTROLS_ZH: &str = "操作指南";
pub(crate) const BTN_RETURN_MAIN_ZH: &str = "返回主界面";
pub(crate) const BTN_QUIT_ZH: &str = "退出游戏";
pub(crate) const BTN_BACK_ZH: &str = "返回";

pub(crate) const PAUSE_TITLE_ZH: &str = "游戏已暂停";
pub(crate) const PAUSE_FOOTER_ZH: &str = "按 Esc 键或点击继续按钮返回游戏";

pub(crate) const SETTINGS_TITLE_ZH: &str = "系统设置";
pub(crate) const SETTINGS_SUB_ZH: &str = "实时调整视距、灵敏度、触控模式与世界环境";
pub(crate) const SET_RADIUS_LABEL_ZH: &str = "视距半径（区块）";
pub(crate) const SET_SENS_LABEL_ZH: &str = "视角操控灵敏度";
pub(crate) const SET_AUDIO_LABEL_ZH: &str = "空间音频音效";
pub(crate) const SET_WEATHER_LABEL_ZH: &str = "实时动态天气";
pub(crate) const SET_TIME_LABEL_ZH: &str = "当前昼夜时段";
pub(crate) const SET_TOUCH_LABEL_ZH: &str = "移动端触控界面";
pub(crate) const SET_AUDIO_ON_ZH: &str = "已开启";
pub(crate) const SET_AUDIO_OFF_ZH: &str = "已静音";
pub(crate) const SET_WEATHER_CLEAR_ZH: &str = "晴朗";
pub(crate) const SET_WEATHER_RAIN_ZH: &str = "雨天";
pub(crate) const TOUCH_MODE_AUTO_ZH: &str = "自动适配";
pub(crate) const TOUCH_MODE_ON_ZH: &str = "强制开启";
pub(crate) const TOUCH_MODE_OFF_ZH: &str = "桌面键鼠";

pub(crate) const CONTROLS_TITLE_ZH: &str = "操作指南";
pub(crate) const CONTROLS_SUB_ZH: &str = "桌面键鼠与移动端触控操作一览";
pub(crate) const CONTROLS_LEFT_HEADER_ZH: &str = "桌面键鼠 · 移动与战斗";
pub(crate) const CONTROLS_RIGHT_HEADER_ZH: &str = "移动端图标触控与快捷键";
pub(crate) const CONTROLS_LEFT_LINES_ZH: [&str; 7] = [
    "W A S D              移动角色",
    "按住 Shift / 双击 W   疾跑加速",
    "Space / 双击 Space    跳跃·游泳 / 创造飞行",
    "Ctrl                 潜行防坠崖 / 飞行下降",
    "鼠标左键             工具挖掘 / 近战挥砍",
    "鼠标右键（短按）      放置方块 / 进食 / 桶交互",
    "长按右键（持弓）      蓄力拉弓 · 松开发射暴击箭",
];
pub(crate) const CONTROLS_RIGHT_LINES_ZH: [&str; 7] = [
    "左下摇杆（推满疾跑）   移动端全向移动",
    "屏幕空白区滑动        移动端平滑旋转视角",
    "右侧 镐子 / 方块·弓   挖掘战斗 / 放置 / 拉弓蓄力",
    "右侧 上箭头 / 下箭头  跳跃·双击飞行 / 潜行切换",
    "顶部 暂停/九宫格/镜头 暂停·背包工作台·视角·翻页",
    "1-9 / 点击槽位 / ⇄   切换快捷物品栏",
    "Esc / F3 / F5 / [ ]  暂停 / 调试 / 视角 / 视距",
];

pub(crate) const UI_F3_TITLE: &str = "EuvCraft 1.21+ (Infinite PBR 512x512 / 29 Materials)";
pub(crate) const UI_NONE_ZH: &str = "无";
pub(crate) const UI_INVENTORY_TITLE: &str = "背包与工作台（点物品装备 / 点配方合成）";
pub(crate) const UI_CRAFT_SECTION_TITLE: &str = "快捷合成配方（生存消耗材料，创造直接获取）";
pub(crate) const UI_CMD_HELP_HINT: &str =
    "命令: /gamemode /time /weather /tp /fly /radius 16 /give /heal /setspawn /summon /clear /kill";
pub(crate) const UI_CMD_EMPTY: &str = "空命令";
pub(crate) const UI_CMD_GAMEMODE_USAGE: &str = "用法: /gamemode creative | survival";
pub(crate) const UI_CMD_TIME_USAGE: &str = "用法: /time set day|noon|sunset|night|<ticks>";
pub(crate) const UI_CMD_WEATHER_USAGE: &str = "用法: /weather clear | rain";
pub(crate) const UI_CMD_TP_USAGE: &str = "用法: /tp <x> <y> <z>";
pub(crate) const UI_CMD_RADIUS_USAGE: &str = "用法: /radius <4..28>";
pub(crate) const UI_CMD_GIVE_USAGE: &str =
    "用法: /give sword|pickaxe|axe|shovel|bow|apple|steak|bucket|water|lava|tnt|wood [数量]";
pub(crate) const UI_CMD_SUMMON_USAGE: &str =
    "用法: /summon sheep|cow|pig|chicken|wolf|zombie|skeleton|creeper";

pub(crate) const CMD_GAMEMODE: &str = "gamemode";
pub(crate) const CMD_CREATIVE: &str = "creative";
pub(crate) const CMD_SURVIVAL: &str = "survival";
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
pub(crate) const CMD_KILL: &str = "kill";

pub(crate) const CRAFTING_RECIPES: [CraftingRecipe; 9] = [
    CraftingRecipe {
        label_zh: "1橡木→4木板",
        input_a: (HotbarItem::Block(BlockId::OakLog), 1),
        input_b: None,
        output: (HotbarItem::Block(BlockId::OakPlanks), 4),
    },
    CraftingRecipe {
        label_zh: "1樱木→4樱板",
        input_a: (HotbarItem::Block(BlockId::CherryLog), 1),
        input_b: None,
        output: (HotbarItem::Block(BlockId::CherryPlanks), 4),
    },
    CraftingRecipe {
        label_zh: "2圆石→2凝灰砖",
        input_a: (HotbarItem::Block(BlockId::Cobblestone), 2),
        input_b: None,
        output: (HotbarItem::Block(BlockId::TuffBricks), 2),
    },
    CraftingRecipe {
        label_zh: "2沙子→2玻璃",
        input_a: (HotbarItem::Block(BlockId::Sand), 2),
        input_b: None,
        output: (HotbarItem::Block(BlockId::Glass), 2),
    },
    CraftingRecipe {
        label_zh: "圆石+木板→2灯笼",
        input_a: (HotbarItem::Block(BlockId::Cobblestone), 1),
        input_b: Some((HotbarItem::Block(BlockId::OakPlanks), 1)),
        output: (HotbarItem::Block(BlockId::Lantern), 2),
    },
    CraftingRecipe {
        label_zh: "2钻矿+木板→钻镐",
        input_a: (HotbarItem::Block(BlockId::DiamondOre), 2),
        input_b: Some((HotbarItem::Block(BlockId::OakPlanks), 1)),
        output: (HotbarItem::DiamondPickaxe, 1),
    },
    CraftingRecipe {
        label_zh: "2钻矿+木板→钻剑",
        input_a: (HotbarItem::Block(BlockId::DiamondOre), 2),
        input_b: Some((HotbarItem::Block(BlockId::OakPlanks), 1)),
        output: (HotbarItem::DiamondSword, 1),
    },
    CraftingRecipe {
        label_zh: "2木板+圆石→猎弓",
        input_a: (HotbarItem::Block(BlockId::OakPlanks), 2),
        input_b: Some((HotbarItem::Block(BlockId::Cobblestone), 1)),
        output: (HotbarItem::Bow, 1),
    },
    CraftingRecipe {
        label_zh: "2铜块→铁空桶",
        input_a: (HotbarItem::Block(BlockId::CopperBlock), 2),
        input_b: None,
        output: (HotbarItem::EmptyBucket, 1),
    },
];

pub(crate) const INVENTORY_ALL_ITEMS: [HotbarItem; 37] = [
    HotbarItem::DiamondSword,
    HotbarItem::DiamondPickaxe,
    HotbarItem::DiamondAxe,
    HotbarItem::DiamondShovel,
    HotbarItem::Bow,
    HotbarItem::Apple,
    HotbarItem::CookedSteak,
    HotbarItem::EmptyBucket,
    HotbarItem::WaterBucket,
    HotbarItem::LavaBucket,
    HotbarItem::WindCharge,
    HotbarItem::Block(BlockId::Grass),
    HotbarItem::Block(BlockId::Dirt),
    HotbarItem::Block(BlockId::Stone),
    HotbarItem::Block(BlockId::Cobblestone),
    HotbarItem::Block(BlockId::Deepslate),
    HotbarItem::Block(BlockId::TuffBricks),
    HotbarItem::Block(BlockId::Brick),
    HotbarItem::Block(BlockId::OakLog),
    HotbarItem::Block(BlockId::OakPlanks),
    HotbarItem::Block(BlockId::OakLeaves),
    HotbarItem::Block(BlockId::CherryLog),
    HotbarItem::Block(BlockId::CherryPlanks),
    HotbarItem::Block(BlockId::CherryLeaves),
    HotbarItem::Block(BlockId::Sand),
    HotbarItem::Block(BlockId::Snow),
    HotbarItem::Block(BlockId::Ice),
    HotbarItem::Block(BlockId::Water),
    HotbarItem::Block(BlockId::Glass),
    HotbarItem::Block(BlockId::CopperBlock),
    HotbarItem::Block(BlockId::Amethyst),
    HotbarItem::Block(BlockId::GoldOre),
    HotbarItem::Block(BlockId::DiamondOre),
    HotbarItem::Block(BlockId::Obsidian),
    HotbarItem::Block(BlockId::Lantern),
    HotbarItem::Block(BlockId::Glowstone),
    HotbarItem::Block(BlockId::Lava),
];
