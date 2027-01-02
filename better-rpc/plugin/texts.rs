//! What the window says, in the same language as the player. The code only has the English
//! texts, everything that isn't in [`german`] stays English.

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
      "Close" => "Schließen",
      "Clear" => "Leeren",
      "Playing" => "Spielt",
      "Listening" => "Hört",
      "Watching" => "Schaut",
      "Competing" => "Tritt an",
      "Playing {}" => "Spielt {}",
      "Listening to {}" => "Hört {} zu",
      "Watching {}" => "Schaut {}",
      "Competing in {}" => "Tritt an in {}",
      "Save {} as preset" => "{} als Preset speichern",
      "{} is one of your presets now" => "{} ist jetzt in deinen Presets",
      "You have saved {} like this already" => "{} hast du genau so schon gespeichert",
      "Presets" => "Presets",
      "Search" => "Suchen",
      "Your presets" => "Deine Presets",
      "Games" => "Spiele",
      "Nothing found" => "Nichts gefunden",
      "Live" => "Live",
      "Changed, not saved" => "Geändert, nicht gespeichert",
      "Locked, edit a copy to change it" => "Gesperrt, zum Ändern kopieren",
      "Edit a copy" => "Kopie bearbeiten",
      "Your preset" => "Dein Preset",
      "New preset" => "Neues Preset",
      "Without a name" => "Ohne Namen",
      "Empty" => "Leer",
      "In the menu | In a match" => "Im Menü | In einer Runde",
      "Alone | With friends" => "Alleine | Mit Freunden",
      "Name of the preset" => "Name des Presets",
      "Only you see this" => "Nur du siehst das",
      "Name of the game" => "Name des Spiels",
      "First line" => "Erste Zeile",
      "Second line" => "Zweite Zeile",
      "What you do" => "Was du machst",
      "What you play in it" => "Was du darin spielst",
      "Only the game" => "Nur das Spiel",
      "Others see a new choice right away, the timer goes on. You can also write something else into the first line" => {
         "Ist es live, wechselt es sofort und der Timer läuft weiter. Eigenes kannst du in die erste Zeile schreiben"
      },
      "{} of {}" => "{} von {}",
      "Discord doesn't know this game. Voice channels show the name of your application instead" => {
         "Dieses Spiel kennt Discord nicht. In Sprachkanälen steht dann der Name deiner Anwendung"
      },
      "With Medal" => "Mit Medal",
      "Looks like you record clips of this game" => "Als würdest du Clips davon aufnehmen",
      "With the logo, texts and buttons of Medal" => "Mit Logo, Texten und Buttons von Medal",
      "Changes by itself" => "Ändert sich von selbst",
      "Stays the same" => "Bleibt gleich",
      "Automatic" => "Automatisch",
      "Your own texts" => "Eigene Texte",
      "In which order" => "In welcher Reihenfolge",
      "One after the other" => "Der Reihe nach",
      "Random" => "Zufällig",
      "How long one text stays" => "Wie lange ein Text bleibt",
      "1–3 min" => "1–3 Min",
      "5–10 min" => "5–10 Min",
      "15–30 min" => "15–30 Min",
      "30–60 min" => "30–60 Min",
      "Write more texts into a line with | between them. {1-20} becomes a random number" => {
         "Schreib mehrere Texte mit | dazwischen in eine Zeile. Aus {1-20} wird eine zufällige Zahl"
      },
      "Changes by itself like the real game, match after match. That's why the gray fields are locked" => {
         "Ändert sich von selbst wie im echten Spiel, Runde für Runde. Deshalb sind die grauen Felder gesperrt"
      },
      "Changes by itself, match after match. The real game can use other words. The gray fields are locked" => {
         "Ändert sich von selbst, Runde für Runde. Das echte Spiel nutzt vielleicht andere Worte. Graue Felder sind gesperrt"
      },
      "Made up: the real game only shows its name and the timer. The gray fields are locked" => {
         "Ausgedacht: Das echte Spiel zeigt nur Namen und Timer. Graue Felder sind gesperrt"
      },
      "Changes by itself like the real game, match after match" => "Ändert sich von selbst wie im echten Spiel, Runde für Runde",
      "Changes by itself, match after match. The real game can use other words" => {
         "Ändert sich von selbst, Runde für Runde. Das echte Spiel nutzt vielleicht andere Worte"
      },
      "Made up: the real game only shows its name and the timer" => "Ausgedacht: Das echte Spiel zeigt nur Namen und Timer",
      "With Medal it always shows the same" => "Mit Medal steht immer das Gleiche da",
      "The real game changes while somebody plays. Choose Automatic for that" => {
         "Im echten Spiel ändert sich das beim Spielen. Wähle dafür Automatisch"
      },
      "The real game only shows its name and the timer, so nothing has to change" => {
         "Das echte Spiel zeigt nur Namen und Timer, da muss sich nichts ändern"
      },
      "Both lines always show the same" => "In beiden Zeilen steht immer das Gleiche",
      "Changes in {}" => "Ändert sich in {}",
      "How many matches" => "Wie viele Runden",
      "No end" => "Ohne Ende",
      "How many people are in your lobby" => "Wie viele Leute in der Lobby sind",
      "Not shown" => "Nicht anzeigen",
      "After the last match" => "Nach der letzten Runde",
      "Stay in the lobby" => "In der Lobby bleiben",
      "Match {}" => "Runde {}",
      "Match {} of {}, over in {}" => "Runde {} von {}, vorbei in {}",
      "All matches are over" => "Alle Runden sind vorbei",
      "Once more" => "Nochmal",
      "Turn off after this match" => "Nach dieser Runde ausschalten",
      "Turns off after this match" => "Geht nach dieser Runde aus",
      "Others don't see anything after the last match" => "Nach der letzten Runde sehen andere nichts mehr",
      "The last match is over, others don't see it anymore" => "Die letzte Runde ist vorbei, andere sehen es nicht mehr",
      "Show it" => "Jetzt zeigen",
      "Timer" => "Timer",
      "Counts from when you activate it" => "Zählt ab dem Aktivieren",
      "No timer" => "Kein Timer",
      "Large picture" => "Großes Bild",
      "Small picture" => "Kleines Bild",
      "Text on hover" => "Text beim Drüberfahren",
      "First button" => "Erster Button",
      "Second button" => "Zweiter Button",
      "Link of the button" => "Link vom Button",
      "Live preview" => "Live-Vorschau",
      "This is what others see right now" => "Genau das sehen andere gerade",
      "In the list of members" => "In der Mitgliederliste",
      "You" => "Du",
      "Live: {}" => "Live: {}",
      "Nothing is live" => "Gerade ist nichts aktiv",
      "Others see this right now" => "Das sehen andere gerade",
      "Others don't see anything of this" => "Andere sehen davon nichts",
      "Really delete?" => "Wirklich löschen?",
      "Delete" => "Löschen",
      "Undo" => "Zurücksetzen",
      "Save" => "Speichern",
      "Save as own preset" => "Als Preset speichern",
      "Turn off" => "Ausschalten",
      "Is live" => "Ist live",
      "Apply" => "Übernehmen",
      "Activate" => "Aktivieren",
      "Others see it now" => "Andere sehen es jetzt",
      "Others don't see it anymore" => "Andere sehen es nicht mehr",
      "Phencord didn't take it" => "Phencord hat es nicht angenommen",
      "The preset needs a name" => "Das Preset braucht einen Namen",
      "Saved" => "Gespeichert",
      "Saved as your own preset" => "Als eigenes Preset gespeichert",
      "The preset is deleted" => "Das Preset ist gelöscht",
      "The application ID is missing" => "Die Anwendungs-ID fehlt",
      "The application ID is missing. Enter it at the top" => "Die Anwendungs-ID fehlt. Trag sie oben ein",
      "Application ID" => "Anwendungs-ID",
      "The one of CustomRPC" => "Die von CustomRPC",
      "Button" => "Button",
      "Next to your name" => "Neben deinem Namen",
      "Above the chat" => "Über dem Chat",
      "Turn the plugin on first. Then the presets, the fields and the live preview are in here" => {
         "Schalte das Plugin zuerst an. Dann sind hier die Presets, die Felder und die Live-Vorschau"
      },
      "It needs a name" => "Es braucht einen Namen",
      "This is too long, 128 characters are the most" => "Das ist zu lang, höchstens 128 Zeichen gehen",
      "This needs at least 2 characters" => "Hier müssen es mindestens 2 Zeichen sein",
      "This link is too long, 256 characters are the most" => "Der Link ist zu lang, höchstens 256 Zeichen gehen",
      "Links have to start with https://" => "Links müssen mit https:// anfangen",
      "This button has a link, but no text" => "Der Button hat einen Link, aber keinen Text",
      "This button has a text, but no link" => "Der Button hat einen Text, aber keinen Link",
      "The text of a button can have 32 characters" => "Auf einen Button passen höchstens 32 Zeichen",
      "A picture can't be loaded, check its link" => "Ein Bild lässt sich nicht laden, prüf den Link",
      "Phencord's own CustomRPC is still on. Turn it off, or others could see that one instead" => {
         "Das alte CustomRPC ist noch an. Schalte es aus, sonst sehen andere vielleicht das"
      },
      _ => return None,
   })
}
