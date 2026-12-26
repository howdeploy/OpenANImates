//! Line icons, drawn as strokes with round ends. The general ones are the SL UI Library's own
//! drawings (MIT); character and room actions are drawn here to match them.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub(in crate::ui) enum Icon {
    Check,
    Chevron,
    Comment,
    Sliders,
    Close,
    Microphone,
    Send,
    Plus,
    Shirt,
    Drop,
    Pose,
    Hem,
    Music,
    Stocking,
    Hammer,
    Power,
    Dance,
    Book,
    Window,
    User,
    Palette,
    Sun,
    Moon,
    Heart,
    Armchair,
    Bed,
    Mug,
    Slide,
    Drawer,
    Curtain,
    Wardrobe,
    Display,
    Cursor,
    Mouse,
    GetUp,
    Sitting,
    Sofa,
    SharedSofa,
    DoubleBed,
    LayDown,
    Rise,
    RollIn,
    RollOut,
    DoorOpen,
    DoorClosed,
    Casement,
    TakeMug,
    SetMug,
    SipMove,
    Tea,
    Coffee,
    Clock,
    TakeRemote,
    SetRemote,
    Phone,
    Table,
    Shelf,
    UnfoldBoard,
    FoldBoard,
    Chess,
    NewChess,
    Cigarette,
    Flame,
    Inhale,
    Ashtray,
    Inspect,
    Tv,
    Cradle,
    CarryShoulder,
    Hug,
    BackHug,
    Crouch,
    Lean,
    Feet,
    BlanketLap,
    BlanketShoulders,
    CoverGuest,
    UncoverGuest,
    Cocoon,
    Uncover,
    Swap,
    Bath,
    InviteBath,
    FaceBath,
    TandemBath,
    Soap,
    Duck,
    AddDuck,
    RemoveDuck,
    Splash,
    Scenes,
    Play,
    Stop,
    Finish,
    FastForward,
    Phases,
    Return,
    ClosedWindow,
    ClosedCurtain,
    ClosedDrawer,
    BathLock258,
    BathUnlock258,
    OpenWardrobe,
    WkTransfer,
    WkArtHeart,
    WkArtRosetta,
    WkArtTulip,
    WkLatte,
    WkEspresso,
    WkSipMug,
    WkPizzaServe,
    WkPizzaBake,
    WkOvenOpen,
    WkOvenClose,
    WkOvenMode,
    WkRinse,
    WkKettle,
    WkLampOn,
    WkLampOff,
    WkFanStop,
    WkHeat,
    WkHeatOff,
    WkEggs,
    WkFlip,
    WkPancakes,
    WkPlate,
    WkServe,
    WkBowl,
    WkIngredientIn,
    WkPause,
    WkSlice,
    WkFruit,
    WkNextRecipe,
    WkEat,
    WkDishTake,
    WkDishSet,
    WkOfferDrink,
    WkClear,
    WkToast,
    WkBlender,
    WkFrother,
    WkFoam,
    WkPackage,
    WkPackageSeal,
    WkPackageOpen,
    WkDrinkSet,
    WkDose,
    WkTopUp,
    WkIce,
    WkCitrus,
    WkTumbler,
    WkCan,
    WkBottle,
    WkCanOpen,
    WkBottleOpen,
    WkOpenSip,
    WkInspectCan,
    WkInspectBottle,
    WkCrush,
    WkRecycle,
    WkSandwich,
    WkIceCream,
    WkCookie,
    WkFan1,
    WkFan2,
    WkFan3,
    WkTomatoPlus,
    WkTomatoMinus,
    WkCheesePlus,
    WkCheeseMinus,
    WkBasilPlus,
    WkBasilMinus,
    WkMushroomPlus,
    WkMushroomMinus,
    WhHomePcChair,
    WhHomeBeanbag,
    WhHomeToilet,
    WhHomeBedSit,
    WhHomeTubRim,
    WhHomeLowerGuest,
    WhHomeInviteSofa,
    WhHomeJoinBath,
    WhHomePhoneTake,
    WhHomePhonePlace,
    WhHomePhoneCharge,
    WhHomeOs,
    WhHomeStream,
    WhHomeStreamStop,
    WhHomeMirrorDisplay,
    WhHomeBrowse,
    WhHomeDeviceOff,
    WhHomeTowerOn,
    WhHomeTowerOff,
    WhHomeLampOn,
    WhHomeLampOff,
    WhHomeShowerOn,
    WhHomeShowerOff,
    WhHomeEntry,
    WhHomeConsole,
    WhHomeWorkbench,
    WhHomeGamePlace,
    WhHomeGameStore,
    WhHomeKitOut,
    WhHomeKitIn,
    WhHomeShoeOut,
    WhHomeShoeIn,
    WhHomeValetOut,
    WhHomeValetIn,
    WhHomeRail,
    WhHomeBasket,
    WhHomeDinnerInvite,
    WhHomeDinnerEnd,
    WhHomeServePlate,
    WhHomeServeDrink,
}

enum Part {
    Path(&'static str),
    Circle(f32, f32, f32),
    Rect { x: f32, y: f32, w: f32, h: f32, r: f32 },
}
use Part::{Circle, Path};

impl Icon {
    /// The side of the drawing's square and its parts.
    fn drawing(self) -> (f32, &'static [Part]) {
        const CHAIR: Part = Path("M3 5v10a2 2 0 0 0 2 2h10M6 17v4M14 17v4M7 6v7h8");
        const SOFA: Part = Path("M6 14v-2a2 2 0 0 0-4 0v4a3 3 0 0 0 3 3h14a3 3 0 0 0 3-3v-4a2 2 0 0 0-4 0v2ZM5 19v2M19 19v2");
        const CUP: Part = Path("M3 10h11v6a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4ZM14 12h1.5a2.5 2.5 0 0 1 0 5H14");
        const REMOTE: Part = Part::Rect { x:3.,y:2.,w:10.,h:20.,r:3. };
        const REMOTE_KEYS: Part = Path("M7 6h2M6.5 16v1.5M9.5 16v1.5");
        const TUB: Part = Path("M2 12h20M3 12l1.5 5a4 4 0 0 0 4 2.5h7a4 4 0 0 0 4-2.5l1.5-5M7 20v1.5M17 20v1.5");
        const DUCK: Part = Path("M6 12a4.5 4.5 0 1 1 7-3l-1 3c3 1 6 0 9-2 0 6-2 10-9 10H9a5 5 0 0 1-3-8ZM4 8l-2 2 3 1M7.5 8h.2M10 15c1.5 1.5 4 1.5 6 0");
        match self {
            Self::Book => (
                24.,
                &[Path(
                    "M4.5 5.5A1.5 1.5 0 0 1 6 4h4.5A2.5 2.5 0 0 1 12 5.4 2.5 2.5 0 0 1 13.5 4H18a1.5 1.5 0 0 1 1.5 1.5v12A1.5 1.5 0 0 1 18 19h-4.5A1.5 1.5 0 0 0 12 20.2 1.5 1.5 0 0 0 10.5 19H6a1.5 1.5 0 0 1-1.5-1.5ZM12 5.5v14.2",
                )],
            ),
            Self::Check => (28., &[Path("m6 14.5 5.5 5.5L22.5 8.5")]),
            Self::Chevron => (28., &[Path("m8.5 11.5 5.5 5.5 5.5-5.5")]),
            Self::Comment => (
                28.,
                &[Path(
                    "M7 5.5h14a3 3 0 0 1 3 3v9.5a3 3 0 0 1-3 3h-8.5l-5.5 3.5v-4.2a3 3 0 0 1-3-2.8V8.5a3 3 0 0 1 3-3ZM9.5 11.2h9M9.5 15.2h6",
                )],
            ),
            Self::Sliders => (
                24.,
                &[
                    Path("M4 7h2.5M11.5 7H20M4 17h9.5M18.5 17H20"),
                    Circle(9., 7., 2.5),
                    Circle(16., 17., 2.5),
                ],
            ),
            Self::Close => (24., &[Path("m7 7 10 10M17 7 7 17")]),
            Self::Microphone => (
                32.,
                &[
                    Part::Rect { x: 12., y: 4.5, w: 8., h: 14., r: 4. },
                    Path("M8.5 14.5v1.5a7.5 7.5 0 0 0 15 0v-1.5M16 23.5v4M12 27.5h8"),
                ],
            ),
            Self::Send => (24., &[Path("m4 5 16 7-16 7 3-7Zm3 7h6.5")]),
            Self::Plus => (28., &[Path("M14 5.5v17M5.5 14h17")]),
            Self::Shirt => (
                24.,
                &[Path(
                    "M9 4.5a3 3 0 0 0 6 0l4.5 2.5-1.8 3.6-2.2-1v9a1.5 1.5 0 0 1-1.5 1.5h-4a1.5 1.5 0 0 1-1.5-1.5v-9l-2.2 1L4.5 7Z",
                )],
            ),
            Self::Drop => (
                24.,
                &[Path(
                    "M12 3.5c3.4 4.1 6 7.4 6 10.6a6 6 0 0 1-12 0c0-3.2 2.6-6.5 6-10.6ZM9.6 15.2a2.6 2.6 0 0 0 2.4 1.8",
                )],
            ),
            Self::Pose => (
                24.,
                &[
                    Circle(12., 5.2, 2.2),
                    Path("M6.5 10.5c1.8-1 3.7-1.3 5.5-1.3 1.8 0 3.7.3 5.5 1.3M12 9.5v5.3M12 14.8l-3 5.5M12 14.8l3 5.5"),
                ],
            ),
            Self::Hem => (
                24.,
                &[Path(
                    "M8.5 4.5h7a1 1 0 0 1 1 .8l3 12.7a1.5 1.5 0 0 1-1.5 1.8H6a1.5 1.5 0 0 1-1.5-1.8l3-12.7a1 1 0 0 1 1-.8ZM8 7.8h8M10.8 11.2 10 17.5M13.2 11.2l.8 6.3",
                )],
            ),
            Self::Music => (
                24.,
                &[
                    Path("M9.5 17.5V6.5l9.5-2v11M9.5 10l9.5-2"),
                    Circle(7.2, 17.5, 2.3),
                    Circle(16.7, 15.5, 2.3),
                ],
            ),
            Self::Stocking => (
                24.,
                &[Path(
                    "M9 3.5h6v8.2l3.4 4.8a2.4 2.4 0 0 1-2 3.8H13a2.8 2.8 0 0 1-2.5-1.6L9 15.5V3.5ZM9 6.8h6",
                )],
            ),
            Self::Hammer => (
                24.,
                &[Path(
                    "M12.7 5.7l5.6 5.6-2.2 2.2-1.65-1.65-7.4 7.4a1.63 1.63 0 0 1-2.3-2.3l7.4-7.4-1.65-1.65Z",
                )],
            ),
            Self::Power => (24., &[Path("M12 4v7.5M7.2 6.8a7.2 7.2 0 1 0 9.6 0")]),
            Self::Dance => (
                24.,
                &[
                    Circle(13.5, 4.8, 2.),
                    Path("M12.5 8.5 10.5 13.5l3.5 2.5-1.2 4.2M10.5 13.5l-4.2 1.8M12.2 9.5l4.3-.8 2.2-2.7M10.5 13.5l-2 4.2-2.8 1.3"),
                ],
            ),
            Self::Window => (
                24.,
                &[
                    Part::Rect { x: 3.5, y: 4.5, w: 17., h: 15., r: 3. },
                    Path("M3.5 9.5h17"),
                ],
            ),
            Self::User => (
                24.,
                &[
                    Circle(12., 8., 3.5),
                    Path("M5.5 19.5a6.5 6.5 0 0 1 13 0"),
                ],
            ),
            Self::Palette => (
                24.,
                &[
                    Path("M12 3.5a8.5 8.5 0 1 0 0 17h1.2a2.2 2.2 0 0 0 1.6-3.7 1.8 1.8 0 0 1 1.3-3.1H18a2.5 2.5 0 0 0 2.5-2.5C20.5 6.9 16.7 3.5 12 3.5Z"),
                    Circle(8.2, 10.2, 1.0),
                    Circle(11.4, 7.6, 1.0),
                    Circle(15.2, 8.6, 1.0),
                ],
            ),
            Self::Sun => (
                24.,
                &[
                    Circle(12., 12., 4.0),
                    Path("M12 3.5v2M12 18.5v2M3.5 12h2M18.5 12h2M6 6l1.4 1.4M16.6 16.6 18 18M18 6l-1.4 1.4M7.4 16.6 6 18"),
                ],
            ),
            Self::Moon => (
                24.,
                &[Path("M18.5 14.5A7.2 7.2 0 0 1 9.5 5.5a7.5 7.5 0 1 0 9 9Z")],
            ),
            Self::Heart => (
                24.,
                &[Path("M12 19.5c0 0-6.5-4.3-8.1-8.1a4.6 4.6 0 0 1 8.1-3.6 4.6 4.6 0 0 1 8.1 3.6c-1.6 3.8-8.1 8.1-8.1 8.1Z")],
            ),
            Self::Armchair => (24., &[
                Path("M6 11V6a3 3 0 0 1 3-3h6a3 3 0 0 1 3 3v5M7 15v-3a2 2 0 0 0-4 0v4a3 3 0 0 0 3 3h12a3 3 0 0 0 3-3v-4a2 2 0 0 0-4 0v3ZM6 19v2M18 19v2"),
            ]),
            Self::Bed => (24., &[
                Path("M3 5v15M3 16h18v4M3 12h8V8h6a4 4 0 0 1 4 4v4M6 9h2"),
            ]),
            Self::Mug => (24., &[
                Path("M4 9h13v7a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4ZM17 10h1a3 3 0 0 1 0 6h-1M8 6c2-1-2-2 0-3M13 6c2-1-2-2 0-3"),
            ]),
            Self::Slide => (24., &[Path("M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4")]),
            Self::Drawer => (24., &[
                Path("M3 10h18v9H3ZM3 10l3-6h12l3 6M10 14h4"),
            ]),
            Self::Curtain => (24., &[
                Path("M2 4h20M4 4v16h5l-2-7c3-2 4-5 4-9M20 4v16h-5l2-7c-3-2-4-5-4-9M4 13h3M17 13h3"),
            ]),
            Self::Wardrobe => (24., &[
                Part::Rect { x:4.,y:3.,w:16.,h:17.,r:1.5 },
                Path("M12 3v17M9 10v3M15 10v3M6 20v1M18 20v1"),
            ]),
            Self::Display => (24., &[
                Part::Rect { x:2.,y:4.,w:20.,h:13.,r:2. }, Path("M12 17v3M8 20h8"),
            ]),
            Self::Cursor => (24., &[Path("M5 3l15 10-7 1-3 7Z")]),
            Self::Mouse => (24., &[
                Part::Rect { x:5.5,y:2.,w:13.,h:20.,r:6.5 }, Path("M12 6v4"),
            ]),
            Self::GetUp => (24., &[Path("M5 19h14M12 15V4M7 9l5-5 5 5")]),
            Self::Sitting => (24., &[
                Circle(9., 4.6, 2.4), Path("M9 10v3a1 1 0 0 0 1 1h6l2 7h3M3 9l2 8h8M6 17v4M9 10l4 1h3"),
            ]),
            Self::Sofa => (24., &[SOFA, Path("M5 10V7a3 3 0 0 1 3-3h8a3 3 0 0 1 3 3v3M12 5v9")]),
            Self::SharedSofa => (24., &[SOFA, Circle(8., 6., 2.8), Circle(16., 6., 2.8)]),
            Self::DoubleBed => (24., &[
                Path("M4 12V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v6M6 11V8h4v3M14 11V8h4v3M2 20v-6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v6M2 17h20"),
            ]),
            Self::LayDown => (24., &[Path("M3 8v12M3 17h18v3M3 13h7M6 10h2M16 3v10M12 9l4 4 4-4")]),
            Self::Rise => (24., &[Circle(8., 7., 3.2), Path("M2 20v-2a6 5 0 0 1 12 0v2M18 15V4M14.5 7.5L18 4l3.5 3.5")]),
            Self::RollIn => (24., &[CHAIR, Path("M12 8h9M17 4l4 4-4 4")]),
            Self::RollOut => (24., &[CHAIR, Path("M21 8h-9M16 4l-4 4 4 4")]),
            Self::DoorOpen => (24., &[Path("M4 20V4h14a2 2 0 0 1 2 2v14h-4M4 4l10-2v20L4 20M10.5 12v1")]),
            Self::DoorClosed => (24., &[Path("M5 20V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v15M2 20h20M14 12h2")]),
            Self::Casement => (24., &[Path("M3 4h18v16H3ZM12 4v16M3 4l6 3v10l-6 3M12 12h9")]),
            Self::TakeMug => (24., &[CUP, Path("M18 9V2.5M15 5.5l3-3 3 3M7 7V5")]),
            Self::SetMug => (24., &[CUP, Path("M18 2.5V9M15 6l3 3 3-3M7 7V5")]),
            Self::SipMove => (24., &[CUP, Path("M7 7V4M11 5h10M18 2l3 3-3 3")]),
            Self::Tea => (24., &[
                Path("M5 18C.5 13 3 6 11 5c4-.5 7-.5 9-2 1 8-1 16-9 16-2 0-4 0-6-1ZM3 21l12-12M10 14h5"),
            ]),
            Self::Coffee => (24., &[
                Path("M6 6C11 1 17 2 20 5c3 4 1 10-3 13c-4 3-10 5-13 1C1 15 2 10 6 6ZM19 4c-9 0-5 15-14 16"),
            ]),
            Self::Clock => (24., &[Circle(12., 12., 9.), Path("M12 6v6l4 2")]),
            Self::TakeRemote => (24., &[REMOTE, REMOTE_KEYS, Circle(8., 11., 2.), Path("M19 17V6M16 9l3-3 3 3")]),
            Self::SetRemote => (24., &[REMOTE, REMOTE_KEYS, Circle(8., 11., 2.), Path("M19 6v11M16 14l3 3 3-3")]),
            Self::Phone => (24., &[Path("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2H8a2 2 0 0 1 -2 -2V4a2 2 0 0 1 2 -2ZM11 5h2M10 19h4")]),
            Self::Table => (24., &[Path("M2 13h20v3H2ZM5 16v5M19 16v5M12 2v8M8 6l4 4 4-4")]),
            Self::Shelf => (24., &[Path("M2 17h20M6 17v3M18 17v3M4 14V4h4v10M11 14V6M17 14l-3-9 4-1 3 9")]),
            Self::UnfoldBoard => (24., &[Path("M2 11l10-3 10 3v10l-10-3-10 3ZM12 8v10M3 5h6M6 2 3 5l3 3M15 5h6M18 2l3 3-3 3")]),
            Self::FoldBoard => (24., &[Path("M3 12l9-4 9 4v9l-9-4-9 4ZM12 8v9M2 5h6M5 2l3 3-3 3M22 5h-6M19 2l-3 3 3 3")]),
            Self::Chess => (24., &[Path("M5 3h3v3h3V3h2v3h3V3h3v6l-3 3 1 6H7l1-6-3-3ZM8 12h8M6 18l-2 3h16l-2-3")]),
            Self::NewChess => (24., &[
                Circle(9., 6., 3.5), Path("M5 11h8M7 11c0 3-1 5-3 7l-1 3h12l-1-3c-2-2-3-4-3-7M18 4v7M14.5 7.5h7"),
            ]),
            Self::Cigarette => (24., &[Path("M2 15h20v4H2ZM7 15v4M19 15v4M19 11c0-4-6-3-6-8M22 9c0-3-4-3-4-6")]),
            Self::Flame => (24., &[
                Path("M10 2c1 6-6 7-6 12a8 8 0 0 0 16 0c0-3-2-6-4-7 0 3-1 4-2 4 0-4-2-7-4-9ZM12 21c-4-1-3-4 0-7 2 2 4 5 0 7Z"),
            ]),
            Self::Inhale => (24., &[
                Path("M3 19c4-5 8-4 10-3h7M3 19c4 3 8 3 11 1M6 12c-2-4 3-5 2-9M12 12c-2-4 3-5 2-9M18 12c-2-3 2-4 2-7"),
            ]),
            Self::Ashtray => (24., &[Path("M2 15h20l-2 5H4ZM4 15v-3h5M12 11l7-8 3 3-7 8ZM16 7l3 3")]),
            Self::Inspect => (24., &[Circle(10., 10., 7.), Path("M15 15l6 6")]),
            Self::Tv => (24., &[Part::Rect { x:2.,y:4.,w:20.,h:14.,r:2. }, Path("M10 8l5 3-5 3ZM7 21h10")]),
            Self::Cradle => (24., &[
                Circle(12., 5., 2.8), Circle(4.5, 11., 2.3), Path("M9 10h6M3 16c3 2 7 3 10 2l6-3 2-5M8 13l5 2 4-4M7 18v3M17 16v5"),
            ]),
            Self::CarryShoulder => (24., &[
                Circle(9., 5., 2.7), Circle(19., 11.5, 2.5), Path("M3 14V9l3 2 6-2a5 5 0 0 1 4 5v7M8 21v-6l3 1 3-3M4 17v4"),
            ]),
            Self::Hug => (24., &[
                Circle(7.5, 6.5, 3.2), Circle(16.5, 6.5, 3.2), Path("M2 19v-4a4 4 0 0 1 6-3.5l8 4M22 19v-4a4 4 0 0 0-6-3.5L12 14M6 16l7 4a3 3 0 0 0 4-2"),
            ]),
            Self::BackHug => (24., &[
                Circle(9., 5., 2.8), Circle(15., 10., 3.2), Path("M3 20v-6a4 4 0 0 1 6-3.6M6 14l5 4h6M19 14a5 5 0 0 1 2 4v3M9 17v4"),
            ]),
            Self::Crouch => (24., &[Circle(14., 5., 2.7), Path("M10 9l-5 7 9-2-4 7h6M10 9l4 2h6M3 21h3")]),
            Self::Lean => (24., &[
                Circle(7., 7., 3.5), Circle(15., 9., 3.2), Path("M2 20v-2a5 5 0 0 1 5-5h1c3 0 5 2 5 6v1M14 15c5-1 8 1 8 5"),
            ]),
            Self::Feet => (24., &[Circle(18., 11., 2.8), Path("M2 7v11h20M4 11l4 3 3-3 3 3M5 18v3M19 18v3")]),
            Self::BlanketLap => (24., &[
                Circle(12., 5., 2.8), Path("M6 13v-1a3 3 0 0 1 3-2h6a3 3 0 0 1 3 2v1M3 21l2-7h14l2 7ZM9 18v3M15 18v3"),
            ]),
            Self::BlanketShoulders => (24., &[Circle(12., 5.5, 3.3), Path("M3 21l2-10 7 3 7-3 2 10ZM12 14l-2 7M15 17l1 4")]),
            Self::CoverGuest => (24., &[
                Circle(17.5, 8., 3.2), Path("M2 18l3-8 9 2 6 6ZM14 12l-3 6M2 21h20M7 2v5M4 4l3 3 3-3"),
            ]),
            Self::UncoverGuest => (24., &[
                Circle(17.5, 8., 3.2), Path("M2 18l3-8 7 2-4 6ZM11 15l4-1 5 4M2 21h20M7 7V2M4 5l3-3 3 3"),
            ]),
            Self::Cocoon => (24., &[Path("M2 20l5-13a5.5 5.5 0 0 1 10 0l5 13ZM9 16l5 4M15 16l-3 2"), Circle(12., 10., 3.)]),
            Self::Uncover => (24., &[Path("M3 7h9v6h6v8H3ZM12 7l6 6M18 10V2M14.5 5.5L18 2l3.5 3.5")]),
            Self::Swap => (24., &[Path("M3 10a9 9 0 0 1 15-4l3 3M21 3v6h-6M21 14a9 9 0 0 1-15 4l-3-3M3 21v-6h6")]),
            Self::Bath => (24., &[TUB, Circle(7., 8., 2.), Circle(12., 4., 1.4), Circle(16., 9., 2.5)]),
            Self::InviteBath => (24., &[TUB, Circle(8., 5., 2.6), Path("M3 12a5 3 0 0 1 10 0M18 3v6M15 6h6")]),
            Self::FaceBath => (24., &[TUB, Circle(5.5, 5., 2.6), Circle(18.5, 5., 2.6), Path("M5 9l4 3M19 9l-4 3")]),
            Self::TandemBath => (24., &[TUB, Circle(5., 4.5, 2.5), Circle(12., 7.5, 2.5), Path("M5 9l3 3M15 12l4-3")]),
            Self::Soap => (24., &[
                Part::Rect { x:3.,y:10.,w:18.,h:10.,r:5. }, Path("M8 15h8"), Circle(8., 6., 1.6), Circle(15., 4.5, 2.5),
            ]),
            Self::Duck => (24., &[DUCK]),
            Self::AddDuck => (24., &[DUCK, Path("M19 2v6M16 5h6")]),
            Self::RemoveDuck => (24., &[DUCK, Path("M16 5h6")]),
            Self::Splash => (24., &[
                Path("M2 19c3-4 7 3 10 0 3-3 7 4 10 0M5 15l-3-3M19 15l3-3M12 2c-2 3-4 6-4 8a4 4 0 0 0 8 0c0-2-2-5-4-8Z"),
            ]),
            Self::Scenes => (24., &[
                Path("M3 10h18v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2ZM3 10l-1-4 18-4 1 4ZM7 5l4 3M13 4l4 3M10 14l4 2-4 2Z"),
            ]),
            Self::Play => (24., &[Path("M6 3l15 9-15 9Z")]),
            Self::Stop => (24., &[Part::Rect { x:4.,y:4.,w:16.,h:16.,r:2.5 }]),
            Self::Finish => (24., &[Path("M5 21V4c6-4 9 4 16 0v10c-7 4-10-4-16 0")]),
            Self::FastForward => (24., &[Path("M4 5l7 7-7 7M13 5l7 7-7 7")]),
            Self::Phases => (24., &[
                Circle(6., 5., 2.5), Circle(18., 5., 2.5), Circle(6., 19., 2.5), Path("M6 8v8M6 15c4-5 12 0 12-7"),
            ]),
            Self::Return => (24., &[Path("M8 4l-6 6 6 6M3 10h11a7 7 0 0 1 7 7v2")]),
            Self::ClosedWindow => (24., &[Path("M3 4h18v16H3ZM12 4v16M3 12h18M2 21h20")]),
            Self::ClosedCurtain => (24., &[Path("M2 4h20M4 4v16h16V4M12 5v15M8 5 7 20M16 5l1 15")]),
            Self::BathLock258 => (24., &[Part::Rect{x:5.,y:11.,w:14.,h:10.,r:2.},Path("M8 11V7a4 4 0 0 1 8 0v4M12 15v3")]),
            Self::BathUnlock258 => (24., &[Part::Rect{x:5.,y:11.,w:14.,h:10.,r:2.},Path("M8 11V7a4 4 0 0 1 8 0M12 15v3")]),
            Self::ClosedDrawer => (24., &[Part::Rect { x:3.,y:5.,w:18.,h:14.,r:2. }, Path("M9 10h6")]),
            Self::OpenWardrobe => (24., &[Path("M2 3l7 3v15l-7-3ZM22 3l-7 3v15l7-3ZM3 3h18M9 18h6M6 12v2M18 12v2")]),
            Self::WkTransfer => (24., &[Path("M2 6l6-2 4 9-6 2-4-9Zm2-1 1-3m7 12 2 2m1 0h6l-1 5h-4l-1-5")]),
            Self::WkArtHeart => (24., &[Path("M4 12a8 8 0 1 1 16 0 8 8 0 1 1-16 0m16-2h1a2 2 0 0 1 0 4h-1M8 11c0-3 3-3 4-1 1-2 4-2 4 1 0 2-4 5-4 5-2-1.5-4-3-4-5Z")]),
            Self::WkArtRosetta => (24., &[Path("M4 12a8 8 0 1 1 16 0 8 8 0 1 1-16 0m16-2h1a2 2 0 0 1 0 4h-1M12 7v10M12 10c-2-2-4-2-4 0 0 1 2 1.5 4 1 2 .5 4 0 4-1 0-2-2-2-4 0M12 14c-2-2-4-2-4 0 0 1 2 1.5 4 1 2 .5 4 0 4-1 0-2-2-2-4 0")]),
            Self::WkArtTulip => (24., &[Path("M4 12a8 8 0 1 1 16 0 8 8 0 1 1-16 0m16-2h1a2 2 0 0 1 0 4h-1M8 9c1.5 1 3-.5 4-2 1 1.5 2.5 3 4 2 0 2.8-1.7 4-4 4c-2.3 0-4-1.2-4-4Zm1 5c1.5 1.7 4.5 1.7 6 0m-4 3h2")]),
            Self::WkLatte => (24., &[Path("M6 3h12l-1.7 17H7.7L6 3Zm.5 5h11m-10 6h9m-10 8h11")]),
            Self::WkEspresso => (24., &[Path("M4 8h12v5a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4V8Zm12 2h2a2 2 0 0 1 0 4h-2M2 20h20M8 5c2-1-1-2 0-3m5 3c2-1-1-2 0-3")]),
            Self::WkSipMug => (24., &[Path("M3 7h12v10a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V7Zm12 2h3a3 3 0 0 1 0 6h-3m3-9 2-2m-2 0h2v2")]),
            Self::WkPizzaServe => (24., &[Path("M2 17h20m-2 0-3 4H7l-3-4m4-3 4-10 6 10H8Zm3-3h.1m3 .7h.1")]),
            Self::WkPizzaBake => (24., &[Path("M3 4h18v16H3V4Zm0 5h18M6 6.5h.1m3 0h.1m5 8-3-2-3 5h7l-1-3Z")]),
            Self::WkOvenOpen => (24., &[Path("M3 3h18v14H3V3Zm0 5h18M5 11h14m2 6-3 4H2l1-4")]),
            Self::WkOvenClose => (24., &[Path("M3 3h18v18H3V3Zm0 5h18M6 11h12v7H6v-7Z")]),
            Self::WkOvenMode => (24., &[Path("M3 3h18v18H3V3Zm0 5h18m-9 4v6m-3-3h6")]),
            Self::WkRinse => (24., &[Path("M3 11h17m-16 0 2.5 7h10l3.5-7M7 8V5h7v3m0 0 2 1m-5 5v1m3-1v1")]),
            Self::WkKettle => (24., &[Path("M7 7h10v11H7V7Zm2 0V4h6v3M7 10H3l-1-2m15 1h2a3 3 0 0 1 0 6h-2M6 21h12")]),
            Self::WkLampOn => (24., &[Path("M9 14a5 5 0 1 1 6 0l-1 3h-4l-1-3Zm1 6h4M12 2V1M4 5 2 3m18 2 2-2M5 11H2m20 0h-3")]),
            Self::WkLampOff => (24., &[Path("M9 14a5 5 0 1 1 6 0l-1 3h-4l-1-3Zm1 6h4M3 21 21 3")]),
            Self::WkFanStop => (24., &[Path("M12 9c1-5 5-7 7-4 2 3-2 6-6 6m-2 2c-5 0-8-3-7-6 2-3 6-1 8 3m1 3c3 4 2 8-2 8-3 0-3-5 0-8m-1-2a2 2 0 1 0 4 0 2 2 0 0 0-4 0Zm-8 11L22 2")]),
            Self::WkHeat => (24., &[Path("M3 19h18M7 15c-2-3 3-4 0-8m5 8c-2-3 3-5 0-10m5 10c-2-3 3-4 0-8")]),
            Self::WkHeatOff => (24., &[Path("M3 19h18M7 15c-2-3 3-4 0-8m5 8c-2-3 3-5 0-10m5 10c-2-3 3-4 0-8M2 21 22 2")]),
            Self::WkEggs => (24., &[Path("M4 17c-1.4-2.6 1.5-8.8 4-9 2.5-.2 5 6 4 8.5-1 2.5-6.6 3.1-8 .5Zm9-.8c.5-3 2.4-7 4.6-7 2.1 0 4 4.7 3.9 6.7-.2 1.9-1.6 3-3.5 3")]),
            Self::WkFlip => (24., &[Path("M3 16h14l4-3m-17 3 2 4h9l2-4m-9-4c-2-5 4-9 8-4m-3 0h3V5")]),
            Self::WkPancakes => (24., &[Path("M4 12a8 3 0 1 1 16 0 8 3 0 1 1-16 0Zm0 0v3c0 4 16 4 16 0v-3M4 15v3c0 4 16 4 16 0v-3m-10-6h4V7h-4v2")]),
            Self::WkPlate => (24., &[Path("M2 14c0-4 20-4 20 0 0 4-20 4-20 0Zm3 3c3 4 11 4 14 0M8 13a4 1.2 0 1 0 8 0")]),
            Self::WkServe => (24., &[Path("M3 17h18M5 16c0-5 3-8 7-8 4 0 7 3 7 8M11 7h2M8 21h8m-5 0-5-3M5 17H2")]),
            Self::WkBowl => (24., &[Path("M3 12h18l-3 6H6l-3-6Zm3 8h12M8 9c-2-2 2-3 0-5m4 5c-2-2 2-3 0-5m4 5c-2-2 2-3 0-5")]),
            Self::WkIngredientIn => (24., &[Path("M3 13h18l-3 6H6l-3-6ZM12 3v7m-3-3 3 3 3-3")]),
            Self::WkPause => (24., &[Path("M8 5h3v14H8V5Zm5 0h3v14h-3V5Z")]),
            Self::WkSlice => (24., &[Path("M2 15h20v5H2v-5Zm3-3 10-8 2 2-7 7H5Zm12-6 2-2 3 3-2 2-3-3")]),
            Self::WkFruit => (24., &[Path("M12 9c2-3 7-3 8 1 1 4-3 10-5 10-1 0-2-1-3-1-1 0-2 1-3 1-2 0-6-6-5-10 1-4 6-4 8-1Zm0-1c0-3 2-5 5-5m-5 5c-1-3-3-4-5-4")]),
            Self::WkNextRecipe => (24., &[Path("M4 4h9l4 4v12H4V4Zm9 0v4h4M7 11h6m-6 4h4m3 1h8m-3-3 3 3-3 3")]),
            Self::WkEat => (24., &[Path("M6 3v5c0 2 1 3 3 3 2 0 3-1 3-3V3M9 3v18m9-18c-2 2-3 5-3 9h3m0-9v18")]),
            Self::WkDishTake => (24., &[Path("M2 8h14l-2 4H5L2 8Zm1 13h5l3-3h5l5-4-1-2-5 2h-3c-2 0-4 2-6 3H3")]),
            Self::WkDishSet => (24., &[Path("M4 15h16l-3 4H7l-3-4Zm8-12v8m-3-3 3 3 3-3M4 22h16")]),
            Self::WkOfferDrink => (24., &[Path("M13 4h7l-1 10h-5l-1-10Zm1 5h5M2 20h9l7-4m-16 0h4l3-3h3m-6 4h5")]),
            Self::WkClear => (24., &[Path("M5 8h14l-1 13H6L5 8ZM3 8h18m-12 0V4h6v4m-5 4v5m4-5v5")]),
            Self::WkToast => (24., &[Path("M5 9c-4-1-4-6 0-6h14c4 0 4 5 0 6v11H5V9Zm3 3v5m8-6v5")]),
            Self::WkBlender => (24., &[Path("M7 3h10l-2 11H9L7 3Zm10 2h2v6h-3M8 14h8l2 6H6l2-6Zm4 3h.1")]),
            Self::WkFrother => (24., &[Path("M6 9h12v9a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V9Zm12 2h2v5h-2m-9-9 2-3m3 3 2-3m-7 10c2 2 4 2 6 0")]),
            Self::WkFoam => (24., &[Path("M3 5h6l2 7H5L3 5Zm8 6 2 3m-1 2h8v3h-8v-3Zm8 0 2 1-2 1")]),
            Self::WkPackage => (24., &[Path("M3 6l9-3 9 3v12l-9 3-9-3V6Zm0 0 9 4 9-4m-9 4v11")]),
            Self::WkPackageSeal => (24., &[Path("M3 9l9-3 9 3v10l-9 3-9-3V9Zm0 0 9 4 9-4m-9 4v9m0-20v5m-2-2 2 2 2-2")]),
            Self::WkPackageOpen => (24., &[Path("M3 10l9 3 9-3v9l-9 3-9-3v-9Zm0 0-2-4 9-3 2 4m9 3 2-4-9-3-2 4m0 6v9")]),
            Self::WkDrinkSet => (24., &[Path("M7 9h10l-1 10H8L7 9Zm1 5h8m-4-12v4m-2-2 2 2 2-2M5 22h14")]),
            Self::WkDose => (24., &[Path("M2 7l7-3 3 6-4 2v2l-3 1-3-8Zm10 5 1 2m2 1h7l-1 6h-5l-1-6")]),
            Self::WkTopUp => (24., &[Path("M2 7l7-3 3 6-4 2v2l-3 1-3-8Zm10 5 1 2m1 2 1 1m1 1h6l-1 4h-4l-1-4m-1-11h7m-3.5-3.5v7")]),
            Self::WkIce => (24., &[Path("M4 7l8-4 8 4v10l-8 4-8-4V7Zm0 0 8 4 8-4m-8 4v10m-5-8v2m8-2 2-1")]),
            Self::WkCitrus => (24., &[Path("M3 13h18a9 9 0 0 1-18 0Zm2 0a7 7 0 0 0 14 0m-7 0v7m0-7 5 5m-5-5-5 5")]),
            Self::WkTumbler => (24., &[Path("M5 4h14l-2 16H7L5 4Zm1 6c2.5-1.5 4-1.5 6 0 2 1.5 3.5 1.5 6 0M8 22h8")]),
            Self::WkCan => (24., &[Path("M6 4h12l1 3v12l-1 1H6l-1-1V7l1-3Zm-1 4h14m-14 9h14m-8-7h2")]),
            Self::WkBottle => (24., &[Path("M9 3h6v5l2 3 1 8-1 2H7l-1-2 1-8 2-3V3Zm0 3h6m-8 8h10")]),
            Self::WkCanOpen => (24., &[Path("M6 8h12l1 3v9H5v-9l1-3Zm-1 4h14m-9-6 3-4 4 2-2 4")]),
            Self::WkBottleOpen => (24., &[Path("M9 7h6v2l2 3 1 8H6l1-8 2-3V7Zm-1-4 6-2 2 3-6 2-2-3m-1 12h10")]),
            Self::WkOpenSip => (24., &[Path("M2 11h10l-1 9H3l-1-9Zm2 0V8h6v3m3-5 2-2m2 0h5m-2-2 2 2-2 2")]),
            Self::WkInspectCan => (24., &[Path("M4 4h10l1 3v9H3V7l1-3Zm-1 4h12m4 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm2-1 2 3")]),
            Self::WkInspectBottle => (24., &[Path("M6 3h5v6l3 4v4H3v-4l3-4V3Zm13 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm2-1 2 3")]),
            Self::WkCrush => (24., &[Path("M7 7h10l-2 4 2 2-3 2 3 2H7l2-3-2-2 2-2-2-3ZM12 1v4m-2-2 2 2 2-2m-2 20v-4m-2 2 2-2 2 2")]),
            Self::WkRecycle => (24., &[Path("M9 7l2-4h3l3 5m-4 0 4 1 1-4m1 7 3 4-2 3h-6m2-2-2 2 2 2M10 19H4l-2-3 3-5m-2 1 2-1 1 3")]),
            Self::WkSandwich => (24., &[Path("M2 12a10 8 0 0 1 20 0H2Zm0 3 3-1 3 1 3-1 3 1 3-1 5 1m-20 2h20v3H2v-3Z")]),
            Self::WkIceCream => (24., &[Path("M5 10a4 4 0 0 1 4-3 4 4 0 0 1 7 0 4 4 0 0 1 3 3H5Zm2 2 5 9 5-9H7Zm2 3h6")]),
            Self::WkCookie => (24., &[Path("M19 8c-3 0-4-2-4-5A9 9 0 1 0 21 12c-2-1-3-2-2-4Zm-11 1h.1m4 1h.1m-5 5h.1m8 1h.1m-4 3h.1")]),
            Self::WkFan1 => (24., &[Path("M11 9c1-4 4-7 6-4 1 3-2 5-5 6m-2 1c-3 0-7-2-6-4 1-3 4-2 6 1m2 3c3 3 2 7 0 7-2 0-3-3-2-6m-1-2a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 0 0-3.6 0ZM16 21v-2")]),
            Self::WkFan2 => (24., &[Path("M11 9c1-4 4-7 6-4 1 3-2 5-5 6m-2 1c-3 0-7-2-6-4 1-3 4-2 6 1m2 3c3 3 2 7 0 7-2 0-3-3-2-6m-1-2a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 0 0-3.6 0ZM16 21v-2m2 2v-4")]),
            Self::WkFan3 => (24., &[Path("M11 9c1-4 4-7 6-4 1 3-2 5-5 6m-2 1c-3 0-7-2-6-4 1-3 4-2 6 1m2 3c3 3 2 7 0 7-2 0-3-3-2-6m-1-2a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 0 0-3.6 0ZM16 21v-2m2 2v-4m2 4v-6")]),
            Self::WkTomatoPlus => (24., &[Path("M3 14a6 5 0 1 1 12 0 6 5 0 1 1-12 0Zm5-5V6m0 3-3-2m3 2 3-2M16 14h7m-3.5-3.5v7")]),
            Self::WkTomatoMinus => (24., &[Path("M3 14a6 5 0 1 1 12 0 6 5 0 1 1-12 0Zm5-5V6m0 3-3-2m3 2 3-2M16 14h7")]),
            Self::WkCheesePlus => (24., &[Path("M2 17v-4l12-7v11H2Zm5-3h.1m3-2h.1M16 14h7m-3.5-3.5v7")]),
            Self::WkCheeseMinus => (24., &[Path("M2 17v-4l12-7v11H2Zm5-3h.1m3-2h.1M16 14h7")]),
            Self::WkBasilPlus => (24., &[Path("M3 18c-1-6 3-10 11-10-1 7-5 12-11 10Zm-1 3 10-10M16 14h7m-3.5-3.5v7")]),
            Self::WkBasilMinus => (24., &[Path("M3 18c-1-6 3-10 11-10-1 7-5 12-11 10Zm-1 3 10-10M16 14h7")]),
            Self::WkMushroomPlus => (24., &[Path("M2 13a6 6 0 0 1 12 0H2Zm4 0v5h4v-5M16 14h7m-3.5-3.5v7")]),
            Self::WkMushroomMinus => (24., &[Path("M2 13a6 6 0 0 1 12 0H2Zm4 0v5h4v-5M16 14h7")]),
            Self::WhHomePcChair => (24., &[Path("M8 3h6l2 2v8H8V3ZM5 13v3h13v-3M12 16v4m0 0H6v2m6-2h6v2")]),
            Self::WhHomeBeanbag => (24., &[Path("M2 16c0-2 2-3 4-4 3-2 2-7 6-8 4-1 6 4 6 7 0 2 4 3 4 7 0 3-4 3-10 3S2 20 2 16ZM6 15c2 1 4 1 8 1")]),
            Self::WhHomeToilet => (24., &[Path("M3 3h8v9H3ZM11 11h10c0 5-3 8-8 8h-1l-1 3H6l1-5m-2-10h3")]),
            Self::WhHomeBedSit => (24., &[Path("M3 12v9m0-5h18v5m-18-1h18m-5-10v6m0-6-4-2m4 8 4 2m-7-13a2 2 0 1 0 4 0a2 2 0 1 0-4 0")]),
            Self::WhHomeTubRim => (24., &[Path("M2 14h20m-19 0 2 5h14l2-5M7 20v2m10-2v2M10 8v6m0-6 5 3v5m-7-9a2 2 0 1 0 4 0a2 2 0 1 0-4 0")]),
            Self::WhHomeLowerGuest => (24., &[Path("M2 17l5-5 5 2 5-3m-15 9 7-5 4 2 6-4m2-9v6m-2-2 2 2 2-2M9 7a2 2 0 1 0 4 0a2 2 0 1 0-4 0")]),
            Self::WhHomeInviteSofa => (24., &[Path("M2 12v6h14v-6m-14 3h14M4 12V8h9v4m-8 6v2m8-2v2M17 4h5v5M22 4l-6 6")]),
            Self::WhHomeJoinBath => (24., &[Path("M2 13h20m-19 0 2 6h14l2-6M7 20v2m10-2v2M6 9a2 2 0 1 0 4 0a2 2 0 1 0-4 0m8 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0")]),
            Self::WhHomePhoneTake => (24., &[Path("M3 3h9v17H3ZM6 17h3m8 2V6m-3 3 3-3 3 3")]),
            Self::WhHomePhonePlace => (24., &[Path("M3 3h9v17H3ZM6 17h3m8-11v13m-3-3 3 3 3-3")]),
            Self::WhHomePhoneCharge => (24., &[Path("M3 2h10v18H3ZM6 17h3m10-13-3 5h4l-3 6m-1 5h6")]),
            Self::WhHomeOs => (24., &[Path("M2 4h20v13H2ZM7 21h10m-5-4v4m-7-14h6v6H5Zm8 0h4v2h-4Zm0 4h5")]),
            Self::WhHomeStream => (24., &[Path("M2 5h15v12H2ZM5 20h9m-4-3v3m7-12 5-2v10l-5-2")]),
            Self::WhHomeStreamStop => (24., &[Path("M2 5h15v12H2ZM5 20h9m-4-3v3m1-12h4v4h-4")]),
            Self::WhHomeMirrorDisplay => (24., &[Path("M2 4h13v10H2Zm7 8h13v8H9ZM5 17h2m13-7-3-3m0 0h3v3")]),
            Self::WhHomeBrowse => (24., &[Path("M2 4h20v15H2ZM2 8h20m-13 3 6 3-3 1-1 3Z")]),
            Self::WhHomeDeviceOff => (24., &[Path("M2 4h12v13H2ZM5 20h6m-3-3v3m9-10 5 5m0-5-5 5")]),
            Self::WhHomeTowerOn => (24., &[Path("M3 3h9v18H3ZM6 7h3m-3 11h3m7-6 2 2 4-5")]),
            Self::WhHomeTowerOff => (24., &[Path("M3 3h9v18H3ZM6 7h3m-3 11h3m8-7 5 5m0-5-5 5")]),
            Self::WhHomeLampOn => (24., &[Path("M8 4h8l3 9H5Zm4 9v7m-5 0h10M2 9h2m16 0h2")]),
            Self::WhHomeLampOff => (24., &[Path("M8 4h8l3 9H5Zm4 9v7m-5 0h10M3 21 21 3")]),
            Self::WhHomeShowerOn => (24., &[Path("M3 10V7a4 4 0 0 1 8 0v2m-3 0h6l3 4H5Zm0 7-2 3m6-3v3m4-3 2 3")]),
            Self::WhHomeShowerOff => (24., &[Path("M3 10V7a4 4 0 0 1 8 0v2m-3 0h6l3 4H5Zm1 10L21 4M17 4h4v4")]),
            Self::WhHomeEntry => (24., &[Path("M4 22h16m-15-1V3h13v18M8 20V6l6 2v12m1-7h1M2 11h6m-2-2 2 2-2 2")]),
            Self::WhHomeConsole => (24., &[Path("M3 8c1-3 4-4 9-4s8 1 9 4l1 7c0 3-2 4-4 2l-3-3H9l-3 3c-2 2-4 1-4-2ZM6 8v5m-2-2h4m8-2h1m2 3h1")]),
            Self::WhHomeWorkbench => (24., &[Path("M2 11h20v3H2Zm2 3v7m16-7v7M5 8l4-4m-2-1 4 3m3 2 4-4m-2-1 4 3")]),
            Self::WhHomeGamePlace => (24., &[Path("M2 6h12v10H2Zm2 2h4v4H4Zm4 4h4v2H8m10-7v12m-3-3 3 3 3-3")]),
            Self::WhHomeGameStore => (24., &[Path("M2 17h20m-19 2v2m18-2v2M5 8h9v6H5Zm11 2 3-4 3 4m-3-4v8")]),
            Self::WhHomeKitOut => (24., &[Path("M2 5h13v12H2Zm2 5h9m-6 3h3m8 3V6m-2 2 2-2 2 2")]),
            Self::WhHomeKitIn => (24., &[Path("M2 5h13v12H2Zm2 5h9m-6 3h3m8-7v10m-2-2 2 2 2-2")]),
            Self::WhHomeShoeOut => (24., &[Path("M3 5h13v7H3Zm0 7 3 7h15l-4-7H3Zm5 2v2h7m2-10h5m-2-2 2 2-2 2")]),
            Self::WhHomeShoeIn => (24., &[Path("M2 6h20v12H2Zm2 8h16M5 10h5m9 0h-5m2-2-2 2 2 2")]),
            Self::WhHomeValetOut => (24., &[Path("M3 3h10v18H3Zm3 5h4m-1 3 3 3h9m-3-3 3 3-3 3")]),
            Self::WhHomeValetIn => (24., &[Path("M3 3h10v18H3Zm3 5h4m2 6h9m-6-3-3 3 3 3")]),
            Self::WhHomeRail => (24., &[Path("M3 5h18m-9 0v3m0 0c2 0 2 2 0 3l-7 4 1 3h12l1-3-7-4")]),
            Self::WhHomeBasket => (24., &[Path("M3 9h18l-2 11H5Zm4 2 1 7m4-7v7m5-7-1 7M8 8l2-4m6 4-2-4")]),
            Self::WhHomeDinnerInvite => (24., &[Path("M2 14h20m-18 0v7m16-7v7M5 6h8m-4 0v4m6-2h6m-2-2 2 2-2 2")]),
            Self::WhHomeDinnerEnd => (24., &[Path("M2 14h20m-18 0v7m16-7v7m-11-15 6 6m0-6-6 6")]),
            Self::WhHomeServePlate => (24., &[Path("M2 13h20m-19 0 3 4h12l3-4M8 10h8m0-7 3 3-3 3m3-3H9")]),
            Self::WhHomeServeDrink => (24., &[Path("M4 8h8v8l-2 3H6l-2-3ZM12 10h2v4h-2m4-8h6m-3-3 3 3-3 3")]),
        }
    }

    /// The strokes of the icon in a unit square: each a run of points, closed or not.
    fn strokes(self) -> &'static [(Vec<[f32; 2]>, bool)] {
        // Only flatten an icon when it is first drawn, including icons from action packs.
        type Strokes = Vec<(Vec<[f32; 2]>, bool)>;
        static CACHE: [OnceLock<Strokes>; 256] = [const { OnceLock::new() }; 256];
        CACHE[self as usize].get_or_init(|| {
            let (side, parts) = self.drawing();
            let mut strokes = Vec::new();
            for part in parts {
                match *part {
                    Path(data) => strokes.extend(flatten(data)),
                    Circle(x, y, r) => strokes.push((
                        (0..32).map(|i| {
                            let a = i as f32 / 32. * std::f32::consts::TAU;
                            [x + r * a.cos(), y + r * a.sin()]
                        }).collect(),
                        true,
                    )),
                    Part::Rect { x, y, w, h, r } => {
                        let path = format!(
                            "M{} {}h{}a{r} {r} 0 0 1 {r} {r}v{}a{r} {r} 0 0 1 -{r} {r}h-{}a{r} {r} 0 0 1 -{r} -{r}v-{}a{r} {r} 0 0 1 {r} -{r}Z",
                            x + r, y, w - 2. * r, h - 2. * r, w - 2. * r, h - 2. * r
                        );
                        strokes.extend(flatten(&path));
                    }
                }
            }
            for (points, _) in &mut strokes {
                for p in points {
                    *p = [p[0] / side, p[1] / side];
                }
            }
            strokes
        })
    }

    /// Draw the icon inside `rect`, turned by `turn` quarter turns clockwise.
    pub fn paint(self, painter: &egui::Painter, rect: Rect, color: Color32, turn: u8) {
        let side = rect.width().min(rect.height());
        let width = (side / 12.2).clamp(1.3, 1.75);
        self.paint_stroked(painter, rect, Stroke::new(width, color), turn);
    }

    pub fn paint_stroked(self, painter: &egui::Painter, rect: Rect, stroke: Stroke, turn: u8) {
        let side = rect.width().min(rect.height());
        let origin = rect.center() - egui::vec2(side, side) * 0.5;
        let color = stroke.color;
        let cap_r = stroke.width * 0.5;
        for (points, closed) in self.strokes() {
            let points: Vec<Pos2> = points
                .iter()
                .map(|&[x, y]| {
                    let (x, y) = match turn % 4 {
                        1 => (1. - y, x),
                        2 => (1. - x, 1. - y),
                        3 => (y, 1. - x),
                        _ => (x, y),
                    };
                    origin + egui::vec2(x, y) * side
                })
                .collect();
            if *closed {
                painter.add(egui::Shape::closed_line(points, stroke));
            } else {
                if let Some(&first) = points.first() {
                    painter.circle_filled(first, cap_r, color);
                }
                if let Some(&last) = points.last() {
                    painter.circle_filled(last, cap_r, color);
                }
                painter.add(egui::Shape::line(points, stroke));
            }
        }
    }
}

/// The numbers after a path command.
fn numbers(text: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, out: &mut Vec<f32>| {
        if let Ok(value) = current.parse() {
            out.push(value);
        }
        current.clear();
    };
    for c in text.chars() {
        match c {
            '-' => {
                if !current.is_empty() && !current.ends_with('e') {
                    flush(&mut current, &mut out);
                }
                current.push(c);
            }
            '.' => {
                if current.contains('.') {
                    flush(&mut current, &mut out);
                }
                current.push(c);
            }
            '0'..='9' | 'e' => current.push(c),
            _ => flush(&mut current, &mut out),
        }
    }
    flush(&mut current, &mut out);
    out
}

/// Turn the subset of SVG path data these icons use into runs of points.
fn flatten(data: &str) -> Vec<(Vec<[f32; 2]>, bool)> {
    let mut runs: Vec<(Vec<[f32; 2]>, bool)> = Vec::new();
    let mut at = [0f32; 2];
    let mut start = at;
    let mut commands: Vec<(char, String)> = Vec::new();
    for c in data.chars() {
        if c.is_ascii_alphabetic() && c != 'e' {
            commands.push((c, String::new()));
        } else if let Some(last) = commands.last_mut() {
            last.1.push(c);
        }
    }
    let line = |runs: &mut Vec<(Vec<[f32; 2]>, bool)>, to: [f32; 2]| {
        if let Some(run) = runs.last_mut() {
            run.0.push(to);
        }
    };
    for (command, text) in commands {
        let values = numbers(&text);
        let relative = command.is_ascii_lowercase();
        let base = |at: [f32; 2]| if relative { at } else { [0., 0.] };
        match command.to_ascii_lowercase() {
            'm' => {
                for (i, pair) in values.chunks_exact(2).enumerate() {
                    let origin = base(at);
                    at = [origin[0] + pair[0], origin[1] + pair[1]];
                    if i == 0 {
                        start = at;
                        runs.push((vec![at], false));
                    } else {
                        line(&mut runs, at);
                    }
                }
            }
            'l' => {
                for pair in values.chunks_exact(2) {
                    let origin = base(at);
                    at = [origin[0] + pair[0], origin[1] + pair[1]];
                    line(&mut runs, at);
                }
            }
            'h' => {
                for &x in &values {
                    at[0] = if relative { at[0] + x } else { x };
                    line(&mut runs, at);
                }
            }
            'v' => {
                for &y in &values {
                    at[1] = if relative { at[1] + y } else { y };
                    line(&mut runs, at);
                }
            }
            'c' => {
                for six in values.chunks_exact(6) {
                    let origin = base(at);
                    let p: [[f32; 2]; 3] = std::array::from_fn(|i| [origin[0] + six[2 * i], origin[1] + six[2 * i + 1]]);
                    for step in 1..=14 {
                        let t = step as f32 / 14.;
                        let u = 1. - t;
                        let mix = |k: usize| {
                            u * u * u * at[k] + 3. * u * u * t * p[0][k] + 3. * u * t * t * p[1][k] + t * t * t * p[2][k]
                        };
                        line(&mut runs, [mix(0), mix(1)]);
                    }
                    at = p[2];
                }
            }
            'a' => {
                for seven in values.chunks_exact(7) {
                    let origin = base(at);
                    let to = [origin[0] + seven[5], origin[1] + seven[6]];
                    for point in arc(at, to, seven[0], seven[1], seven[3] != 0., seven[4] != 0.) {
                        line(&mut runs, point);
                    }
                    at = to;
                }
            }
            'z' => {
                if let Some(run) = runs.last_mut() {
                    run.1 = true;
                }
                at = start;
                // Anything drawn after closing starts a new run from the same place.
                runs.push((vec![at], false));
            }
            _ => {}
        }
    }
    for (pts, closed) in &mut runs {
        let mut clean: Vec<[f32; 2]> = Vec::with_capacity(pts.len());
        for &p in pts.iter() {
            let dup = clean.last().is_some_and(|q| {
                let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
                dx * dx + dy * dy < 1e-6
            });
            if !dup {
                clean.push(p);
            }
        }
        if *closed && clean.len() > 2 {
            let (a, b) = (clean[0], *clean.last().unwrap());
            let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
            if dx * dx + dy * dy < 1e-6 {
                clean.pop();
            }
        }
        *pts = clean;
    }
    runs.retain(|run| run.0.len() > 1);
    runs
}

/// Points along an elliptical arc without rotation, from the SVG end-point form.
fn arc(from: [f32; 2], to: [f32; 2], mut rx: f32, mut ry: f32, large: bool, sweep: bool) -> Vec<[f32; 2]> {
    let (hx, hy) = ((from[0] - to[0]) / 2., (from[1] - to[1]) / 2.);
    if rx.abs() < 1e-6 || ry.abs() < 1e-6 || (hx == 0. && hy == 0.) {
        return vec![to];
    }
    rx = rx.abs();
    ry = ry.abs();
    let scale = (hx * hx) / (rx * rx) + (hy * hy) / (ry * ry);
    if scale > 1. {
        rx *= scale.sqrt();
        ry *= scale.sqrt();
    }
    let numerator = (rx * rx * ry * ry - rx * rx * hy * hy - ry * ry * hx * hx).max(0.);
    let denominator = rx * rx * hy * hy + ry * ry * hx * hx;
    let mut factor = (numerator / denominator.max(1e-12)).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let (cx1, cy1) = (factor * rx * hy / ry, -factor * ry * hx / rx);
    let (cx, cy) = (cx1 + (from[0] + to[0]) / 2., cy1 + (from[1] + to[1]) / 2.);
    let angle = |x: f32, y: f32| y.atan2(x);
    let first = angle((hx - cx1) / rx, (hy - cy1) / ry);
    let mut delta = angle((-hx - cx1) / rx, (-hy - cy1) / ry) - first;
    if sweep && delta < 0. {
        delta += std::f32::consts::TAU;
    } else if !sweep && delta > 0. {
        delta -= std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / 0.2).ceil() as usize).max(2);
    (1..=steps)
        .map(|i| {
            let a = first + delta * i as f32 / steps as f32;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}
