//! Loose objects grouped by studio.glb mesh. Distances below are 0.1 mm.
//! Each entry has a physical half extent and separate bounds for finding
//! complete pieces of the baked mesh (including labels, lids and handles).
use super::{vec3, Vec3};

#[derive(Clone, Copy)]
pub(in crate::ui::game::vr) enum Shape {
    Box,
    Round,
    Soft,
}
use Shape::*;
pub(in crate::ui::game::vr) struct Entry {
    pub mesh: &'static str,
    pub label: &'static str,
    pub centre: Vec3,
    pub half: Vec3,
    pub mass: f32,
    pub shape: Shape,
    pub cover: Vec3,
}
const fn metres(v: [i32; 3]) -> Vec3 {
    vec3(
        v[0] as f32 * 0.0001,
        v[1] as f32 * 0.0001,
        v[2] as f32 * 0.0001,
    )
}
const fn item(
    mesh: &'static str,
    label: &'static str,
    at: [i32; 3],
    half: [i32; 3],
    grams: i32,
    shape: Shape,
    cover: [i32; 3],
) -> Entry {
    Entry {
        mesh,
        label,
        centre: metres(at),
        half: metres(half),
        mass: grams as f32 * 0.001,
        shape,
        cover: metres(cover),
    }
}

#[rustfmt::skip]
pub(super) static OBJECTS: &[Entry] = &[
    // Bath
    item("Bath", "bath bottle", [64150, 12600, 59130], [504, 1200, 504], 245, Round, [760, 1210, 560]),
    item("Bath", "bath bottle", [64150, 12300, 60460], [378, 900, 378], 245, Round, [760, 910, 560]),
    item("Bath", "bath bottle", [64150, 12650, 61790], [525, 1250, 525], 245, Round, [760, 1260, 560]),
    item("Bath", "cream jar", [64100, 11725, 63650], [650, 325, 650], 117, Round, [670, 327, 670]),
    item("Bath", "cream jar", [64100, 12375, 63650], [650, 325, 650], 117, Round, [670, 327, 670]),
    item("Bath", "rolled towel", [64170, 16860, 59040], [940, 760, 760], 180, Soft, [1020, 820, 820]),
    item("Bath", "rolled towel", [64170, 16860, 60620], [940, 760, 760], 180, Soft, [1020, 820, 820]),
    item("Bath", "rolled towel", [64170, 16860, 62200], [940, 760, 760], 180, Soft, [1020, 820, 820]),
    item("Bath", "rolled towel", [64170, 18170, 59830], [940, 760, 760], 180, Soft, [1020, 820, 820]),
    item("Bath", "bath salts", [64160, 17070, 63880], [620, 970, 620], 420, Round, [660, 980, 660]),
    item("Bath", "scoop", [63430, 16190, 63670], [150, 90, 830], 32, Box, [170, 110, 850]),
    // Toilet
    item("Toilet", "brush holder", [54830, 2245, 48230], [730, 2245, 730], 510, Round, [770, 2250, 770]),
    item("Toilet", "paper roll", [47790, 5840, 47980], [650, 620, 620], 127, Soft, [690, 1630, 860]),
    // Vanity
    item("Vanity", "rolled towel", [45360, 3270, 65955], [710, 710, 1630], 194, Soft, [760, 760, 1690]),
    item("Vanity", "rolled towel", [46830, 3270, 65955], [710, 710, 1630], 194, Soft, [760, 760, 1690]),
    item("Vanity", "rolled towel", [48300, 3270, 65955], [710, 710, 1630], 194, Soft, [760, 760, 1690]),
    item("Vanity", "basket", [51030, 3295, 66330], [1680, 745, 1800], 360, Box, [1750, 770, 2010]),
    item("Vanity", "soap tray", [45240, 8980, 66280], [730, 100, 1590], 165, Box, [740, 102, 1600]),
    item("Vanity", "soap tray", [52380, 8980, 66280], [730, 100, 1590], 165, Box, [740, 102, 1600]),
    item("Vanity", "soap pump", [52380, 10070, 66910], [460, 1110, 460], 280, Round, [510, 1120, 680]),
    item("Vanity", "soap", [52380, 9120, 65270], [370, 160, 500], 95, Box, [380, 170, 510]),
    item("Vanity", "toothbrush cup", [45240, 9550, 66800], [490, 590, 490], 130, Round, [510, 600, 510]),
    item("Vanity", "toothbrush", [44940, 10310, 66750], [170, 1150, 80], 27, Box, [290, 1190, 170]),
    item("Vanity", "toothbrush", [45540, 10310, 66750], [170, 1150, 80], 27, Box, [290, 1190, 170]),
    item("Vanity", "vanity jar", [45240, 9310, 65430], [430, 350, 430], 90, Round, [450, 360, 450]),
    item("Vanity", "bath towel", [42420, 11560, 67340], [1000, 2780, 230], 350, Soft, [1040, 2870, 400]),
    // Kitchen
    item("Kitchen", "tea caddy", [-37200, 21840, 61200], [1050, 1740, 1050], 430, Round, [1070, 1750, 1070]),
    item("Kitchen", "tea caddy", [-37200, 21490, 64160], [1050, 1390, 1050], 430, Round, [1070, 1400, 1070]),
    item("Kitchen", "tea caddy", [-37200, 22025, 68130], [1050, 1925, 1050], 430, Round, [1070, 1935, 1070]),
    item("Kitchen", "cutting board", [-38580, 11330, 61730], [160, 2050, 1395], 620, Box, [190, 2060, 1415]),
    item("Kitchen", "cutting board", [-38070, 11040, 62890], [160, 1760, 1135], 620, Box, [190, 1770, 1155]),
    item("Kitchen", "tea towel", [-32000, 6010, 50030], [160, 1850, 1170], 173, Soft, [230, 1870, 1200]),
    item("Kitchen", "postcard", [-30200, 15570, 43080], [40, 1170, 1020], 11, Box, [50, 1240, 1110]),
    item("Kitchen", "shopping list", [-30190, 14670, 40700], [50, 1050, 770], 10, Box, [70, 1060, 790]),
    item("Kitchen", "magnet", [-30110, 16440, 43180], [80, 190, 190], 25, Box, [90, 200, 200]),
    item("Kitchen", "magnet", [-30110, 15580, 40740], [80, 190, 190], 25, Box, [90, 200, 200]),
    item("Kitchen", "fruit magnet", [-30140, 18060, 40200], [140, 470, 450], 42, Box, [160, 560, 480]),
    // DiningTable
    item("DiningTable", "fruit bowl", [-17730, 8250, 66120], [1330, 400, 1330], 385, Round, [1350, 410, 1350]),
    item("DiningTable", "flower vase", [-17730, 8800, 62520], [810, 950, 810], 530, Round, [1620, 3350, 1630]),
    // DeskShared
    item("DeskShared", "keyboard", [-690, 8150, -22750], [2610, 270, 940], 680, Box, [2630, 272, 960]),
    item("DeskShared", "mouse", [3060, 8160, -22760], [480, 280, 780], 85, Box, [530, 290, 790]),
    // Wastebasket
    item("Wastebasket", "wastebasket", [8170, 1930, -25260], [1520, 1900, 1520], 570, Round, [1640, 1940, 1640]),
    // BedShared
    item("BedShared", "pillow", [-25000, 6500, 13320], [2820, 940, 1900], 630, Soft, [2900, 1640, 2030]),
    item("BedShared", "pillow", [-19030, 6500, 13320], [2820, 940, 1900], 630, Soft, [2900, 1640, 2030]),
    // WardrobeShared
    item("WardrobeShared", "folded clothes", [24200, 1920, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 3040, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 4160, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 7690, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 8810, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 9930, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 12870, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 13990, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    item("WardrobeShared", "folded clothes", [24200, 15110, 12100], [1890, 540, 3490], 485, Soft, [1930, 550, 3510]),
    // Library
    item("Library", "book", [-27500, 19964, -1225], [1190, 1099, 375], 385, Box, [1230, 1105, 381]),
    item("Library", "book", [-27500, 20136, -538], [1190, 1271, 291], 385, Box, [1230, 1277, 297]),
    item("Library", "book", [-27500, 20172, 200], [1190, 1307, 427], 385, Box, [1230, 1313, 433]),
    item("Library", "book", [-27500, 20520, 862], [1190, 1655, 215], 385, Box, [1230, 1661, 221]),
    item("Library", "book", [-27500, 20220, 1425], [1190, 1355, 327], 385, Box, [1230, 1361, 333]),
    item("Library", "book", [-27500, 20530, 2026], [1190, 1665, 255], 385, Box, [1230, 1671, 261]),
    item("Library", "book", [-27500, 20464, 2577], [1190, 1600, 276], 385, Box, [1230, 1606, 282]),
    item("Library", "book", [-27500, 20566, 3187], [1190, 1702, 314], 385, Box, [1230, 1708, 320]),
    item("Library", "book", [-27500, 20300, 3830], [1190, 1435, 308], 385, Box, [1230, 1441, 314]),
    item("Library", "book", [-27500, 25648, -1215], [1190, 1503, 385], 385, Box, [1230, 1509, 391]),
    item("Library", "book", [-27500, 25766, -550], [1190, 1622, 261], 385, Box, [1230, 1628, 267]),
    item("Library", "book", [-27500, 25886, -30], [1190, 1742, 238], 385, Box, [1230, 1748, 244]),
    item("Library", "book", [-27500, 25368, 593], [1190, 1222, 365], 385, Box, [1230, 1228, 371]),
    item("Library", "book", [-27500, 25471, 1400], [1190, 1326, 421], 385, Box, [1230, 1332, 427]),
    item("Library", "book", [-27500, 25672, 2247], [1190, 1527, 407], 385, Box, [1230, 1533, 413]),
    item("Library", "book", [-27500, 25478, 2961], [1190, 1333, 287], 385, Box, [1230, 1339, 293]),
    // GameShelf
    item("GameShelf", "card box", [27370, 18540, -19390], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    item("GameShelf", "card box", [27370, 19150, -19390], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    item("GameShelf", "card box", [27370, 19760, -19390], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    item("GameShelf", "card box", [27370, 18540, -2710], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    item("GameShelf", "card box", [27370, 19150, -2710], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    item("GameShelf", "card box", [27370, 19760, -2710], [1110, 295, 550], 211, Box, [1130, 300, 560]),
    // MediaUnit
    item("MediaUnit", "game case", [35150, 2450, 70670], [130, 830, 670], 94, Box, [150, 840, 680]),
    item("MediaUnit", "game case", [35810, 2430, 69900], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 69750], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 69600], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 69450], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35150, 2450, 78330], [130, 830, 670], 94, Box, [150, 840, 680]),
    item("MediaUnit", "game case", [35810, 2430, 79100], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 79250], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 79400], [700, 810, 70], 85, Box, [720, 820, 73]),
    item("MediaUnit", "game case", [35810, 2430, 79550], [700, 810, 70], 85, Box, [720, 820, 73]),
    // Console
    item("Console", "gamepad", [35500, 2470, 72840], [680, 420, 990], 270, Box, [870, 650, 1040]),
    item("Console", "gamepad", [35500, 2470, 76160], [680, 420, 990], 270, Box, [870, 650, 1040]),
    // Workbench
    item("Workbench", "sample roll", [-31510, 10470, 95260], [610, 880, 610], 220, Round, [640, 920, 650]),
    item("Workbench", "sample roll", [-28970, 10598, 95260], [610, 1008, 610], 220, Round, [640, 1048, 650]),
    item("Workbench", "sample roll", [-26430, 10281, 95260], [610, 691, 610], 220, Round, [640, 731, 650]),
    item("Workbench", "sample roll", [-23890, 10621, 95260], [610, 1031, 610], 220, Round, [640, 1071, 650]),
    item("Workbench", "sample roll", [-21350, 10437, 95260], [610, 847, 610], 220, Round, [640, 887, 650]),
    item("Workbench", "sample roll", [-18810, 10368, 95260], [610, 778, 610], 220, Round, [640, 818, 650]),
    item("Workbench", "swatch fan", [-22400, 8760, 92080], [1890, 130, 1280], 185, Box, [2000, 132, 1350]),
    item("Workbench", "notepad", [-26850, 8750, 92400], [1280, 120, 1560], 260, Box, [1330, 120, 1610]),
    item("Workbench", "pencil", [-26765, 8910, 92355], [750, 50, 620], 14, Box, [800, 70, 670]),
    item("Workbench", "ruler", [-26250, 8660, 90630], [1670, 30, 130], 47, Box, [1680, 30, 140]),
    item("Workbench", "brush cup", [-32380, 9360, 91390], [790, 840, 790], 240, Round, [810, 850, 810]),
    item("Workbench", "paintbrush", [-31680, 10345, 91390], [230, 1445, 230], 31, Box, [430, 1535, 390]),
    item("Workbench", "paintbrush", [-32896, 10220, 91829], [230, 1320, 230], 31, Box, [430, 1410, 390]),
    item("Workbench", "paintbrush", [-32319, 10274, 90742], [230, 1374, 230], 31, Box, [430, 1464, 390]),
    item("Workbench", "paintbrush", [-31954, 10430, 91906], [230, 1530, 230], 31, Box, [430, 1620, 390]),
    item("Workbench", "paintbrush", [-33069, 10464, 91277], [230, 1564, 230], 31, Box, [430, 1654, 390]),
    item("Workbench", "paintbrush", [-31789, 10328, 91041], [230, 1428, 230], 31, Box, [430, 1518, 390]),
    item("Workbench", "paintbrush", [-32562, 10217, 92018], [230, 1317, 230], 31, Box, [430, 1407, 390]),
    // Kitchen
    item("Kitchen", "potted plant", [-35790, 10195, 81330], [1067, 915, 1067], 600, Round, [2421, 4336, 2430]),
    // Library
    item("Library", "potted plant", [-27460, 19479, 13380], [717, 614, 717], 600, Round, [1626, 2912, 1632]),
    // Planters
    item("Planters", "potted plant", [10450, 8606, -25440], [941, 806, 941], 600, Round, [2134, 3822, 2142]),
    // Workbench
    item("Workbench", "potted plant", [-17760, 9336, 92590], [963, 826, 963], 600, Round, [2184, 3913, 2193]),
    // MediaUnit
    item("MediaUnit", "potted plant", [36600, 6380, 86630], [571, 490, 571], 600, Round, [1295, 2320, 1300]),
];
