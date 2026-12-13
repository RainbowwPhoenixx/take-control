use std::cell::LazyCell;

use crate::{
    init_enable_hook,
    memory::{Address, AddressLocation, DX_VERSION, app::event::Event},
    transparent_call,
};

const MODULE_NAME: LazyCell<String> = LazyCell::new(|| DX_VERSION.module_name("rl"));

pub fn init() {
    let lockless_fifo_push_addr = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Export("?push@LocklessFifo@r@@QEAA_NPEBD_K_N@Z".into()),
    );
    let lockless_fifo_peek_addr = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Export("?peek@LocklessFifo@r@@QEAAPEBDAEA_K@Z".into()),
    );

    init_enable_hook!(
        lockless_fifo::push, @ lockless_fifo_push_addr -> transparent_call!(lockless_fifo::push, this, obj, size, unk);
        lockless_fifo::peek, @ lockless_fifo_peek_addr -> custom_peek;
    );
}

fn custom_peek(this: *const lockless_fifo::LocklessFifo, out: *const Event) -> *const Event {
    let res = unsafe { lockless_fifo::peek.call(this, out) };
    res
}

pub mod game_update_object_state {
    use crate::memory::net::network_address::NetworkRole;

    use super::GlobalID;

    #[repr(C)]
    pub struct GameUpdateObjectState {
        vtable: usize,
        pub network_role: NetworkRole,
        _pad1: u32,
        pub network_update_state: u32,
        _pad2: u32,
        global_id: GlobalID,
    }
}

pub mod game_update_object {
    use super::game_update_object_state::GameUpdateObjectState;

    #[repr(C)]
    pub struct GameUpdateObject {
        vtable: usize,
        pub state: *mut GameUpdateObjectState,
        pub active_for_state: u32,
        pub ready_for_update: bool,
    }
}

pub mod component_base {
    use super::game_update_object::GameUpdateObject;

    pub struct ComponentBase {
        base: GameUpdateObject,
    }
}

pub mod component_state_base {
    use super::{component_base::ComponentBase, game_update_object_state::GameUpdateObjectState};

    #[repr(C)]
    pub struct ComponentStateBase {
        base: GameUpdateObjectState,
        component_base: *mut ComponentBase,
        game_object_state: usize,
    }
}

type GlobalID = u64;

pub mod lockless_fifo {
    use retour::static_detour;

    use crate::memory::app::event::Event;

    #[repr(C)]
    pub struct LocklessFifo {
        vtable: usize,
    }

    static_detour! {
        pub static push: unsafe extern "system" fn(*const LocklessFifo, usize, usize, bool) -> bool;
        pub static peek: unsafe extern "system" fn(*const LocklessFifo, *const Event) -> *const Event;
    }
}
