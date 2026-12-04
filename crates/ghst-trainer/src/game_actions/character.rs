//! Changing the player's ped model: request it, wait until it is in memory, then
//! `SET_PLAYER_MODEL` (the NativeDB's `CommandChangePlayerModel`). VIper's path spawns a ped and
//! calls `CHANGE_PLAYER_PED` so the original ped can be switched back to. The spawn
//! (`CREATE_PED_FROM_PARAMS`) is ported for companions in [`super::viper_port`]; Character still
//! uses `SET_PLAYER_MODEL` so a failed swap cannot leave a second ped in the world. "Yourself" is
//! the model recorded on the first successful swap.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use leonida_menu::knobs;
use leonida_menu::peds;

use super::{Game, PLAYER_PED_ID};
use crate::log::line as log;
use crate::place;

/// `REQUEST_MODEL(hash, bool)`, `HAS_MODEL_LOADED(hash) -> bool`, `SET_PLAYER_MODEL(player, hash, bool)`,
/// `SET_MODEL_AS_NO_LONGER_NEEDED(hash)`, `GET_ENTITY_MODEL(entity) -> hash`, `IS_PED_IN_ANY_VEHICLE(...)`.
const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
const SET_PLAYER_MODEL: u64 = 0x895C_EAF9_12BF_C7FF;
const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA_35F4_6685_4298;

const MODEL_NATIVES: [(&str, u64); 6] = [
    ("REQUEST_MODEL", REQUEST_MODEL),
    ("HAS_MODEL_LOADED", HAS_MODEL_LOADED),
    ("SET_PLAYER_MODEL", SET_PLAYER_MODEL),
    (
        "SET_MODEL_AS_NO_LONGER_NEEDED",
        SET_MODEL_AS_NO_LONGER_NEEDED,
    ),
    ("GET_ENTITY_MODEL", GET_ENTITY_MODEL),
    ("IS_PED_IN_ANY_VEHICLE", IS_PED_IN_ANY_VEHICLE),
];

/// How many updates a model is waited for (about 5 s at 60 a second).
const MODEL_WAIT: u64 = place::LAND_WAIT;

struct Pending {
    /// `None` is "Yourself".
    hash: Option<u64>,
    since: u64,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
/// The player's model when the first swap succeeded (0: none recorded).
static ORIGINAL: AtomicU64 = AtomicU64::new(0);

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn pending() -> std::sync::MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn refresh_busy() {
    BUSY.store(pending().is_some(), Ordering::Relaxed);
}

/// Why the Character rows cannot work in this run, if so.
pub fn missing(game: &Game) -> Option<String> {
    MODEL_NATIVES
        .iter()
        .find(|(_, h)| game.natives.find(*h).is_none())
        .map(|(name, _)| {
            format!("这个可执行文件里没有：找不到游戏的 native {name}。")
        })
}

impl Game {
    fn player_handle(&self) -> Result<[u64; 2], String> {
        // SAFETY: on the title's thread, from the deferred call; PLAYER_PED_ID takes nothing.
        let me = unsafe { self.native(PLAYER_PED_ID, &[]) }?;
        (me[0] != 0 || me[1] != 0)
            .then_some([me[0], me[1]])
            .ok_or_else(|| "there is no player".into())
    }

    /// The player's current model hash.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn player_model(&self) -> Result<u64, String> {
        let me = self.player_handle()?;
        // SAFETY: forwarded; GET_ENTITY_MODEL takes the ped's two slots and returns one hash.
        let out = unsafe { self.native(GET_ENTITY_MODEL, &[me[0], me[1]]) }?;
        (out[0] != 0)
            .then_some(out[0])
            .ok_or_else(|| "读不到玩家的模型".into())
    }

    /// Whether the player is in a vehicle.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn in_a_vehicle(&self) -> Result<bool, String> {
        let me = self.player_handle()?;
        // SAFETY: forwarded; IS_PED_IN_ANY_VEHICLE (handle, three flags).
        let out = unsafe { self.native(IS_PED_IN_ANY_VEHICLE, &[me[0], me[1], 0, 0, 0]) }?;
        Ok(out[0] & 0xFF != 0)
    }

    /// Starts a model change, or refuses at once (in a vehicle, already that model, no original to restore).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn start_character(
        &self,
        hash: Option<u64>,
        frame: u64,
    ) -> Result<String, String> {
        if unsafe { self.in_a_vehicle() }? {
            return Err("Character not changed: get out of the vehicle first.".into());
        }
        let now = unsafe { self.player_model() }?;
        let want = match hash {
            None => {
                let original = ORIGINAL.load(Ordering::Relaxed);
                if original == 0 {
                    return Err("Character not changed: you're already yourself (no earlier swap to go back from).".into());
                }
                original
            }
            Some(h) => h,
        };
        if want == now && hash.is_none() {
            ORIGINAL.store(0, Ordering::Relaxed);
            return Ok("character: already your own model".into());
        }
        if want == now {
            return Ok(format!("character: already {}", name_of(want)));
        }
        *pending() = Some(Pending { hash, since: frame });
        refresh_busy();
        // SAFETY: forwarded; start requesting this update.
        unsafe { self.keep_character(frame) }?;
        if pending().is_some() {
            Ok(format!(
                "character: requesting {} (waiting for the model to load)",
                name_of(want)
            ))
        } else {
            Ok(format!("character: now {}", name_of(want)))
        }
    }

    /// A waiting model's step this update: request, swap when loaded, or give up.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_character(&self, frame: u64) -> Result<(), String> {
        let Some(p) = pending().as_ref().map(|p| (p.hash, p.since)) else {
            return Ok(());
        };
        if unsafe { self.in_a_vehicle() }? {
            *pending() = None;
            refresh_busy();
            let why = "Character not changed: you got into a vehicle while the model was loading.";
            knobs::notify(why, true);
            return Err(why.into());
        }
        let now = unsafe { self.player_model() }?;
        let want = match p.0 {
            None => ORIGINAL.load(Ordering::Relaxed),
            Some(h) => h,
        };
        if want == 0 {
            *pending() = None;
            refresh_busy();
            return Err("Character not changed: no model to restore.".into());
        }
        // SAFETY: forwarded; REQUEST_MODEL (hash, true), HAS_MODEL_LOADED (hash).
        unsafe { self.native(REQUEST_MODEL, &[want, 1]) }?;
        let loaded = unsafe { self.native(HAS_MODEL_LOADED, &[want]) }?[0] & 0xFF != 0;
        if !loaded {
            if frame.saturating_sub(p.1) >= MODEL_WAIT {
                *pending() = None;
                refresh_busy();
                let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[want]) };
                let why = format!(
                    "Character not changed: {} did not load in {} updates (about 5 s).",
                    name_of(want),
                    MODEL_WAIT
                );
                knobs::notify(&why, true);
                log(&format!("update {frame}: {why}"));
                return Err(why);
            }
            return Ok(());
        }
        if ORIGINAL.load(Ordering::Relaxed) == 0 {
            ORIGINAL.store(now, Ordering::Relaxed);
        }
        // SAFETY: forwarded; SET_PLAYER_MODEL (player 0, hash, false).
        unsafe { self.native(SET_PLAYER_MODEL, &[0, want, 0]) }?;
        let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[want]) };
        let got = unsafe { self.player_model() }.unwrap_or(0);
        *pending() = None;
        refresh_busy();
        if p.0.is_none() {
            ORIGINAL.store(0, Ordering::Relaxed);
        }
        if got != want {
            let why = format!(
                "Character not changed: the game kept {} after asking for {}.",
                name_of(got),
                name_of(want)
            );
            knobs::notify(&why, true);
            return Err(why);
        }
        let line = if p.0.is_none() {
            format!("character: back to your own model ({})", name_of(want))
        } else {
            format!("character: now {} (was {})", name_of(want), name_of(now))
        };
        log(&format!("update {frame}: {line}"));
        knobs::notify(&line, false);
        leonida_menu::knobs::set_current_ped(if p.0.is_none() { None } else { Some(want) });
        Ok(())
    }
}

fn name_of(hash: u64) -> String {
    peds::ped_of(hash).map_or_else(
        || format!("{hash:#018x}"),
        |p| format!("{} ({})", p.name, p.model),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_natives_have_their_nativedb_hashes() {
        assert_eq!(SET_PLAYER_MODEL, 0x895C_EAF9_12BF_C7FF);
        assert_eq!(REQUEST_MODEL, 0x9DB9_03CF_05D7_01C5);
        assert_eq!(peds::JASON, 0xFBF1_DAE4_1545_B75D);
        assert!(name_of(peds::JASON).contains("Jason"));
        assert!(name_of(0x123).contains("0x"));
    }
}
