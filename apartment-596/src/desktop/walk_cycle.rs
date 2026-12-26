//! Quaternius, Universal Animation Library 1, CC0. Walk_Loop and Walk_Formal_Loop
//! from UAL1.glb, 40 frames at 30 Hz, sampled every second frame from left heel
//! strike. FK in +Y up, +Z forward. Distances in mm, angles in milliradians.
//! Apartment navigation supplies the entire root displacement (1.30 m per cycle).

pub(super) struct Frame {
    pub sway: f32, pub dip: f32,
    pub hip_yaw: f32, pub hip_roll: f32,
    pub lean: f32, pub twist: f32, pub roll: f32,
    pub upper: f32, pub spread: f32, pub forearm: f32,
    pub reach: f32, pub clearance: f32, pub pitch: f32,
}

// Cyclic Catmull-Rom keeps velocity continuous at heel strikes and across the seam.
fn curve<const N: usize>(keys: &[[i16; N]; 20], phase: f32) -> [f32; N] {
    let frame = phase * 20.;
    let i = frame as usize;
    let u = frame.fract();
    std::array::from_fn(|k| {
        let [a,b,c,d] = [19,0,1,2].map(|j| keys[(i+j)%20][k] as f32 * 0.001);
        b + 0.5*u*(c-a + u*(2.*a-5.*b+4.*c-d + u*(3.*(b-c)+d-a)))
    })
}

pub(super) fn sample(phase: f32, formal: f32) -> Frame {
    let a = curve(&WALK, phase);
    let b = curve(&FORMAL, phase);
    let [sway,dip,hip_yaw,hip_roll,lean,twist,roll,upper,spread,forearm] =
        std::array::from_fn(|i| a[i]+formal*(b[i]-a[i]));
    let [reach,clearance,pitch] = curve(&FOOT, phase);
    Frame { sway,dip,hip_yaw,hip_roll,lean,twist,roll,upper,spread,forearm,reach,clearance,pitch }
}

// Both clips share the ankle path. Clearance uses the lower of heel and toe,
// so the target boot's own sole length can drive the roll over the toes.
const FOOT: [[i16; 3]; 20] = [
    [ 303,    0, -457],
    [ 237,    0, -296],
    [ 172,    0,  -47],
    [ 107,    0,    0],
    [  42,    0,    0],
    [ -21,    0,   33],
    [ -78,    1,  115],
    [-131,    1,  221],
    [-183,    2,  327],
    [-237,    2,  409],
    [-298,    2,  442],
    [-311,    1,  501],
    [-337,   23,  721],
    [-322,   83, 1108],
    [-235,  146, 1373],
    [-109,  172, 1462],
    [  23,  138, 1178],
    [ 141,  102,  570],
    [ 227,   96,    2],
    [ 280,   30, -342],
];

// Pelvis translation and rotation, chest relative to pelvis, arm and forearm
// pitch in the sagittal plane. Paired limbs are mirrored half a cycle apart.
const WALK: [[i16; 10]; 20] = [
    [ -22,   47,   33,  -43,  -27,   71,  -34,  393, -130, -174],
    [ -13,   53,   34,  -41,  -13,   86,  -36,  411, -134, -149],
    [  -2,   47,   32,  -34,    6,   86,  -34,  418, -120, -142],
    [   8,   34,   26,  -24,   24,   74,  -28,  401,  -88, -167],
    [  18,   19,   18,  -13,   32,   58,  -19,  359,  -48, -225],
    [  27,    5,    8,    0,   26,   39,   -8,  290,   -7, -311],
    [  33,    0,   -3,   13,   11,   18,    3,  202,   30, -414],
    [  35,    5,  -13,   24,   -7,   -4,   13,  103,   62, -524],
    [  34,   18,  -22,   34,  -22,  -26,   22,    3,   86, -629],
    [  30,   34,  -29,   41,  -30,  -49,   29,  -86,  103, -720],
    [  22,   47,  -33,   43,  -27,  -71,   34, -150,  114, -787],
    [  13,   53,  -34,   41,  -13,  -86,   36, -167,  116, -808],
    [   2,   47,  -32,   34,    6,  -86,   34, -112,  107, -762],
    [  -8,   34,  -26,   24,   24,  -74,   28,    6,   85, -652],
    [ -18,   19,  -18,   13,   32,  -58,   19,  134,   57, -527],
    [ -27,    5,   -8,    0,   26,  -39,    8,  231,   24, -423],
    [ -33,    0,    3,  -13,   11,  -18,   -3,  294,  -13, -343],
    [ -35,    5,   13,  -24,   -7,    4,  -13,  332,  -51, -284],
    [ -34,   18,   22,  -34,  -22,   26,  -22,  356,  -85, -240],
    [ -30,   34,   29,  -41,  -30,   49,  -29,  375, -112, -204],
];

const FORMAL: [[i16; 10]; 20] = [
    [ -16,   34,   35,  -43,  -29,   40,   25,  224,   -3, -214],
    [ -11,   31,   33,  -41,  -13,   46,   22,  241,   -5, -169],
    [  -5,   22,   28,  -34,    8,   46,   17,  258,   -5, -122],
    [   1,   12,   20,  -24,   27,   41,   11,  270,   -4,  -84],
    [   8,    4,   10,  -13,   35,   32,    4,  270,   -2,  -63],
    [  13,    0,    0,    0,   28,   22,   -3,  253,   -2,  -68],
    [  17,    4,  -10,   13,   11,   10,  -10,  227,   -2,  -95],
    [  20,   12,  -20,   24,   -9,   -2,  -16,  197,   -3, -135],
    [  20,   22,  -28,   34,  -26,  -15,  -22,  172,   -5, -181],
    [  19,   31,  -33,   41,  -33,  -28,  -25,  159,   -5, -221],
    [  16,   34,  -35,   43,  -29,  -40,  -25,  159,   -4, -250],
    [  11,   31,  -33,   41,  -13,  -46,  -22,  173,    0, -267],
    [   5,   22,  -28,   34,    8,  -46,  -17,  197,    4, -273],
    [  -1,   12,  -20,   24,   27,  -41,  -11,  222,    8, -275],
    [  -8,    4,  -10,   13,   35,  -32,   -4,  237,    9, -278],
    [ -13,    0,    0,    0,   28,  -22,    3,  239,    8, -287],
    [ -17,    4,   10,  -13,   11,  -10,   10,  232,    6, -293],
    [ -20,   12,   20,  -24,   -9,    2,   16,  221,    4, -292],
    [ -20,   22,   28,  -34,  -26,   15,   22,  214,    1, -283],
    [ -19,   31,   33,  -41,  -33,   28,   25,  214,   -1, -260],
];
