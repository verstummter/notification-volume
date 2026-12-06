//! Plays Discord's own sounds (notifications, joins, mutes and the rest) quieter, without touching
//! voice, video or the system volume, like Equicord's NotificationVolume.

use std::cell::RefCell;

use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   settings::{
      self,
      Choice,
      Kind,
      Select,
      Spec,
      Value,
   },
   tweaks::{
      Held,
      take,
   },
};

/// Kept from the JS build, so a level picked there stays picked.
const LEVEL: &str = "level";

thread_local! {
   static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

fn define() {
   // A dropdown, since Sunbird 0.7.1's number box doesn't save what's typed into it.
   let options = (0..=100)
      .step_by(5)
      .map(|level| {
         let label = match level {
            0 => "0% (muted)".to_owned(),
            100 => "100% (unchanged)".to_owned(),
            _ => format!("{level}%"),
         };
         Choice {
            value: level.to_string(),
            label,
         }
      })
      .collect();
   settings::define(&[Spec {
      key:         LEVEL.to_owned(),
      title:       "Notification volume".to_owned(),
      description: Some("How loud notifications, call sounds and other in-app sounds play".to_owned()),
      kind:        Kind::Select(Select {
         options,
         default: "100".to_owned(),
      }),
   }]);
}

/// Saved as text by the dropdown, or as a number by 0.3.0.
fn level() -> u8 {
   let level = match settings::get(LEVEL) {
      Value::Number(number) => number,
      Value::Text(text) => text.trim().trim_end_matches('%').trim().parse().unwrap_or(100.0),
      _ => 100.0,
   };
   if level.is_nan() {
      return 100;
   }
   #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "clamped to 0..=100 first"
   )]
   let level = level.round().clamp(0.0, 100.0) as u8;
   level
}

fn apply() {
   // Dropping the old hold first lets a higher level take effect.
   HELD.set(None);
   let level = level();
   if level == 100 {
      return;
   }
   match take(&sunbird_sdk::sound_volume(level)) {
      Ok(held) => HELD.set(Some(held)),
      Err(err) => write(Level::Warn, &format!("notification volume: {}", err.name())),
   }
}

struct NotificationVolume;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [],
   description: "Save your ears and set a separate volume for notifications and in-app sounds",
   version: "0.4.0",
   author: "verstummter",
   // 0.7.1, the first Sunbird with the sound-volume tweak.
   min_sunbird: "2026.12.06.1848",
)]
impl Plugin for NotificationVolume {
   async fn init() -> Result<(), String> {
      define();
      apply();
      Ok(())
   }

   async fn setting_changed(key: String, _value: Value) {
      if key == LEVEL {
         apply();
      }
   }
}
