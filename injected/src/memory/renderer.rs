//! Holds all the hooks for the renderer dll

use std::cell::LazyCell;

use crate::{
    init_enable_hook,
    memory::{Address, AddressLocation, DX_VERSION},
    transparent_call,
};

const MODULE_NAME: LazyCell<String> = LazyCell::new(|| DX_VERSION.module_name("renderer"));

pub mod shape_engine {
    use crate::common_game_types::Vec2;
    use retour::static_detour;

    static_detour! {
        pub static getInstance: unsafe extern "system" fn() -> usize;
        pub static drawLine: unsafe extern "system" fn(usize, *const Vec2<f32>, *const Vec2<f32>);
    }
}

pub fn init() {
    let shape_engine_get_instance_address = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Export("?getInstance@ShapeEngine@rend@@SAPEAV12@XZ".into()),
    );

    let drawline_address = AddressLocation::new(
        MODULE_NAME.clone(),
        Address::Export("?drawLine@ShapeEngine@rend@@QEAAXAEBV?$Vector2Template@M@m@@0@Z".into()),
    );

    init_enable_hook!(
        shape_engine::getInstance, @ shape_engine_get_instance_address -> transparent_call!(shape_engine::getInstance,);
        shape_engine::drawLine   , @ drawline_address                  -> transparent_call!(shape_engine::drawLine, this, start, end);
    );
}
