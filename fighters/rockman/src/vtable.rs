use super::*;

pub const CHARGE_SHOT_CLEAR_INPUT_FRAME : i32 = 6;
pub const CHARGE_SHOT_DELAY_CHARGE_FRAME : i32 = 50;
pub const CHARGE_SHOT_MAX_FRAME : i32 = 180;
pub const CHARGE_SHOT_RELEASE_FRAME : i32 = 6;
pub const CHARGE_SHOT_HOLD_DAMAGE_RATE: i32 = 120;
pub const CHARGE_SHOT_HOLD_DAMAGE: f32 = 1.0;

// FighterVtableSlot::OnFrame2
// Handles Leaf Shield and the Charge Shot every frame.
unsafe extern "C" fn rockman_on_frame_2(vtable: u64, fighter: &mut Fighter) {
    let object = &mut fighter.battle_object;
    let module_accessor = object.module_accessor;
    let status = StatusModule::status_kind(module_accessor);
    let battle_object_slow = singletons::BattleObjectSlow() as *mut u8;
    let is_not_slow = (*battle_object_slow.add(0x8) == 0 || *(battle_object_slow as *const u32) == 0)
    && !StopModule::is_stop(module_accessor) && !SlowModule::is_skip(module_accessor);
    if is_not_slow {
        if ![
            *FIGHTER_STATUS_KIND_SPECIAL_LW,
            *FIGHTER_ROCKMAN_STATUS_KIND_SPECIAL_LW_SHOOT
        ].contains(&status)
        && WorkModule::is_flag(module_accessor, *FIGHTER_ROCKMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_LEAFSHIELD) {
            WorkModule::dec_int(module_accessor, 0x100000c3); // FIGHTER_ROCKMAN_INSTANCE_WORK_ID_INT_SPECIAL_LW_HOLD_FRAME
            if WorkModule::is_flag(module_accessor, 0x200000e1) { // FIGHTER_ROCKMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_ENABLE_SHOOT
                if WorkModule::get_int(module_accessor, 0x100000c3) <= 0 {
                    LinkModule::send_event_nodes(
                        module_accessor,
                        *LINK_NO_ARTICLE,
                        Hash40::new_raw(0x2435e7c874),
                        0
                    );
                    ArticleModule::remove(module_accessor, *FIGHTER_ROCKMAN_GENERATE_ARTICLE_LEAFSHIELD, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
                    FighterSpecializer_Rockman::set_leafshield(module_accessor, false);
                }
                else if WorkModule::is_enable_transition_term(module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW)
                && ControlModule::get_button(module_accessor) >> 1 & 1 != 0 {
                    StatusModule::change_status_request(module_accessor, *FIGHTER_ROCKMAN_STATUS_KIND_SPECIAL_LW_SHOOT, true);
                }
            }
        }

        // New stuff for Charge Shot

        if !rockman_valid_charging_state(module_accessor)
        || WorkModule::is_flag(module_accessor, *FIGHTER_ROCKMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_LEAFSHIELD) {
            rockman_kill_charge(module_accessor, object);
        }
        else if !VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_CHARGING) {
            if ControlModule::get_button(module_accessor) >> 1 & 1 != 0 {
                VarModule::on_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_CHARGING);
            }
        }
        else {
            if ControlModule::get_button(module_accessor) >> 1 & 1 == 0 {
                if !VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_PLAYED_SFX) {
                    rockman_kill_charge(module_accessor, object);
                }
                else if !VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE) {
                    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE_FRAME, CHARGE_SHOT_RELEASE_FRAME);
                    VarModule::on_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE);
                }
            }

            if VarModule::get_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE_FRAME) >= 0 {
                VarModule::dec_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE_FRAME);
            }
            if VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_PLAYED_SFX)
            && (
                VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE)
                && VarModule::get_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE_FRAME) == 0
            ) {
                rockman_kill_charge(module_accessor, object);
            }
        }
        if VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_CHARGING) {
            VarModule::inc_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_FRAME);
            let charge_frame = VarModule::get_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_FRAME);
            if charge_frame > CHARGE_SHOT_MAX_FRAME
            && charge_frame % CHARGE_SHOT_HOLD_DAMAGE_RATE == 0 {
                DamageModule::add_damage(module_accessor, CHARGE_SHOT_HOLD_DAMAGE, 0);
            }
            if charge_frame == CHARGE_SHOT_MAX_FRAME {
                FighterUtil::flash_eye_info(module_accessor);
                EffectModule::req_follow(
                    module_accessor,
                    Hash40::new("rockman_chargeshot_max"),
                    Hash40::new("hip"),
                    &Vector3f::zero(),
                    &Vector3f::zero(),
                    0.75,
                    false,
                    0,
                    0,
                    0,
                    0,
                    0,
                    false,
                    false
                );
                let snd_handle = VarModule::get_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_SOUND_HANDLE) as i32;
                SoundModule::set_se_vol(module_accessor, snd_handle, 0.6, 0);
            }
            if charge_frame == CHARGE_SHOT_CLEAR_INPUT_FRAME {
                ControlModule::clear_command_one(module_accessor, 0, *FIGHTER_PAD_CMD_CAT1_SPECIAL_N);
            }
            if charge_frame > CHARGE_SHOT_DELAY_CHARGE_FRAME {
                if !VarModule::is_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_PLAYED_SFX) {
                    let snd_handle = SoundModule::play_se(module_accessor, Hash40::new("se_rockman_smash_s02"), true, false, false, false, enSEType(0));
                    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_SOUND_HANDLE, snd_handle as i32);
                    EffectModule::req_follow(
                        module_accessor,
                        Hash40::new("rockman_chargeshot_hold"),
                        Hash40::new("handl"),
                        &Vector3f{x: 1.0, y: 0.0, z: 0.0},
                        &Vector3f::zero(),
                        0.4,
                        false,
                        0,
                        0,
                        0,
                        0,
                        0,
                        false,
                        false
                    );
                    let eff_handle = EffectModule::get_last_handle(module_accessor) as u32;
                    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_EFFECT_HANDLE, eff_handle as i32);
                    VarModule::on_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_PLAYED_SFX);
                }
            }
        }
    }

    let original = get_original_fighter_vtable(*FIGHTER_KIND_ROCKMAN, FighterVtableSlot::OnFrame2);
    let original: unsafe extern "C" fn(u64, &mut Fighter) = std::mem::transmute(original);
    original(vtable, fighter)
}

unsafe fn rockman_valid_charging_state(module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    let status = StatusModule::status_kind(module_accessor);
    // explicitly disabled statuses
    if [
        *FIGHTER_STATUS_KIND_ESCAPE,
        *FIGHTER_STATUS_KIND_ESCAPE_B,
        *FIGHTER_STATUS_KIND_ESCAPE_F,
        *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_DAMAGE,
        *FIGHTER_STATUS_KIND_GUARD_OFF,
        *FIGHTER_STATUS_KIND_GUARD_ON,
        *FIGHTER_STATUS_KIND_REBIRTH,
    ].contains(&status) {
        return false;
    }

    if WorkModule::is_enable_transition_term(module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N) {
        return true;
    }

    // explicitly enabled statuses
    if [
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
    ].contains(&status)
    || status <= *FIGHTER_STATUS_KIND_THROW
    || (*FIGHTER_STATUS_KIND_WALL_JUMP..=*FIGHTER_STATUS_KIND_OTTOTTO_WAIT).contains(&status)
    || (*FIGHTER_STATUS_KIND_ITEM_LIGHT_PICKUP..=*FIGHTER_STATUS_KIND_SWIM_DROWN_OUT).contains(&status)
    || status == *FIGHTER_STATUS_KIND_TREAD_JUMP
    || (*FIGHTER_STATUS_KIND_LADDER_CATCH..=*FIGHTER_STATUS_KIND_LADDER_END).contains(&status)
    || (*FIGHTER_STATUS_KIND_GIMMICK_DOOR..=*FIGHTER_STATUS_KIND_HAMMER_LANDING).contains(&status)
    || (*FIGHTER_ROCKMAN_STATUS_KIND_SPECIAL_LW_SHOOT..=*FIGHTER_ROCKMAN_STATUS_KIND_ROCKBUSTER_SHOOT_LANDING).contains(&status) {
        return true;
    }

    false
}

unsafe fn rockman_kill_charge(module_accessor: *mut BattleObjectModuleAccessor, object: *mut BattleObject) {
    VarModule::off_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_CHARGING);
    VarModule::off_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_PLAYED_SFX);
    VarModule::off_flag(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE);
    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_RELEASE_FRAME, 0);
    SoundModule::stop_se(module_accessor, Hash40::new("se_rockman_smash_s02"), 0);
    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_FRAME, 0);
    let eff_handle = VarModule::get_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_EFFECT_HANDLE) as u32;
    if EffectModule::is_exist_effect(module_accessor, eff_handle) {
        EffectModule::kill(module_accessor, eff_handle, true, true);
    }
    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_EFFECT_HANDLE, 0);
    VarModule::set_int(object, vars::rockman::instance::SPECIAL_N_CHARGE_SHOT_SOUND_HANDLE, 0);
}

pub fn install() {
    // Forces the original Leaf Shield handler to not run so we can run the custom one.
    skyline::patching::Patch::in_text(0x107eaa4).data(0x1400001Eu32);
    // Removes the check that forces the removal of Leaf Shield if you are not within certain statuses.
    // skyline::patching::Patch::in_text(0x107ff6c).data(0x14000007u32);

    // Disable's the manual checks so it can use FighterSpecializer_Rockman::is_leafshield instead.
    // Disable
    // 0x1083bec is nopped in common, right before the inline hook on it is installed.
    skyline::patching::Patch::in_text(0x1083c0c).nop();
    skyline::patching::Patch::in_text(0x1083c28).nop();
    skyline::patching::Patch::in_text(0x1083c3c).nop();
    skyline::patching::Patch::in_text(0x1083c50).nop();
    skyline::patching::Patch::in_text(0x1083c6c).nop();
    skyline::patching::Patch::in_text(0x1083c80).nop();
    skyline::patching::Patch::in_text(0x1083c94).nop();
    skyline::patching::Patch::in_text(0x1083ca8).nop();
    skyline::patching::Patch::in_text(0x1083cbc).nop();
    skyline::patching::Patch::in_text(0x1083cd0).nop();
    skyline::patching::Patch::in_text(0x1083ce4).nop();
    // Enable
    // 0x10838e0 is nopped in common, right before the inline hook on it is installed.
    skyline::patching::Patch::in_text(0x1083900).nop();
    skyline::patching::Patch::in_text(0x1083928).nop();
    skyline::patching::Patch::in_text(0x1083944).nop();
    skyline::patching::Patch::in_text(0x1083958).nop();
    skyline::patching::Patch::in_text(0x108396c).nop();
    skyline::patching::Patch::in_text(0x1083988).nop();
    skyline::patching::Patch::in_text(0x108399c).nop();
    skyline::patching::Patch::in_text(0x10839b0).nop();
    skyline::patching::Patch::in_text(0x10839c4).nop();
    skyline::patching::Patch::in_text(0x10839d8).nop();
    skyline::patching::Patch::in_text(0x10839ec).nop();

    // Patches which status to compare to for Metal Blade.
    skyline::patching::Patch::in_text(0x1080284).nop();
    skyline::patching::Patch::in_text(0x1080288).nop();

    replace_fighter_vtable(
        *FIGHTER_KIND_ROCKMAN,
        FighterVtableSlot::OnFrame2,
        rockman_on_frame_2 as *const () as _
    );
}

// Inline hook at 0x1083bec (installed from common).
#[no_mangle]
pub unsafe extern "C" fn rockman_do_leafshield_things_disable_inner(ctx: &mut skyline::hooks::InlineCtx) {
    let module_accessor = ctx.registers[19].x() as *mut BattleObjectModuleAccessor;
    FighterSpecializer_Rockman::set_leafshield(module_accessor, false);
}

// Inline hook at 0x10838e0 (installed from common).
#[no_mangle]
pub unsafe extern "C" fn rockman_do_leafshield_things_enable_inner(ctx: &mut skyline::hooks::InlineCtx) {
    let module_accessor = ctx.registers[19].x() as *mut BattleObjectModuleAccessor;
    FighterSpecializer_Rockman::set_leafshield(module_accessor, true);
}
