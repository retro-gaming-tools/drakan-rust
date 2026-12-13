//! EAX 1.0, the way Drakan uses it: the engine asks a 3D sound buffer for
//! `IKsPropertySet`, checks that the EAX listener property set supports get and
//! set of its properties 0 to 4, and then sets the listener's environment,
//! volume, decay time and damping (`docs/sound-plan.md`, "How the engine uses
//! DirectSound"). Where it's answered, the room and each 3D sound's way into it
//! are OpenAL Soft's own rendering of EAX 1.0 (`recomp_audio3d::eax`, the
//! shared reference, user 2026-12-12), as DSOAL plays the game on Windows.
//! With the launcher's *EAX* row off, or *3D sound* off, the property set isn't
//! offered, and the engine plays without a room, as it did.
//!
//! Never compared with Creative's hardware: OpenAL Soft's EAX is the reference.

use super::{spatial, DS_OK};
use crate::cpu::{Cpu, GuestFn};
use crate::host::ddraw;
use recomp_audio3d::eax::{room_send, Eax1};
use recomp_audio3d::{Room, ROOMS};

/// `IKsPropertySet`, {31EFAC30-515C-11D0-A9AA-00AA0061BE93}.
pub(super) const IID_PROPERTY_SET: [u8; 16] = [0x30, 0xac, 0xef, 0x31, 0x5c, 0x51, 0xd0, 0x11, 0xa9, 0xaa, 0x00, 0xaa, 0x00, 0x61, 0xbe, 0x93];
/// The EAX 1.0 listener's property set, {4A4E6FC1-C341-11D1-B73A-444553540000}.
const LISTENER: [u8; 16] = [0xc1, 0x6f, 0x4e, 0x4a, 0x41, 0xc3, 0xd1, 0x11, 0xb7, 0x3a, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00];
const E_PROP_ID_UNSUPPORTED: u32 = 0x8007_0490;
const E_INVALID_ARGUMENT: u32 = 0x8007_0057;
/// `KSPROPERTY_SUPPORT_GET | KSPROPERTY_SUPPORT_SET`.
const SUPPORT_GET_SET: u32 = 3;

/// The listener's properties by their EAX 1.0 numbers.
const ALL: u32 = 0;
const ENVIRONMENT: u32 = 1;
const VOLUME: u32 = 2;
const DECAY_TIME: u32 = 3;
const DAMPING: u32 = 4;

/// What the engine has set. Nothing is a room until it sets an environment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Eax {
    pub environment: Option<usize>,
    /// 0 to 1, the level of the reverb.
    pub volume: f32,
    /// Seconds.
    pub decay_time: f32,
    /// 0 to 2.
    pub damping: f32,
    /// Set since the room was last made.
    pub changed: bool,
}

impl Default for Eax {
    /// GENERIC's EAX 1.0 values, as a fresh listener has them, and no room yet.
    fn default() -> Eax {
        let Eax1 { volume, decay_time, damping, .. } = Eax1::default();
        Eax { environment: None, volume, decay_time, damping, changed: false }
    }
}

impl Eax {
    /// The room the settings make, or none before an environment is set: the
    /// environment with its decay time, damping and late reverb level.
    pub fn room(&self) -> Option<Room> {
        Eax1 { environment: self.environment?, volume: self.volume, decay_time: self.decay_time, damping: self.damping }.room()
    }

    /// Whether sounds are sent into a room now. A volume of 0 silences only
    /// the late reverb: the reflections stay (OpenAL Soft's EAX 1.0).
    pub fn active(&self) -> bool {
        self.environment.is_some()
    }

    /// How much of a 3D sound goes into the room: its own level (volume and
    /// master, nothing a layout adds) times the shared send, by `direct`, its
    /// direct sound's distance factor, and `meters` beyond its minimum distance.
    pub fn send(&self, level: f32, direct: f32, meters: f32) -> f32 {
        if self.active() { level * room_send(direct, meters, self.decay_time.clamp(0.1, 20.0)) } else { 0.0 }
    }

    /// One property set: its number and the bytes the engine gave.
    fn set(&mut self, property: u32, data: &[u8]) -> bool {
        let float = |at: usize| data.get(at..at + 4).map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()));
        let number = |at: usize| data.get(at..at + 4).map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()));
        let before = *self;
        match property {
            ALL => {
                let (Some(environment), Some(volume), Some(decay), Some(damping)) = (number(0), float(4), float(8), float(12)) else { return false };
                self.environment = Some(environment as usize).filter(|environment| *environment < ROOMS.len());
                (self.volume, self.decay_time, self.damping) = (volume, decay, damping);
            }
            ENVIRONMENT => {
                let Some(environment) = number(0) else { return false };
                self.environment = Some(environment as usize).filter(|environment| *environment < ROOMS.len());
            }
            VOLUME => match float(0) {
                Some(value) => self.volume = value,
                None => return false,
            },
            DECAY_TIME => match float(0) {
                Some(value) => self.decay_time = value,
                None => return false,
            },
            DAMPING => match float(0) {
                Some(value) => self.damping = value,
                None => return false,
            },
            _ => return false,
        }
        if (self.environment, self.volume, self.decay_time, self.damping) != (before.environment, before.volume, before.decay_time, before.damping) {
            self.changed = true;
        }
        true
    }

    fn get(&self, property: u32) -> Option<Vec<u8>> {
        let environment = self.environment.unwrap_or(0) as u32;
        Some(match property {
            ALL => [environment.to_le_bytes(), self.volume.to_le_bytes(), self.decay_time.to_le_bytes(), self.damping.to_le_bytes()].concat(),
            ENVIRONMENT => environment.to_le_bytes().to_vec(),
            VOLUME => self.volume.to_le_bytes().to_vec(),
            DECAY_TIME => self.decay_time.to_le_bytes().to_vec(),
            DAMPING => self.damping.to_le_bytes().to_vec(),
            _ => return None,
        })
    }
}

fn guid(cpu: &Cpu, at: u32) -> [u8; 16] {
    cpu.bytes(at, 16).try_into().unwrap_or([0; 16])
}

/// The property set's vtable: `QueryInterface`, `AddRef`, `Release`, `Get`,
/// `Set`, `QuerySupport`.
pub(super) fn build(cpu: &mut Cpu) -> u32 {
    let table: [ddraw::Method; 6] = [
        method!(0x00, 3, |cpu| {
            let (this, iid, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let found = guid(cpu, iid) == IID_PROPERTY_SET || guid(cpu, iid) == [0, 0, 0, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46];
            cpu.w32(out, if found { this } else { 0 });
            if found { DS_OK } else { 0x8000_4002 }
        }),
        method!(0x04, 1, |_cpu| { 1 }),
        method!(0x08, 1, |_cpu| { 0 }),
        // Get(set, id, instance, instance length, data, data length, returned).
        method!(0x0c, 8, |cpu| { get_property(cpu) }),
        // Set(set, id, instance, instance length, data, data length).
        method!(0x10, 7, |cpu| { set_property(cpu) }),
        // QuerySupport(set, id, support): get and set of the five properties.
        method!(0x14, 4, |cpu| { query_support(cpu) }),
    ];
    ddraw::build_vtable(cpu, "IKsPropertySet", 6, &table)
}

fn get_property(cpu: &mut Cpu) -> u32 {
    let (set, id, data, room, returned) = (cpu.arg(1), cpu.arg(2), cpu.arg(5), cpu.arg(6), cpu.arg(7));
    if guid(cpu, set) != LISTENER {
        return E_PROP_ID_UNSUPPORTED;
    }
    let Some(bytes) = cpu.host.audio.eax.get(id) else { return E_PROP_ID_UNSUPPORTED };
    if (room as usize) < bytes.len() {
        return E_INVALID_ARGUMENT;
    }
    cpu.bytes_mut(data, bytes.len() as u32).copy_from_slice(&bytes);
    if returned != 0 {
        cpu.w32(returned, bytes.len() as u32);
    }
    DS_OK
}

fn set_property(cpu: &mut Cpu) -> u32 {
    let (set, id, data, length) = (cpu.arg(1), cpu.arg(2), cpu.arg(5), cpu.arg(6));
    if guid(cpu, set) != LISTENER {
        return E_PROP_ID_UNSUPPORTED;
    }
    let bytes = cpu.bytes(data, length.min(16)).to_vec();
    let before = cpu.host.audio.eax;
    if !cpu.host.audio.eax.set(id, &bytes) {
        return E_PROP_ID_UNSUPPORTED;
    }
    if cpu.host.audio.eax != before {
        spatial::log_eax(cpu);
    }
    DS_OK
}

fn query_support(cpu: &mut Cpu) -> u32 {
    let (set, id, out) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    let supported = guid(cpu, set) == LISTENER && id <= DAMPING;
    if out != 0 {
        cpu.w32(out, if supported { SUPPORT_GET_SET } else { 0 });
    }
    if supported { DS_OK } else { E_PROP_ID_UNSUPPORTED }
}

/// A property set object, for `QueryInterface` of a sound buffer.
pub(super) fn object(cpu: &mut Cpu) -> u32 {
    if cpu.host.audio.eax_vtable == 0 {
        let vtable = build(cpu);
        cpu.host.audio.eax_vtable = vtable;
    }
    let vtable = cpu.host.audio.eax_vtable;
    ddraw::object(cpu, vtable)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floats(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|value| value.to_le_bytes()).collect()
    }

    #[test]
    fn there_is_no_room_until_an_environment_is_set() {
        let mut eax = Eax::default();
        assert_eq!(eax.room(), None);
        assert!(!eax.active());
        assert_eq!(eax.send(1.0, 1.0, 0.0), 0.0);
        assert!(eax.set(ENVIRONMENT, &8u32.to_le_bytes()));
        assert!(eax.changed && eax.active());
        // 8 is CAVE in EAX's numbering.
        assert_eq!(eax.room().map(|room| room.density), Some(ROOMS[8].density));
    }

    #[test]
    fn the_four_properties_and_all_of_them_at_once_set_the_same_room() {
        let mut one_by_one = Eax::default();
        assert!(one_by_one.set(ENVIRONMENT, &5u32.to_le_bytes()));
        assert!(one_by_one.set(VOLUME, &floats(&[0.25])));
        assert!(one_by_one.set(DECAY_TIME, &floats(&[3.0])));
        assert!(one_by_one.set(DAMPING, &floats(&[1.0])));
        let mut together = Eax::default();
        let mut data = 5u32.to_le_bytes().to_vec();
        data.extend(floats(&[0.25, 3.0, 1.0]));
        assert!(together.set(ALL, &data));
        assert_eq!((one_by_one.volume, one_by_one.decay_time, one_by_one.damping), (together.volume, together.decay_time, together.damping));
        assert_eq!(one_by_one.room(), together.room());
        let room = together.room().unwrap();
        // OpenAL Soft's EAX 1.0: damping is the HF decay ratio as it stands,
        // the volume the late reverb's level.
        assert_eq!((room.decay_time, room.decay_hf_ratio, room.late_gain), (3.0, 1.0, 0.25));
        assert_eq!(room.reflections_gain, ROOMS[5].reflections_gain);
    }

    #[test]
    fn what_was_set_can_be_read_back_and_bad_ones_are_refused() {
        let mut eax = Eax::default();
        assert!(eax.set(ENVIRONMENT, &3u32.to_le_bytes()));
        assert_eq!(eax.get(ENVIRONMENT), Some(3u32.to_le_bytes().to_vec()));
        assert_eq!(eax.get(ALL).map(|bytes| bytes.len()), Some(16));
        assert_eq!(eax.get(9), None);
        assert!(!eax.set(9, &floats(&[1.0])));
        assert!(!eax.set(VOLUME, &[0, 0]), "too short");
        // An environment past the table is no room.
        assert!(eax.set(ENVIRONMENT, &99u32.to_le_bytes()));
        assert_eq!(eax.room(), None);
    }

    #[test]
    fn a_far_sound_is_wetter_than_a_near_one_and_the_volume_only_sets_the_late_reverb() {
        let mut eax = Eax::default();
        eax.set(ENVIRONMENT, &8u32.to_le_bytes());
        eax.set(DECAY_TIME, &floats(&[2.886]));
        let near = eax.send(0.5, 1.0, 0.0);
        let far = eax.send(0.5, 0.25, 20.0);
        assert_eq!(near, 0.5, "inside the minimum distance the send is the sound's level");
        // The direct sound fell to a quarter, the send only by the room's decay.
        assert!(far / 0.25 > near * 3.0);
        // A volume of 0 leaves the reflections: the send stays, the late reverb goes.
        eax.set(VOLUME, &floats(&[0.0]));
        assert_eq!(eax.send(0.5, 1.0, 0.0), 0.5);
        assert_eq!(eax.room().map(|room| room.late_gain), Some(0.0));
    }
}
