use std::cell::LazyCell;

use retour::static_detour;
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
};

use crate::{
    init_enable_hook,
    memory::{Address, DX_VERSION, rl::lockless_fifo::LocklessFifo},
    tas_player::TasPlayer,
    transparent_call,
    windows_types::{VirtualKeyCode, WindowMessage},
};

use super::AddressLocation;

const MODULE_NAME: LazyCell<String> = LazyCell::new(|| DX_VERSION.module_name("app"));
pub const G_WINDOW_PTR: LazyCell<AddressLocation<WindowX86>> =
    LazyCell::new(|| AddressLocation::new(MODULE_NAME.clone(), Address::Chain(vec![0x1fc50, 0x0])));

pub fn init() {
    let window_proc_addr = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Pattern("40 55 53 56 57 41 56 41 57 48 8d 6c 24 d1 48 81 ec f8 00 00 00 48 8b 05 a4 ae 01 00 48 33 c4 48 89 45 17 49 8b f9 49 8b d8 44 8b f2 4c 8b f9 81 fa 12 01 00 00 0f 87 73 04 00 00 0f 84 0b 04 00 00 83 fa 0f 0f 87 72 01 00 00 0f 84 4b 01 00 00 8b c2 83 e8 01 0f 84 2f 01 00 00 83 e8 04 74 37 83 e8 02 74 15".into()),
    );

    let keydown_addr = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Pattern("48 89 5c 24 18 55 56 57 41 56 41 57 48 8b ec 48 83 ec 60 45 33 ff 4d 8b f1 49 8b f8 0f b6 f2 48 8b d9 84 d2".into()),
    );

    let keyup_addr = AddressLocation::new (
        MODULE_NAME.clone(),
        Address::Pattern("48 89 5c 24 08 48 89 7c 24 10 55 48 8b ec 48 83 ec 50 48 8b 1d ?? ?? 01 00 48 8b fa 0f b6 c2 b9 a0 00 00 00 c7 45 e0 07 00 00 00 89 7d e4 c7 45 ec 00 00 00 00 c6 44 18 3c 00".into())
    );

    let mouse_click_addr = AddressLocation::new (
        MODULE_NAME.clone(),
        Address::Pattern("48 89 5c 24 08 48 89 74 24 10 57 48 83 ec 30 48 8b f1 8b fa 41 0f b6 c1 41 0f b6 d8 4d 8b d1 41 83 e2 01 45 8b da 41 83 cb 02 24 10 41 0f b6 c1 45 0f 44 da 41 8b cb 83 c9 04 24 02 41 0f b6 c1 41 0f 44 cb".into())
    );

    init_enable_hook!(
        window_proc,        @ window_proc_addr -> custom_window_proc;
        handle_keydown,     @ keydown_addr     -> transparent_call!(handle_keydown, a, b, c, d);
        handle_keyup,       @ keyup_addr       -> transparent_call!(handle_keyup, a, b);
        handle_mouse_click, @ mouse_click_addr -> custom_handle_mouse_click;
    );
}

static_detour! {
    pub static window_proc: unsafe extern "system" fn(HWND, WindowMessage, WPARAM, LPARAM) -> LRESULT;

    pub static handle_keydown: unsafe extern "system" fn(*const WindowX86, bool, WPARAM, LPARAM);
    // params: some unknown unused ptr, virtual keycode
    pub static handle_keyup: unsafe extern "system" fn(*const WindowX86, u64);
    // i think: only used for menus
    pub static handle_mouse_move: unsafe extern "system" fn(usize, WPARAM, LPARAM);
    // params: this, button clicked, is_down, wparam, lparam
    pub static handle_mouse_click: unsafe extern "system" fn(usize, MouseButtonKind, bool, WPARAM, LPARAM);
}
fn custom_window_proc(
    handle: HWND,
    umsg: WindowMessage,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if umsg == WindowMessage::WM_KEYDOWN {
        if let Some(keycode) = VirtualKeyCode::from_repr(wparam.0 as u16) {
            let mut handled = true;
            match keycode {
                VirtualKeyCode::F1 => TasPlayer::get().start(),
                VirtualKeyCode::F2 => TasPlayer::get().toggle_pause(),
                VirtualKeyCode::F3 => TasPlayer::get().stop(),
                _ => handled = false,
            }

            if handled {
                return windows::Win32::Foundation::LRESULT(0);
            }
        }
    }

    if !TasPlayer::get().should_block_user_inputs() && umsg != WindowMessage::WM_DESTROY {
        unsafe { window_proc.call(handle, umsg, wparam, lparam) }
    } else {
        windows::Win32::Foundation::LRESULT(0)
    }
}

fn custom_handle_mouse_click(
    this: usize,
    button: MouseButtonKind,
    down: bool,
    wparam: WPARAM,
    lparam: LPARAM,
) {
    unsafe { handle_mouse_click.call(this, button, down, wparam, lparam) }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub enum MouseButtonKind {
    LMB,
    MMB,
    RMB,
}

impl MouseButtonKind {
    pub fn to_wparam(&self) -> WPARAM {
        windows::Win32::Foundation::WPARAM(match self {
            MouseButtonKind::LMB => 0x01,
            MouseButtonKind::MMB => 0x10,
            MouseButtonKind::RMB => 0x02,
        })
    }
}

#[repr(C)]
pub struct WindowX86 {
    vftable: *const usize,
    gamepad: *const usize,
    pub mouseinfo: *const usize,
    _pad1: [u8; 0x1d0],
    pub event_queue: *const LocklessFifo,
}

pub mod event {
    use windows::Win32::UI::Input::RAWINPUT;

    use crate::memory::app::MouseButtonKind;

    #[repr(C)]
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub enum Event {
        Close,
        Focus,
        Minimize,
        Maximize,
        Char,
        SpecialKey,
        Key,
        RawKey,
        MouseButton,
        MouseMotion,
        MouseScroll,
        GamepadButton,
        GamepadTrigger,
        GamepadThumb,
        ButtonControl,
        Selection,
        CheckBoxControl,
        Expansion,
        Input,
        WindowResize,
        AltEnter,
        DeviceChanged,
        OnUserRenderSettingsChanged,
    }

    #[repr(C, packed)]
    pub struct InputEvent {
        kind: Event,
        pub raw_input: RAWINPUT,
    }

    impl InputEvent {
        pub fn new(raw_input: RAWINPUT) -> Self {
            Self {
                kind: Event::Input,
                raw_input,
            }
        }
    }

    #[repr(C)]
    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Debug)]
    pub struct MouseButtonEvent {
        kind: Event,
        x: f32,
        y: f32,
        button: MouseButtonKind,
        flags: u32,
    }
}
