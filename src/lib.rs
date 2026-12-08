#![recursion_limit = "128"]

use std::mem;
use std::sync::atomic::Ordering;

use core::arch::naked_asm;

mod util;
mod game;
mod input;
mod config;

use broadsword::dll;
use retour::static_detour;

// Camera struct captured from the render-camera update code.
// Layout (matches ghostinthecamera's IGCS AC6 camera):
//   +0x10: 4x4 view matrix (row-major, translation in row 3)
//   +0x40: camera position (also row 3 of the matrix)
//   +0x58: FoV
#[no_mangle]
static mut AC6_CAMERA_STRUCT: usize = 0;

#[no_mangle]
static mut AC6_FREECAM_ACTIVE: u8 = 0;

// Double buffer for the camera matrix. The camera thread writes the inactive
// buffer and then flips the index; the render hook reads the active buffer.
#[no_mangle]
static mut AC6_CAMERA_BUFFER_INDEX: u32 = 0;

#[no_mangle]
static mut AC6_CAMERA_MATRIX_A: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

#[no_mangle]
static mut AC6_CAMERA_MATRIX_B: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

fn normalize3(vector: &mut [f32; 3]) {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if length > 1.0e-6 {
        vector[0] /= length;
        vector[1] /= length;
        vector[2] /= length;
    }
}

fn normalize_matrix_rows(matrix: &mut [f32; 16]) {
    for row in 0..3 {
        let mut vector = [matrix[row * 4], matrix[row * 4 + 1], matrix[row * 4 + 2]];
        normalize3(&mut vector);
        matrix[row * 4] = vector[0];
        matrix[row * 4 + 1] = vector[1];
        matrix[row * 4 + 2] = vector[2];
    }
}

fn rotate_yaw(matrix: &mut [f32; 16], angle: f32) {
    let (sin, cos) = angle.sin_cos();
    for row in 0..3 {
        let index = row * 4;
        let x = matrix[index];
        let z = matrix[index + 2];
        matrix[index] = cos * x + sin * z;
        matrix[index + 2] = -sin * x + cos * z;
    }
    normalize_matrix_rows(matrix);
}

fn rotate_pitch(matrix: &mut [f32; 16], angle: f32) {
    let right = [matrix[0], matrix[1], matrix[2]];
    let (sin, cos) = angle.sin_cos();
    for row in [1usize, 2] {
        let index = row * 4;
        let vector = [matrix[index], matrix[index + 1], matrix[index + 2]];
        let cross = [
            right[1] * vector[2] - right[2] * vector[1],
            right[2] * vector[0] - right[0] * vector[2],
            right[0] * vector[1] - right[1] * vector[0],
        ];
        matrix[index] = vector[0] * cos + cross[0] * sin;
        matrix[index + 1] = vector[1] * cos + cross[1] * sin;
        matrix[index + 2] = vector[2] * cos + cross[2] * sin;
    }
    normalize_matrix_rows(matrix);
}

#[unsafe(naked)]
unsafe extern "C" fn camera_address_hook() {
    naked_asm!(
        // original: mov rax,[rsi+28h]
        "mov rax, [rsi + 0x28]",
        "mov [rip + AC6_CAMERA_STRUCT], rax",
        // original: lea rdx,[rbp-49h]
        "lea rdx, [rbp - 0x49]",
        // original: movaps xmm0,[rax+10h] / movaps [rbp-49h],xmm0
        "movaps xmm0, [rax + 0x10]",
        "movaps [rbp - 0x49], xmm0",
        // continue at 0x14151ECF6
        "push rax",
        "mov rax, 0x14151ECF6",
        "xchg [rsp], rax",
        "ret",
    );
}

#[unsafe(naked)]
unsafe extern "C" fn camera_write_hook() {
    naked_asm!(
        // rdi is the destination camera struct; rbx is the source game camera data.
        "cmp byte ptr [rip + AC6_FREECAM_ACTIVE], 0",
        "je 2f",
        "cmp rdi, [rip + AC6_CAMERA_STRUCT]",
        "jne 2f",
        // Select the active matrix buffer and write it instead of the game's matrix.
        "mov eax, [rip + AC6_CAMERA_BUFFER_INDEX]",
        "lea r10, [rip + AC6_CAMERA_MATRIX_A]",
        "lea r11, [rip + AC6_CAMERA_MATRIX_B]",
        "test eax, eax",
        "cmovne r10, r11",
        "movaps xmm0, [r10]",
        "movaps [rdi + 0x10], xmm0",
        "movaps xmm1, [r10 + 0x10]",
        "movaps [rdi + 0x20], xmm1",
        "movaps xmm0, [r10 + 0x20]",
        "movaps [rdi + 0x30], xmm0",
        "movaps xmm1, [r10 + 0x30]",
        "movaps [rdi + 0x40], xmm1",
        "jmp 3f",
        "2:",
        // Original game code.
        "movaps xmm0, [rbx + 0x10]",
        "movaps [rdi + 0x10], xmm0",
        "movaps xmm1, [rbx + 0x20]",
        "movaps [rdi + 0x20], xmm1",
        "movaps xmm0, [rbx + 0x30]",
        "movaps [rdi + 0x30], xmm0",
        "movaps xmm1, [rbx + 0x40]",
        "movaps [rdi + 0x40], xmm1",
        "3:",
        "mov rbx, [rsp + 0x30]",
        // continue at 0x1406BFF1B
        "push rax",
        "mov rax, 0x1406BFF1B",
        "xchg [rsp], rax",
        "ret",
    );
}

#[dll::entrypoint]
unsafe fn entry(_: usize) -> bool {
    broadsword::logging::init("logs/ac6_freecam.log");
    initialize_hooks();

    let config = config::get_config();
    input::set_keybinds(config.keybinds);

    // Free-camera input: IJKL move, U/O down/up, arrow keys rotate.
    std::thread::spawn(|| {
        loop {
            unsafe {
                let active = std::ptr::read_volatile(std::ptr::addr_of!(AC6_FREECAM_ACTIVE));
                if active != 0 {
                    let read_index =
                        std::ptr::read_volatile(std::ptr::addr_of!(AC6_CAMERA_BUFFER_INDEX));
                    let read_ptr = if read_index == 0 {
                        std::ptr::addr_of!(AC6_CAMERA_MATRIX_A)
                    } else {
                        std::ptr::addr_of!(AC6_CAMERA_MATRIX_B)
                    };
                    let mut matrix = std::ptr::read_volatile(read_ptr);

                    let speed_multiplier =
                        f32::from_bits(game::CAMERA_SPEED_MULTIPLIER.load(Ordering::Relaxed));
                    let speed = 0.15f32 * speed_multiplier;
                    let rotation_speed = 0.01f32 * speed_multiplier;

                    let mut delta = [0.0f32; 3];
                    if input::is_key_down(0x49) {
                        // I: forward
                        delta[0] += matrix[8] * speed;
                        delta[1] += matrix[9] * speed;
                        delta[2] += matrix[10] * speed;
                    }
                    if input::is_key_down(0x4B) {
                        // K: backward
                        delta[0] -= matrix[8] * speed;
                        delta[1] -= matrix[9] * speed;
                        delta[2] -= matrix[10] * speed;
                    }
                    if input::is_key_down(0x4C) {
                        // L: right
                        delta[0] += matrix[0] * speed;
                        delta[1] += matrix[1] * speed;
                        delta[2] += matrix[2] * speed;
                    }
                    if input::is_key_down(0x4A) {
                        // J: left
                        delta[0] -= matrix[0] * speed;
                        delta[1] -= matrix[1] * speed;
                        delta[2] -= matrix[2] * speed;
                    }
                    if input::is_key_down(0x4F) {
                        // O: up
                        delta[0] += matrix[4] * speed;
                        delta[1] += matrix[5] * speed;
                        delta[2] += matrix[6] * speed;
                    }
                    if input::is_key_down(0x55) {
                        // U: down
                        delta[0] -= matrix[4] * speed;
                        delta[1] -= matrix[5] * speed;
                        delta[2] -= matrix[6] * speed;
                    }

                    let mut changed = delta[0] != 0.0 || delta[1] != 0.0 || delta[2] != 0.0;
                    if changed {
                        matrix[12] += delta[0];
                        matrix[13] += delta[1];
                        matrix[14] += delta[2];
                    }

                    let mut yaw = 0.0;
                    if input::is_key_down(0x27) {
                        yaw += rotation_speed;
                    }
                    if input::is_key_down(0x25) {
                        yaw -= rotation_speed;
                    }
                    if yaw != 0.0 {
                        rotate_yaw(&mut matrix, yaw);
                        changed = true;
                    }

                    let mut pitch = 0.0;
                    if input::is_key_down(0x26) {
                        pitch -= rotation_speed;
                    }
                    if input::is_key_down(0x28) {
                        pitch += rotation_speed;
                    }
                    if pitch != 0.0 {
                        rotate_pitch(&mut matrix, pitch);
                        changed = true;
                    }

                    if changed {
                        let write_index = read_index ^ 1;
                        let write_ptr = if write_index == 0 {
                            std::ptr::addr_of_mut!(AC6_CAMERA_MATRIX_A)
                        } else {
                            std::ptr::addr_of_mut!(AC6_CAMERA_MATRIX_B)
                        };
                        std::ptr::write_volatile(write_ptr, matrix);
                        std::ptr::write_volatile(
                            std::ptr::addr_of_mut!(AC6_CAMERA_BUFFER_INDEX),
                            write_index,
                        );
                    }
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    // Keyboard hotkeys.
    std::thread::spawn(|| {
        loop {
            for command in input::get_pending_commands() {
                match command {
                    config::KeybindCommand::ToggleHUD => toggle_hud(),
                    config::KeybindCommand::ToggleTimeControl => toggle_timecontrol(),
                    config::KeybindCommand::ToggleFreecam => toggle_freecam(),
                    config::KeybindCommand::SetTimeMultiplier { multiplier } => {
                        game::GLOBAL_TIME_MULTIPLIER
                            .store(multiplier.to_bits(), Ordering::Relaxed);
                    }
                    config::KeybindCommand::SetCameraSpeedMultiplier { multiplier } => {
                        game::CAMERA_SPEED_MULTIPLIER
                            .store(multiplier.to_bits(), Ordering::Relaxed);
                    }
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    true
}

static_detour! {
    // Updates the delta time used by the game's simulation.
    static FLIPPER_UPDATE_HOOK: fn(*mut game::CSFlipperImp);

    // Flushes scaleform framebuffers; no-op while the HUD is disabled.
    static SCALEFORM_UPDATE_B_HOOK: fn();

    // Getter for the game's debug-camera flag.
    static FREECAM_DEBUG_FLAG_HOOK: fn() -> bool;
}

unsafe fn check_bytes(name: &str, addr: usize, expected: &[u8]) -> bool {
    let actual = std::slice::from_raw_parts(addr as *const u8, expected.len());
    if actual != expected {
        log::error!(
            "{} at {:#X} does not look like 1.09: expected {:02X?}, found {:02X?}",
            name,
            addr,
            expected,
            actual
        );
        false
    } else {
        true
    }
}

macro_rules! init_hook {
    ($hook:ident, $addr:expr, $expected:expr, $detour:expr) => {
        if check_bytes(stringify!($hook), $addr, $expected) {
            match $hook.initialize(mem::transmute($addr), $detour) {
                Ok(_) => log::info!("{} initialized at {:#X}", stringify!($hook), $addr),
                Err(err) => log::error!(
                    "{} failed to initialize at {:#X}: {:?}",
                    stringify!($hook),
                    $addr,
                    err
                ),
            }
        }
    };
}

unsafe fn install_raw_hook(name: &str, target: usize, detour: *const ()) {
    match retour::RawDetour::new(target as *const (), detour) {
        Ok(hook) => match hook.enable() {
            Ok(()) => {
                log::info!("{} enabled at {:#X}", name, target);
                std::mem::forget(hook);
            }
            Err(err) => log::error!("{} failed to enable: {:?}", name, err),
        },
        Err(err) => log::error!("{} failed to install: {:?}", name, err),
    }
}

unsafe fn initialize_hooks() {
    log::info!("AC6 freecam: initializing 1.09.0.0 hooks");

    init_hook!(
        FLIPPER_UPDATE_HOOK,
        game::POINTER_FLIPPER_UPDATE,
        &[0x48, 0x8B, 0xC4, 0x55, 0x53, 0x48, 0x89, 0x74, 0x24, 0xF8],
        |flipper: *mut game::CSFlipperImp| {
            FLIPPER_UPDATE_HOOK.call(flipper);
            let multiplier =
                f32::from_bits(game::GLOBAL_TIME_MULTIPLIER.load(Ordering::Relaxed));
            (*flipper).delta_time *= multiplier;
        }
    );

    init_hook!(
        SCALEFORM_UPDATE_B_HOOK,
        game::POINTER_SCALEFORM_UPDATE_B,
        &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x57, 0x48, 0x83, 0xEC, 0x30],
        || {}
    );

    init_hook!(
        FREECAM_DEBUG_FLAG_HOOK,
        game::POINTER_FREECAM_DEBUG_FLAG,
        &[0x45, 0x33, 0xC0, 0x48, 0x8D, 0x15],
        || true
    );

    if check_bytes(
        "camera address intercept",
        game::POINTER_CAMERA_ADDRESS_INTERCEPT,
        &[
            0x48, 0x8B, 0x46, 0x28, 0x48, 0x8D, 0x55, 0xB7, 0x0F, 0x28, 0x40, 0x10,
            0x0F, 0x29, 0x45, 0xB7,
        ],
    ) {
        install_raw_hook(
            "camera address intercept",
            game::POINTER_CAMERA_ADDRESS_INTERCEPT,
            camera_address_hook as *const (),
        );
    }

    if check_bytes(
        "camera write intercept",
        game::POINTER_CAMERA_WRITE_INTERCEPT,
        &[
            0x0F, 0x28, 0x43, 0x10, 0x0F, 0x29, 0x47, 0x10, 0x0F, 0x28, 0x4B, 0x20,
            0x0F, 0x29, 0x4F, 0x20, 0x0F, 0x28, 0x43, 0x30, 0x0F, 0x29, 0x47, 0x30,
            0x0F, 0x28, 0x4B, 0x40, 0x48, 0x8B, 0x5C, 0x24, 0x30, 0x0F, 0x29, 0x4F,
            0x40,
        ],
    ) {
        install_raw_hook(
            "camera write intercept",
            game::POINTER_CAMERA_WRITE_INTERCEPT,
            camera_write_hook as *const (),
        );
    }
}

unsafe fn init_camera_override() -> bool {
    let camera_struct = std::ptr::read_volatile(std::ptr::addr_of!(AC6_CAMERA_STRUCT));
    if camera_struct == 0 {
        log::warn!("camera struct not captured yet; freecam matrix override disabled");
        return false;
    }

    let source = (camera_struct + 0x10) as *const f32;
    let mut matrix = [0.0f32; 16];
    for (index, value) in matrix.iter_mut().enumerate() {
        *value = *source.add(index);
    }

    std::ptr::write_volatile(std::ptr::addr_of_mut!(AC6_CAMERA_MATRIX_A), matrix);
    std::ptr::write_volatile(std::ptr::addr_of_mut!(AC6_CAMERA_MATRIX_B), matrix);
    std::ptr::write_volatile(std::ptr::addr_of_mut!(AC6_CAMERA_BUFFER_INDEX), 0u32);
    std::ptr::write_volatile(std::ptr::addr_of_mut!(AC6_FREECAM_ACTIVE), 1u8);

    log::info!(
        "camera override enabled: struct={:#X} pos=({:.3},{:.3},{:.3})",
        camera_struct,
        matrix[12],
        matrix[13],
        matrix[14]
    );
    true
}

unsafe fn toggle_hud() {
    if !SCALEFORM_UPDATE_B_HOOK.is_enabled() {
        log::debug!("toggle_hud(): disabling scaleform rendering");
        match SCALEFORM_UPDATE_B_HOOK.enable() {
            Ok(()) => log::info!("toggle_hud(): HUD disabled"),
            Err(err) => log::error!("toggle_hud(): failed to disable HUD: {:?}", err),
        }
    } else {
        log::debug!("toggle_hud(): enabling scaleform rendering");
        match SCALEFORM_UPDATE_B_HOOK.disable() {
            Ok(()) => log::info!("toggle_hud(): HUD enabled"),
            Err(err) => log::error!("toggle_hud(): failed to enable HUD: {:?}", err),
        }
    }
}

unsafe fn toggle_freecam() {
    if !FREECAM_DEBUG_FLAG_HOOK.is_enabled() {
        init_camera_override();

        if set_freecam_enable(0x1) {
            log::debug!("toggle_freecam(): enabling freecam");
            match FREECAM_DEBUG_FLAG_HOOK.enable() {
                Ok(()) => log::info!("toggle_freecam(): freecam enabled"),
                Err(err) => log::error!("toggle_freecam(): failed to enable hook: {:?}", err),
            }
        } else {
            log::error!("toggle_freecam(): could not set the freecam enable flag");
        }
    } else {
        std::ptr::write_volatile(std::ptr::addr_of_mut!(AC6_FREECAM_ACTIVE), 0u8);
        if set_freecam_enable(0x0) {
            log::debug!("toggle_freecam(): disabling freecam");
            match FREECAM_DEBUG_FLAG_HOOK.disable() {
                Ok(()) => log::info!("toggle_freecam(): freecam disabled"),
                Err(err) => log::error!("toggle_freecam(): failed to disable hook: {:?}", err),
            }
        } else {
            log::error!("toggle_freecam(): could not clear the freecam enable flag");
        }
    }
}

unsafe fn set_freecam_enable(enabled: u8) -> bool {
    let a = *(game::POINTER_SOME_RANDOM_BASE as *const usize);
    if a == 0 {
        return false;
    }

    let b = *((a + 0x20) as *const usize);
    if b == 0 {
        return false;
    }

    let flag = (b + 0x134) as *mut u8;
    *flag = enabled;
    true
}

unsafe fn toggle_timecontrol() {
    if !FLIPPER_UPDATE_HOOK.is_enabled() {
        log::debug!("toggle_timecontrol(): enabling time control");
        match FLIPPER_UPDATE_HOOK.enable() {
            Ok(()) => log::info!("toggle_timecontrol(): time control enabled"),
            Err(err) => log::error!("toggle_timecontrol(): failed to enable: {:?}", err),
        }
    } else {
        log::debug!("toggle_timecontrol(): disabling time control");
        match FLIPPER_UPDATE_HOOK.disable() {
            Ok(()) => log::info!("toggle_timecontrol(): time control disabled"),
            Err(err) => log::error!("toggle_timecontrol(): failed to disable: {:?}", err),
        }
    }
}
