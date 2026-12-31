//! What the soundboard says, in the same language as the player. The code only has the
//! English texts, everything that isn't in [`german`] stays English.

use std::sync::atomic::{
   AtomicBool,
   Ordering,
};

static IS_GERMAN: AtomicBool = AtomicBool::new(false);

pub(super) fn set_german(is_german: bool) {
   IS_GERMAN.store(is_german, Ordering::Relaxed);
}

pub(super) fn say(text: &'static str) -> &'static str {
   if IS_GERMAN.load(Ordering::Relaxed) { german(text).unwrap_or(text) } else { text }
}

/// The same for a text with `{}` in it, `value` goes there.
pub(super) fn say_with(text: &'static str, value: &str) -> String {
   say(text).replacen("{}", value, 1)
}

pub(super) fn german(text: &str) -> Option<&'static str> {
   Some(match text {
      "No call, only you hear it" => "Kein Call, nur du hörst es",
      "You're muted, only you hear it" => "Du bist stumm, nur du hörst es",
      "Everybody in the call hears it" => "Alle im Call hören es",
      "Doesn't work with this Discord yet" => "Geht mit diesem Discord noch nicht",
      "Can't get into Discord's voice" => "Komme nicht in Discords Sprache",
      "Search all sounds" => "Alle Sounds durchsuchen",
      "Close" => "Schließen",
      "Your sounds" => "Deine Sounds",
      "All sounds" => "Alle Sounds",
      "Favorites" => "Favoriten",
      "Recently played" => "Zuletzt gespielt",
      "1 sound" => "1 Sound",
      "{} sounds" => "{} Sounds",
      "Search" => "Suche",
      "Folder" => "Ordner",
      "Soundboard" => "Soundboard",
      "Add sounds" => "Sounds hinzufügen",
      "Please don't abuse it. Others can't mute this soundboard, only you as a whole. There is no limit for the volume" => {
         "Bitte nicht missbrauchen. Andere können das hier nicht stummschalten, nur dich komplett. Die Lautstärke hat keine Grenze"
      },
      "Nothing found" => "Nichts gefunden",
      "Try another word" => "Versuch ein anderes Wort",
      "No favorites" => "Keine Favoriten",
      "Click a heart. The first nine get Ctrl + Alt + 1 to 9 on the number pad" => {
         "Klick auf ein Herz. Die ersten neun bekommen Strg + Alt + 1 bis 9 (Nummernblock)"
      },
      "Nothing played yet" => "Noch nichts gespielt",
      "The last sounds that you play show up here" => "Hier landen die Sounds, die du zuletzt gespielt hast",
      "No sounds yet" => "Noch keine Sounds",
      "Add some, MP3, WAV, OGG, FLAC and M4A work" => "Füg welche hinzu, MP3, WAV, OGG, FLAC und M4A gehen",
      "New name" => "Neuer Name",
      "New folder" => "Neuer Ordner",
      "Nothing plays" => "Gerade läuft nichts",
      "Only for you" => "Nur für dich",
      "And {} more" => "Und {} weitere",
      "You hear the sounds too" => "Du hörst die Sounds mit",
      "You don't hear the sounds" => "Du hörst die Sounds nicht",
      "Play only for me" => "Nur für mich abspielen",
      "Move to a folder" => "In einen Ordner",
      "Choose a shortcut" => "Taste festlegen",
      "Rename" => "Umbenennen",
      "Delete" => "Löschen",
      "Open in the Explorer" => "Im Explorer öffnen",
      "Delete, keep the sounds" => "Löschen, Sounds behalten",
      "Move to" => "Verschieben nach",
      "No folder" => "Kein Ordner",
      "None yet" => "Noch keine",
      "Works everywhere, also while a game is in front. Esc cancels" => {
         "Geht überall, auch wenn ein Spiel im Vordergrund ist. Esc bricht ab"
      },
      "Press the keys now" => "Drück jetzt die Tasten",
      "This key doesn't work, try another one" => "Diese Taste geht nicht, nimm eine andere",
      "Hold Ctrl or Alt as well, or take one of the F keys" => {
         "Halte Strg oder Alt dazu oder nimm eine F-Taste"
      },
      "Shortcut" => "Tastenkürzel",
      "Remove it" => "Entfernen",
      "That didn't work" => "Das hat nicht geklappt",
      "{} files didn't work" => "{} Dateien gingen nicht",
      "Can't play {}, the file is broken or an unknown format" => {
         "{} geht nicht, die Datei ist kaputt oder das Format unbekannt"
      },
      _ => return None,
   })
}
