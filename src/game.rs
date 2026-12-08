// Armored Core VI 1.09.0.0 (PC / Steam) offsets.
//
// Ported from vswarte/ac6-freecam v0.0.3 (1.06.1). The game ships with ASLR
// disabled, so these are absolute virtual addresses with the preferred image
// base 0x140000000.
//
// Camera movement uses the same render-camera interception method as
// ghostinthecamera's IGCS AC6 camera:
//   camera address intercept: 0x14151ECE6 (RAX = [RSI+0x28])
//   camera write intercept:   0x1406BFEF6 (RDI = camera struct)
// The camera struct layout is:
//   +0x10: 4x4 view matrix (row-major, translation in row 3)
//   +0x40: camera position (row 3 of the matrix)
//   +0x58: FoV

pub const POINTER_FLIPPER_UPDATE: usize = 0x1403BCAE0;

pub const POINTER_SCALEFORM_UPDATE_B: usize = 0x1415F7640;

pub const POINTER_FREECAM_DEBUG_FLAG: usize = 0x1460589E5;

pub const POINTER_SOME_RANDOM_BASE: usize = 0x144E139A8;

pub const POINTER_CAMERA_ADDRESS_INTERCEPT: usize = 0x14151ECE6;
pub const POINTER_CAMERA_WRITE_INTERCEPT: usize = 0x1406BFEF6;

use std::sync::atomic::AtomicU32;

pub static GLOBAL_TIME_MULTIPLIER: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
pub static CAMERA_SPEED_MULTIPLIER: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

#[repr(C)]
pub struct CSFlipperImp {
    pub unk: [u8; 0x268],
    pub delta_time: f32,
}
