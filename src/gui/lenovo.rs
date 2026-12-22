//! The "Lenovo style" F-row maps of `perfiles/`: applying one to a keymap and telling
//! which one a keymap holds. No UI here.

use std::collections::BTreeMap;

use ak820::keys;
use ak820::profile::{Keymap, Profile};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    /// The F keys play media; Fn gives F1 to F12.
    MediaFirst,
    /// F1 to F12; Fn plays media.
    FKeysFirst,
}

/// The keys a preset owns on the normal layer.
pub const F_KEYS: [&str; 12] = ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"];
/// The keys it also owns on the Fn layer.
pub const FN_EXTRA: [&str; 2] = ["pgup", "pgdn"];

impl Preset {
    pub const ALL: [Preset; 2] = [Preset::MediaFirst, Preset::FKeysFirst];

    /// The map of the preset's file, embedded so that `perfiles/` is the only source.
    pub fn keymap(self) -> Keymap {
        let text = match self {
            Preset::MediaFirst => include_str!("../../perfiles/teclas-multimedia.toml"),
            Preset::FKeysFirst => include_str!("../../perfiles/teclas-f1-f12.toml"),
        };
        let profile: Profile = toml::from_str(text).expect("embedded profile (checked by the tests)");
        profile.keymap.unwrap_or_default()
    }

    /// Replace whatever the owned keys do with this preset; every other key stays.
    pub fn apply(self, keymap: &mut Keymap) {
        let preset = self.keymap();
        keymap.normal.retain(|key, _| !owned(key, false));
        keymap.fn_layer.retain(|key, _| !owned(key, true));
        keymap.normal.extend(preset.normal);
        keymap.fn_layer.extend(preset.fn_layer);
    }
}

fn owned(key: &str, fn_layer: bool) -> bool {
    let extra: &[&str] = if fn_layer { &FN_EXTRA } else { &[] };
    // By position, so another spelling of the same key is recognized too.
    keys::position(key).is_some_and(|p| F_KEYS.iter().chain(extra).any(|k| keys::position(k) == Some(p)))
}

/// What the owned keys of a layer send, by key position.
fn owned_slots(layer: &BTreeMap<String, String>, fn_layer: bool) -> BTreeMap<u8, Option<[u8; 4]>> {
    layer
        .iter()
        .filter(|(key, _)| owned(key, fn_layer))
        .filter_map(|(key, target)| {
            // `None` for a saved macro: the presets have none, so it never matches.
            let slot = keys::encode_target(target, &BTreeMap::new(), &mut Vec::new()).ok();
            Some((keys::position(key)?, slot))
        })
        .collect()
}

/// The preset the owned keys hold, comparing what they send rather than how it is written.
pub fn active(keymap: &Keymap) -> Option<Preset> {
    Preset::ALL.into_iter().find(|p| {
        let preset = p.keymap();
        owned_slots(&keymap.normal, false) == owned_slots(&preset.normal, false)
            && owned_slots(&keymap.fn_layer, true) == owned_slots(&preset.fn_layer, true)
    })
}

/// The target of `key` in a layer; `None` when the key keeps its factory function.
pub fn target<'a>(layer: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    let position = keys::position(key);
    layer.iter().find(|(k, _)| keys::position(k) == position).map(|(_, t)| t.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ak820::macros::{MacroDef, MacroMode};

    fn map(normal: &[(&str, &str)], fn_layer: &[(&str, &str)]) -> Keymap {
        let layer = |l: &[(&str, &str)]| l.iter().map(|(k, t)| (k.to_string(), t.to_string())).collect();
        Keymap { normal: layer(normal), fn_layer: layer(fn_layer) }
    }

    fn applied(presets: &[Preset], mut keymap: Keymap) -> Keymap {
        for p in presets {
            p.apply(&mut keymap);
        }
        keymap
    }

    #[test]
    fn both_maps_compile_and_only_use_owned_keys() {
        for p in Preset::ALL {
            let keymap = p.keymap();
            assert!(!keymap.fn_layer.is_empty(), "{p:?}");
            assert!(keymap.normal.keys().all(|k| owned(k, false)), "{p:?}");
            assert!(keymap.fn_layer.keys().all(|k| owned(k, true)), "{p:?}");
            keymap.compile(&BTreeMap::new()).unwrap();
        }
    }

    #[test]
    fn switching_leaves_nothing_behind() {
        use Preset::{FKeysFirst, MediaFirst};
        for (from, to) in [(MediaFirst, FKeysFirst), (FKeysFirst, MediaFirst)] {
            assert_eq!(applied(&[from, to], Keymap::default()), to.keymap());
        }
    }

    #[test]
    fn replaces_what_the_owned_keys_had() {
        let before = map(&[("F1", "a"), ("f4", "text:hi")], &[("pgup", "home"), ("f2", "b")]);
        assert_eq!(applied(&[Preset::FKeysFirst], before), Preset::FKeysFirst.keymap());
    }

    #[test]
    fn keeps_other_keys_and_macros() {
        let macros =
            BTreeMap::from([("m".into(), MacroDef { steps: vec!["tap:a".into()], mode: MacroMode::Once, count: 1 })]);
        // Page Up and Down are only owned on the Fn layer.
        let other = map(&[("capslock", "ctrl"), ("pgup", "end"), ("pgdn", "macro:m")], &[("c", "macro:m")]);
        for p in Preset::ALL {
            let after = applied(&[p], other.clone());
            for (k, t) in &other.normal {
                assert_eq!(after.normal.get(k), Some(t), "{p:?} {k}");
            }
            assert_eq!(after.fn_layer.get("c"), other.fn_layer.get("c"), "{p:?}");
            after.compile(&macros).unwrap();
        }
    }

    #[test]
    fn detects_the_active_preset() {
        assert_eq!(active(&Keymap::default()), None);
        for p in Preset::ALL {
            let mut keymap = applied(&[p], map(&[("capslock", "ctrl")], &[("c", "calc")]));
            assert_eq!(active(&keymap), Some(p));
            // The same combination written the way the key editor writes it.
            for target in keymap.normal.values_mut().chain(keymap.fn_layer.values_mut()) {
                if target == "win+shift+s" {
                    *target = "shift+win+s".into();
                }
            }
            assert_eq!(active(&keymap), Some(p));
            keymap.fn_layer.insert("f9".into(), "a".into());
            assert_eq!(active(&keymap), None);
        }
        let mut with_macro = Preset::FKeysFirst.keymap();
        with_macro.normal.insert("f1".into(), "macro:m".into());
        assert_eq!(active(&with_macro), None);
    }
}
