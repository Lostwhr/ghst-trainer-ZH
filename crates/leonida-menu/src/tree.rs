//! GHST Trainer 中文版的页面，按 VIper 修改器的布局组织（viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`）：生成载具、玩家、载具、武器、世界，顺序与 VIper 一致、行也一致，
//! 再加上 GHST 从 leonida-trainer 保留的页面（通缉、时间、传送）和设置。它们背后的东西：菜单自己的尺寸与热键表，
//! 以及 [`GameActions`]——在游戏里真正执行的操作。
//!
//! 这一局游戏里做不到的行仍留在页面上，只是灰显，原因写在它的帮助里（也写进 `ghst-trainer-zh.log`）。
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later). 2026-12-05: 中文版（ghst-trainer-ZH）——all texts translated, ids unchanged.

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, class_of};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const BOATS_PAGE: usize = 4;
const AIRCRAFT_PAGE: usize = 5;
const TELEPORT: usize = 6;
const WORLD: usize = 7;
const SETTINGS: usize = 8;
const WEATHER: usize = 9;
const TIME: usize = 10;
const CUSTOMIZE: usize = 11;
const INFO: usize = 12;
const ATTRIBUTES: usize = 13;
const MONEY: usize = 14;
const VEHICLE_MORE: usize = 15;
const PAGES: usize = VEHICLE_MORE + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["右侧", "左侧"];
pub const MOTION_LABELS: [&str; 3] = ["完整", "精简", "关闭"];
/// What [`MOTION_LABELS`] mean for `ghst-trainer-zh.ini`, which keeps the ASCII words.
pub const MOTION_WORDS: [&str; 3] = ["full", "reduced", "off"];
pub const RELATIONSHIP_LABELS: [&str; 5] = [
    "剧情",
    "1/4 疏远",
    "2/4 平淡",
    "3/4 亲密",
    "4/4 深爱",
];
pub const CRIMINAL_LABELS: [&str; 5] = [
    "剧情",
    "1/4 疯狂",
    "2/4 暴戾",
    "3/4 老练",
    "4/4 专业",
];
pub const GIVE_TO: [&str; 2] = ["给自己", "放地上"];
/// The Population selector's choices ([`crate`] World): the game's own, then cleared roads, then the three densities.
pub const POPULATION_LABELS: [&str; 5] = ["跟随游戏", "关闭（清场）", "低", "中", "高"];
pub const GRAVITY_LABELS: [&str; 4] = ["正常", "低", "很低", "无"];
pub const LIGHT_LABELS: [&str; 3] = ["正常", "常亮", "关闭"];
/// Preset colours for the cosmetic rows (name, r, g, b).
pub const PALETTE: [(&str, u8, u8, u8); 8] = [
    ("白色", 240, 240, 240),
    ("黑色", 10, 10, 10),
    ("红色", 220, 30, 30),
    ("橙色", 255, 120, 20),
    ("黄色", 255, 220, 30),
    ("绿色", 40, 200, 70),
    ("蓝色", 30, 90, 230),
    ("紫色", 150, 50, 220),
];
const PALETTE_LABELS: [&str; 8] = {
    let mut out = [""; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = PALETTE[i].0;
        i += 1;
    }
    out
};
pub const TINT_LABELS: [&str; 4] = ["无", "浅", "深", "礼宾"];
/// Money amounts for Player > Money (ONLINE/RISKY).
pub const MONEY_AMOUNTS: [(&str, i64); 4] = [
    ("$10,000", 10_000),
    ("$100,000", 100_000),
    ("$1,000,000", 1_000_000),
    ("$10,000,000", 10_000_000),
];
/// Help of the neon rows, which are dimmed: the game's native table has no neon enable or colour native.
const NEON_WHY: &str = "灰显待验证：本作的原生函数表（NativeDB 1.0.2.1）没有开启霓虹区、也没有设置霓虹颜色的函数（只有 SUPPRESS_NEONS_ON_VEHICLE，那是隐藏霓虹）。前、侧、后各需要这样一个函数。";
/// Help of the light colour row, dimmed after v0.4.2's crash.
const LIGHT_WHY: &str = "灰显：它用未验证的原生函数设置车头灯颜色（不是霓虹），v0.4.2 里改到第五次后游戏崩溃。";
const MONEY_LABELS: [&str; 4] = ["$10,000", "$100,000", "$1,000,000", "$10,000,000"];
/// gta6master's attribute names (`src/app.cpp:528`), in its order.
pub const ATTRIBUTE_LABELS: [&str; 4] = ["生命", "体力", "近战", "专注"];
/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.
pub const WEAPON_SETS: [(&str, &str, &str); 4] = [
    (
        "more.weapons_basic",
        "武器套装：基础",
        "LOADOUT_CHEAT_BASIC_WEAPONS",
    ),
    (
        "more.weapons_gunslinger",
        "武器套装：枪手",
        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
    ),
    (
        "more.weapons_heavy",
        "武器套装：重装",
        "LOADOUT_CHEAT_HEAVY_WEAPONS",
    ),
    (
        "more.weapons_stealth",
        "武器套装：潜行",
        "LOADOUT_CHEAT_STEALTH_WEAPONS",
    ),
];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 19] = [
    ("晴天", 0x614A_1F91),
    ("晴朗", 0x36A8_3D84),
    ("薄雾", 0x5974_E8E5),
    ("大雾", 0xD61B_DE01),
    ("多云", 0x30FD_AF5C),
    ("阴天", 0xBB89_8D2D),
    ("阴沉", 0x19D4_F1D9),
    ("毛毛雨", 0x995C_7F44),
    ("阵雨", 0xE726_79D5),
    ("下雨", 0x54A6_9840),
    ("雷声", 0xB677_829F),
    ("雷暴", 0x7C1C_4A13),
    ("飓风", 0x320D_0951),
    ("冰雹", 0x75A9_E268),
    ("沙尘暴", 0xB17F_6111),
    // v0.4.0: the earlier games' names, offered only if this game's weather table has them (the row says so if not).
    ("特晴", 0x97AA_0A79),
    ("雾天", 0xAE73_7644),
    ("烟雾", 0x10DC_F4B5),
    ("大风", 0x7877_710D),
];
const WEATHER_LABELS: [&str; 19] = {
    let mut out = [""; 19];
    let mut i = 0;
    while i < 19 {
        out[i] = WEATHERS[i].0;
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "早晨", 8),
    ("world.noon", "正午", 12),
    ("world.evening", "傍晚", 19),
    ("world.night", "深夜", 0),
];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-zh-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// A weapon group's name as it was in the English menu: header rows keep the same ids.
fn group_key(group: &str) -> &'static str {
    match group {
        "手枪" => "pistol",
        "转轮手枪" => "revolver",
        "冲锋枪" => "smg",
        "霰弹枪" => "shotgun",
        "步枪" => "rifle",
        "狙击枪" => "sniper",
        "重机枪" => "heavy",
        "发射器" => "launcher",
        "投掷物" => "thrown",
        "近战" => "melee",
        "工具" => "tool",
        _ => "other",
    }
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "在你附近的开放水域（40 米内）生成 {label}（{model}），用游戏自带的载具生成；不会出现在岸上。左右键翻页。"
            ),
            Class::Aircraft { floats: true } => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成；它会漂浮，水面上也可以。左右键翻页。"
            ),
            Class::Aircraft { floats: false } => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成；只能停在陆地上。左右键翻页。"
            ),
            Class::Land => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成。左右键翻页。"
            ),
        });
        items.push(Item::new(id, label, help, Kind::Action));
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// Land vehicles, boats and aircraft, split from the full model list.
fn by_class(items: Vec<Item>) -> (Vec<Item>, Vec<Item>, Vec<Item>) {
    let (mut land, mut boats, mut aircraft) = (Vec::new(), Vec::new(), Vec::new());
    for item in items {
        match class_of(&item.id[MODEL_PREFIX.len()..]) {
            Class::Boat => boats.push(item),
            Class::Aircraft { .. } => aircraft.push(item),
            Class::Land => land.push(item),
        }
    }
    (land, boats, aircraft)
}

fn character_items() -> Vec<Item> {
    let mut items = vec![action(
        "ped.yourself",
        "本人",
        "回到你自己的角色（第一次换人时的那个模型）。",
    )];
    let mut seen = std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "扮演 {name}。仅在步行时生效。输入可筛选列表。"
        ));
        items.push(Item::new(id, name, help, Kind::Action));
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{}（{}）。仅在步行时生效。输入可筛选列表。",
            ped.name, ped.model
        ));
        items.push(Item::new(id, ped.name, help, Kind::Action));
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        Item::new(
            "weapons.pickup",
            "给到",
            "给自己：武器进背包。放地上：作为可以走上去捡的掉落物放在你脚下。保存在 ghst-trainer-zh.ini。左右键或回车切换。",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "发一套武器（F6）",
            "ghst-trainer-zh.ini 里设定的武器（或手枪、步枪、霰弹枪和冲锋枪），带弹药；给到设为放地上时就作为掉落物。",
        )
        .pinned(),
    ];
    for (id, label, _) in WEAPON_SETS {
        items.push(
            action(
                id,
                label,
                "游戏自带的作弊武器套装，直接发给你（ViceMenu 的做法）。",
            )
            .pinned()
            .new_test(),
        );
    }
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!("hdr.weapon.{}", group_key(w.group))),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}：装备到身上，附带 250 发弹药。左右键翻页。",
            w.group
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::header("hdr.vehicle.current", "当前载具").hide_when_searching(),
        action(
            "vehicle.repair",
            "修理与清洁",
            "修好你所在的车。",
        )
        .hide_when_searching()
        .new_test(),
        action(
            "vehicle.flip",
            "翻正",
            "把车重新放回轮子上。",
        )
        .hide_when_searching()
        .new_test(),
        action("vehicle.boost", "推进", "把车往前弹出去。")
            .hide_when_searching()
            .new_test(),
        toggle(
            "vehicle.god",
            "载具无敌",
            "你所在的车不受伤害。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "引擎",
            "启动或关闭引擎；关掉后一直保持关闭。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "更强动力",
            "极速和牵引力提高一半。",
        )
        .hide_when_searching(),
        page(
            "go.vehicle_more",
            "更多载具选项",
            "氮气、碾压、车门、车灯、轮胎、改装等等。",
            VEHICLE_MORE,
        )
        .hide_when_searching()
        .new_test(),
        Item::header("hdr.vehicle.spawn", "生成"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "玩家",
        vec![
            action("player.heal", "治疗", "生命和各项状态回满（用游戏的 native；没补满时用作弊码）。").new_test(),
            toggle("player.god", "无敌", "任何东西都伤不到你。热键 Shift+F10（VIper：F9）。").new_test(),
            toggle("player.ammo", "无限弹药", "不用换弹，子弹也永远打不完。").new_test(),
            toggle("player.stamina", "无限体力", "奔跑和游泳不会累。"),
            toggle("player.fast_run", "快速奔跑", "冲刺速度提高一半。").new_test(),
            toggle("player.proof_bullet", "防弹", "枪打不动你。"),
            toggle("player.proof_fire", "防火", "火烧不到你。"),
            toggle("player.proof_explosion", "防爆", "爆炸伤不到你。"),
            toggle("player.proof_fall", "无摔伤", "摔下来不掉血。"),
            toggle("player.no_ragdoll", "不倒地", "被打中也站得住。").new_test(),
            page("go.character", "角色", "扮演游戏里任意行人。打字可筛选列表。", CHARACTER),
            Item::new(
                "player.relationship",
                "关系状态",
                "固定杰森与露西亚的关系（1-4），或交回剧情。",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "犯罪状态",
                "固定杰森与露西亚的犯罪档案（1-4），或交给剧情。",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "通缉等级",
                "设置通缉等级（0-6 星）；立即生效。",
                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },
            )
            .new_test(),
            action("player.clear_wanted", "清除通缉", "立刻摆脱警察。热键 Shift+F5（VIper：F7）。").new_test(),
            toggle("player.never_wanted", "永不通缉", "警察永远不会来找你。热键 Shift+F6（VIper：F8）。").new_test(),
            Item::header("hdr.player.more", "更多（v0.4.0）"),
            toggle("more.invisible", "隐身", "没人看得见你。").new_ok(),
            toggle("more.police_ignore", "警察无视你", "警察装作没看见你。").new_test(),
            toggle("more.everyone_ignore", "所有人无视你", "没人对你作出反应。").new_ok(),
            toggle("more.super_jump", "超级跳", "跳得又高又远。").new_ok(),
            toggle("more.noclip", "穿墙飞行", "穿过一切：W/S 沿视线前后，空格/Ctrl 上下，Shift 加速。").new_ok(),
            toggle("more.freeze", "原地冻结", "谁也别想推动你。").new_ok(),
            toggle("more.breath", "长呼吸", "水下能憋很久。").new_ok(),
            action("more.armour", "补满状态与护甲", "生命、体力、护甲全部拉满。").new_ok(),
            toggle("more.explosive", "爆炸子弹", "打中的东西会炸。").new_ok(),
            toggle("more.one_shot", "一击必杀", "打中的人当场倒下。").new_ok(),
            page("go.attributes", "属性", "露西亚和杰森的属性等级（gta6master 的做法）。", ATTRIBUTES).new_test(),
            page("go.money", "金钱（线上/风险）", "默认关闭，除非在 ghst-trainer-zh.ini 的 [risky] 下写 money = yes。", MONEY).new_test(),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "角色",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "武器",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let (land, boats, aircraft) = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(land);
    pages[VEHICLES_PAGE] = Page {
        title: "载具",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "船只",
        items: boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "飞机",
        items: aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "传送",
        items: vec![
            action(
                "world.waypoint",
                "传送到导航点",
                "把你送到地图上的导航点。",
            ),
            action("teleport.save", "保存位置", "记住你现在在哪。"),
            action(
                "teleport.load",
                "已保存的位置",
                "回到记住的那个地方。",
            ),
            action("teleport.forward", "前进 10 米", "往前挪一小段。"),
            action(
                "more.tp_fwd50",
                "前进 50 米",
                "往前挪一大段（载具跟你一起）。",
            )
            .new_ok(),
            action("more.tp_up", "上升 10 米", "笔直向上。").new_ok(),
            action("more.tp_down", "下降 10 米", "笔直向下。").new_ok(),
            action(
                "more.tp_nearest_vehicle",
                "最近的载具",
                "钻进 50 米内最近一辆车的驾驶座。",
            )
            .new_ok(),
            action(
                "more.tp_other",
                "去另一个主角那里",
                "到杰森或露西亚身边——你现在不是的那个。",
            )
            .new_ok(),
            action(
                "more.bring_other",
                "把另一主角带过来",
                "把另一个人带到你身边。",
            )
            .new_ok(),
            action(
                "more.tp_save2",
                "保存位置 2",
                "把这个地方记在第 2 个槽位。",
            )
            .new_ok(),
            action("more.tp_load2", "位置 2", "回到第 2 个槽位。").new_ok(),
            action(
                "more.tp_save3",
                "保存位置 3",
                "把这个地方记在第 3 个槽位。",
            )
            .new_ok(),
            action("more.tp_load3", "位置 3", "回到第 3 个槽位。").new_ok(),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    for (id, label, hour) in TIMES {
        world.push(action(
            id,
            label,
            leak(format!("把时间设为 {hour}:00。")),
        ));
    }
    world.extend([
        toggle("time.paused", "冻结时间", "时钟停住不走。"),
        page("go.weather", "天气", "挑一种天气。", WEATHER),
        toggle("world.slow", "慢动作", "一切都以 0.3 倍速运行。").new_test(),
        action("world.clear_area", "清理周围", "清掉你周围的车辆和人群。"),
        action("world.skip_mission", "跳过任务", "通过并跳过当前剧情任务。需要“允许修改任务脚本”。").new_test(),
        toggle("world.skip_checkpoint", "失败时跳过检查点", "任务失败画面总是显示“跳过检查点”。需要“允许修改任务脚本”；要等一个任务。")
            .new_test(),
        action("world.skip_cutscene", "跳过过场", "跳过当前过场动画（允许修改任务脚本时会强制生效）。").new_test(),
        toggle(
            "world.mission_patches",
            "允许修改任务脚本",
            "“跳过任务”和“失败时跳过检查点”需要它（也让“跳过过场”能强制生效）。和设置页是同一个开关；默认关闭。",
        )
        .new_test(),
        page("go.time", "时间", "任意整点、前后一小时、跟随电脑时钟。", TIME),
        action("world.inspect", "检视（F12）", "把修改器看到的你和世界写进 ghst-trainer-zh.log。"),
        action("world.companion", "生成同伴（F10）", "在你前方生成一个人，面向你。"),
        action("world.prop", "生成道具（F11）", "在你前方地面生成一个道具。"),
        action("world.look", "我在看什么（Shift+F12）", "你正前方是什么。"),
        action("more.sunrise", "日出", "把时间调到 6:00。").new_ok(),
        Item::new(
            "more.population",
            "交通与人群",
            "一个选项管两件事。“关闭（清场）”会停止新的车流与人流，并请求游戏移除 50 米内的载具（fro-trainer 的这个标志确实清了车；ViceMenu 的 0 值什么也没清）。该半径内的人群以及更远处的东西，可能要等游戏自己移除。低 25%，中 50%，高 150%。“跟随游戏”则交给下面两个滑条和“禁止 NPC”。",
            Kind::Choice(&POPULATION_LABELS),
        )
        .new_ok()
        .new_test(),
        Item::new("more.traffic", "车流密度", "路上有多少车（1 倍是游戏原本的）。仅在“交通与人群”为“跟随游戏”且未开“没有 NPC”时生效。", Kind::Number { min: 0.0, max: 2.0, step: 0.25, decimals: 2, suffix: "x" }).new_ok().new_test(),
        Item::new("more.peds", "行人数", "路上有多少人（1 倍是游戏原本的）。仅在“交通与人群”为“跟随游戏”且未开“没有 NPC”时生效。", Kind::Number { min: 0.0, max: 2.0, step: 0.25, decimals: 2, suffix: "x" }).new_test(),
        toggle("more.no_npcs", "没有 NPC", "没有车流，也没有人。“交通与人群”设为低、中、高时依然生效。").new_test(),
        toggle("more.no_cops", "没有随机警察", "没有巡逻的警车。").new_ok(),
        toggle("more.no_trains", "没有随机列车", "没有列车。").new_ok(),
        toggle("more.no_boats", "没有随机船只", "没有船。").new_ok(),
        toggle("more.peds_flee", "人群逃跑", "所有人都躲着你跑。").new_ok(),
        Item::new("more.gravity", "重力", "所有东西的重力变轻。", Kind::Choice(&GRAVITY_LABELS)).new_test(),
        Item::new("more.rain", "雨量", "雨下得多大。", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),
        Item::new("more.wind", "风速", "风有多大。", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),
        action("more.clear_effects", "清除画面特效", "去掉画面滤镜。").new_ok(),
        action("more.stop_shake", "停止镜头晃动", "让镜头稳下来。").new_ok(),
        action("more.next_radio", "下一首电台", "切歌。").new_ok(),
        page("go.info", "信息", "坐标、速度、生命、通缉等级和帧率。", INFO).new_ok(),
    ]);
    pages[WORLD] = Page {
        title: "世界",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "天气",
        items: vec![
            Item::new(
                "weather.type",
                "天气",
                "挑一种天气；会一直保持到选“自然”。",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "自然",
                "天气重新按自己的周期变化。",
            ),
            toggle(
                "weather.freeze",
                "冻结天气",
                "天气不再变化。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "时间",
        items: vec![
            Item::new(
                "time.hour",
                "小时",
                "设置一天中的时间。游戏还在加载时不行。",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "前进一小时", "往后一小时。"),
            action("time.back", "后退一小时", "往前一小时。"),
            toggle(
                "time.system",
                "跟随系统时间",
                "游戏时间跟随电脑时钟。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "设置",
        items: vec![
            Item::new(
                "menu.scale",
                "菜单大小",
                "菜单相对画面高度的尺寸。",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "菜单位置",
                "菜单贴在画面哪一侧（默认右上）。",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "面板不透明度",
                "玻璃底板有多实。90% 能在明亮场景里看清字。",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "动效",
                "完整：所有动画都播；精简：只留选中底板；关闭：瞬间切换。",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "允许修改任务脚本",
                "默认关闭。“跳过任务”和“失败时跳过检查点”会改剧情脚本字节，可能和其他 mod 冲突。",
            ),
            action(
                "settings.hotkeys",
                "热键",
                "当前用到的键（在 DLL 旁的 ghst-trainer-zh.ini 里改）。",
            ),
            action(
                "settings.badges",
                "星标",
                "绿星：新增且已验证。橙星：新增或修好，请在游戏里试。红星：失效。灰星：待定（在等某个东西）。可以同时出现。",
            )
            .new_test(),
            action("settings.about", "关于", "这个菜单是什么。"),
        ],
        searchable: false,
        tab: true,
    };
    pages[VEHICLE_MORE] = Page {
        title: "更多载具选项",
        items: vec![
        action("more.veh_fix_tyres", "修补轮胎", "补好每一条爆掉的轮胎。").new_test(),
        toggle("more.veh_tyres", "防弹轮胎", "轮胎不会爆。").new_ok(),
        toggle("more.veh_autorepair", "自动修理", "你所在的车一直保持完好。").new_ok(),
        toggle("more.veh_invisible", "载具隐身", "没人看得见你所在的车。").new_ok(),
        toggle("more.veh_seatbelt", "安全带", "不会从摩托车上摔下来，也不会从挡风玻璃飞出去。").new_ok(),
        action("more.veh_doors_open", "开车门", "所有车门打开。").new_ok(),
        action("more.veh_doors_shut", "关车门", "所有车门关上。").new_ok(),
        action("more.veh_lock", "锁车门", "锁住这辆车。").new_ok(),
        action("more.veh_unlock", "解锁车门", "解锁这辆车。").new_ok(),
        Item::new("more.veh_lights", "车灯", "大灯正常、常亮或关闭（关闭用的是旧作的值，请试一下）。", Kind::Choice(&LIGHT_LABELS)).new_test(),
        action("more.veh_windows_down", "降下车窗", "把所有车窗降下来。").new_test(),
        action("more.veh_windows_up", "升起车窗", "把所有车窗升上去。").new_test(),
        action("more.veh_jump", "载具跳跃", "把车往上弹起来。").new_ok(),
        action("more.veh_stop", "立即停车", "让车立刻停死。").new_ok(),
        Item::new("more.veh_power", "动力倍率", "你所在的车用游戏的作弊动力提升（1 倍为原厂）。", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),
        Item::new("more.veh_speed_limit", "极速上限", "限制车速；0 表示不限。", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),
        Item::new("more.veh_dirt", "脏污程度", "车有多脏（0 干净，15 最脏）。", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),
        action("more.veh_enter_nearest", "上最近的车", "钻进 50 米内最近一辆车的驾驶座。").new_ok(),
        action("more.veh_explode", "炸掉载具", "炸掉你所在的车（先下车）。").new_ok(),
        toggle("more.nos", "氮气", "开启后，在车里按住氮气键（默认左 Shift；ghst-trainer-zh.ini 里的 nos_key）就加速。").new_test(),
        Item::new("more.nos_strength", "氮气强度", "氮气推得多猛。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        toggle("more.juggernaut", "碾压模式", "你的车不受伤害，并把 8 米内撞到的车推开。v0.4.6：先把那辆车唤醒再推；日志会记录它做了什么。").new_test(),
        Item::new("more.juggernaut_strength", "碾压强度", "把别的车推飞多狠（碾压模式开启时生效）。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        page("go.customize", "改装", "氮气、性能与简单外观。", CUSTOMIZE).new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[CUSTOMIZE] = Page {
        title: "改装",
        items: vec![
            toggle(
                "more.nitrous",
                "氮气改装",
                "给你所在的车装上游戏的氮气部件，并在开启期间保持满气（gta6master 的做法）。",
            )
            .new_test(),
            action("custom.max_all", "性能全满", "所有性能改装拉到最好（灰显：这个游戏里没有相关 native）。").new_test(),
            action("custom.wheels", "轮毂套件", "轮毂类型和轮圈（灰显：这个游戏里没有相关 native）。").new_test(),
            Item::header("hdr.custom.cosmetics", "外观"),
            Item::new(
                "custom.primary",
                "主色",
                "",
                Kind::Choice(&PALETTE_LABELS),
            )
            .new_test(),
            Item::new(
                "custom.secondary",
                "副色",
                "",
                Kind::Choice(&PALETTE_LABELS),
            )
            .new_test(),
            action("custom.random", "随机改装", "").new_test(),
            action("custom.stock", "原厂", "").new_test(),
            toggle("custom.neon_front", "前部霓虹", NEON_WHY).new_ok().pending(),
            toggle("custom.neon_sides", "侧部霓虹", NEON_WHY).new_ok().pending(),
            toggle("custom.neon_rear", "后部霓虹", NEON_WHY).new_ok().pending(),
            Item::new("custom.neon_colour", "霓虹颜色", NEON_WHY, Kind::Choice(&PALETTE_LABELS))
                .new_ok()
                .pending(),
            Item::new("custom.light_colour", "灯光颜色", LIGHT_WHY, Kind::Choice(&PALETTE_LABELS))
                .broken()
                .pending(),
            Item::new("custom.tint", "车窗贴膜", "", Kind::Choice(&TINT_LABELS)).new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[INFO] = Page {
        title: "信息",
        items: vec![
            action(
                "info.position",
                "坐标",
                "你在哪，写在底栏和日志里。",
            )
            .new_ok(),
            action("info.speed", "速度", "你（或你的车）跑多快。").new_ok(),
            action("info.health", "生命", "你当前生命占上限多少。").new_ok(),
            action(
                "info.wanted",
                "通缉等级",
                "你的通缉等级和上限。",
            )
            .new_ok(),
            action(
                "info.fps",
                "帧率",
                "游戏每秒更新多少次，按修改器的计数。",
            )
            .new_ok(),
        ],
        searchable: false,
        tab: false,
    };
    let mut attributes = Vec::new();
    for (c, who) in ["露西亚", "杰森"].iter().enumerate() {
        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));
        for (a, name) in ATTRIBUTE_LABELS.iter().enumerate() {
            attributes.push(
                Item::new(
                    leak(format!("attr.{c}.{a}")),
                    name,
                    leak(format!(
                        "{who}的{name}等级，0-100（角色进度，立即生效）。"
                    )),
                    Kind::Number {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "",
                    },
                )
                .new_test(),
            );
        }
    }
    pages[ATTRIBUTES] = Page {
        title: "属性",
        items: attributes,
        searchable: false,
        tab: false,
    };
    pages[MONEY] = Page {
        title: "金钱",
        items: vec![
            Item::new("money.amount", "金额", "“加钱”一次加多少（每笔最多 $100,000，逐笔校验）。", Kind::Choice(&MONEY_LABELS)).new_test(),
            action("money.give", "加钱（线上/风险）", "通过游戏的背包奖励进剧情钱包（gta6master 的做法）。默认关闭，除非在 ghst-trainer-zh.ini 的 [risky] 下写 money = yes；每一步都写日志。仅限单机。").new_test(),
            action("money.set", "设现金超过 $20,000（风险）", "先备份存档。直接写入现金数值（KillianG 的做法）：加上所选金额，最多到 $2,000,000。现金超过 $20,000 时游戏可能重置或拒绝（尚未在游戏里试过）；GHST 会在 5 秒后读回来。除非 money = yes，否则不可用；仅剧情模式（杰森或露西亚）；每一步都写日志。").new_ok().new_test(),
        ],
        searchable: false,
        tab: false,
    };
    let _ = TABS;
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "world.mission_patches"
                | "settings.about"
                | "settings.hotkeys"
                | "settings.badges"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" | "world.mission_patches" => {
                Value::Bool(crate::config::mission_patches())
            }
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
                let _ = crate::config::write_setting(
                    "menu_side",
                    if i != 0 { "left" } else { "right" },
                );
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
                let _ = crate::config::write_setting("panel_opacity", &format!("{:.0}", v * 100.0));
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
                let _ = crate::config::write_setting("motion", MOTION_WORDS[i.min(2)]);
            }
            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {
                let saved = crate::config::set_mission_patches(on)
                    .err()
                    .map(|why| format!("（{why}；仅本次有效）"))
                    .unwrap_or_default();
                return Ok(Some(if on {
                    format!(
                        "任务脚本修改已开启：“跳过任务”和“失败时跳过检查点”现在可以改剧情脚本字节来跳过任务、失败时跳过检查点；可能和其他 mod 冲突{saved}。"
                    )
                } else {
                    format!(
                        "任务脚本修改已关闭：“跳过任务”和“失败时跳过检查点”又变灰了{saved}。"
                    )
                }));
            }
            ("settings.badges", _) => {
                return Ok(Some("星标：绿星＝新增且已验证；橙星＝新增或修好，请在游戏里试；红星＝失效；灰星＝待定（在等某个东西）。可以同时出现。".into()));
            }
            ("settings.hotkeys", _) => {
                return Ok(Some(format!(
                    "F4 开关菜单；{}。",
                    crate::hotkeys::bindings().describe()
                )));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer 中文版 {}：VIctory-NVIDIA 的 VIper 式修改器菜单。F4 开关；方向键或小键盘移动，回车或 5 选择，退格或 0 返回。仅限单机。GPL-3.0-or-later。",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_population_row_is_in_the_world_page_with_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let item = p
            .iter()
            .flat_map(|p| p.items.iter())
            .find(|i| i.id == "more.population")
            .unwrap();
        assert_eq!(item.label, "交通与人群");
        assert!(item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST));
        assert_eq!(POPULATION_LABELS[0], "跟随游戏");
        assert_eq!(POPULATION_LABELS[1], "关闭（清场）");
        assert_eq!(POPULATION_LABELS.len(), 5);
    }

    #[test]
    fn the_neon_rows_are_three_zones_and_a_colour_all_starred_new_and_pending() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        for (id, label) in [
            ("custom.neon_front", "前部霓虹"),
            ("custom.neon_sides", "侧部霓虹"),
            ("custom.neon_rear", "后部霓虹"),
            ("custom.neon_colour", "霓虹颜色"),
        ] {
            let item = find(id);
            assert_eq!(item.label, label);
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::PENDING),
                "{id}"
            );
        }
        let light = find("custom.light_colour");
        assert!(light.badge.has(Badge::BROKEN) && light.badge.has(Badge::PENDING));
        let ids: Vec<_> = p
            .iter()
            .flat_map(|p| p.items.iter())
            .map(|i| i.id)
            .collect();
        assert!(!ids.contains(&"more.neon") && !ids.contains(&"more.light_colour"));
    }

    #[test]
    fn god_mode_is_the_new_name_of_invincibility_and_set_cash_has_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        let god = find("player.god");
        assert_eq!(god.label, "无敌");
        assert!(god.badge.has(Badge::TEST));
        let set = find("money.set");
        assert!(set.badge.has(Badge::NEW) && set.badge.has(Badge::TEST));
        assert!(find("money.give").badge.has(Badge::TEST));
        assert!(find("settings.badges").help.contains("灰星"));
    }
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "玩家",
                "角色",
                "武器",
                "载具",
                "船只",
                "飞机",
                "传送",
                "世界",
                "设置"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                "治疗",
                "无敌",
                "无限弹药",
                "无限体力",
                "快速奔跑",
                "防弹",
                "防火",
                "防爆",
                "无摔伤",
                "不倒地",
                "角色",
                "关系状态",
                "犯罪状态"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        assert_eq!(vehicles[0], "当前载具");
        assert_eq!(
            &vehicles[1..7],
            [
                "修理与清洁",
                "翻正",
                "推进",
                "载具无敌",
                "引擎",
                "更强动力"
            ]
        );
        assert_eq!(vehicles[7], "更多载具选项");
        assert_eq!(vehicles[8], "生成");
        assert_eq!(
            labels(WORLD)[..11],
            [
                "早晨",
                "正午",
                "傍晚",
                "深夜",
                "冻结时间",
                "天气",
                "慢动作",
                "清理周围",
                "跳过任务",
                "失败时跳过检查点",
                "跳过过场"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            2 + WEAPON_SETS.len() + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "ped.yourself");
        assert_eq!(items[1].label, "Jason");
        assert_eq!(ped_hash(items[1].id), Some(peds::JASON));
        assert_eq!(items[2].label, "Lucia");
        assert_eq!(items[3].label, "Mandy");
        assert_eq!(
            items.len(),
            1 + PEDS.len(),
            "Yourself + every catalog ped, Jason/Lucia/Mandy not repeated"
        );
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("开放水域"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "玩家");
        assert_eq!(v.tab, PLAYER);
        assert!(!v.rows[0].enabled);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer-zh.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("不可用"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
        assert!(
            b.set("settings.hotkeys", Value::None)
                .unwrap()
                .unwrap()
                .contains("Shift+F10 无敌")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("跳过任务"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}
